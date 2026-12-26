//! Article posting over a pool of NNTP connections.

use crate::conf::{Config, DispProgress, ServerConf};
use crate::nntp::{parse_socks5, Connection};
use crate::nzb::Nzb;
use crate::post::FilePlan;
use crate::{errln, out, outln};
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct PostOutcome {
    pub nzb_path: std::path::PathBuf,
    /// The target name was taken, so the saved file got a `_1` suffix.
    pub renamed: bool,
    pub posted: usize,
    pub failed: usize,
    pub bytes: u64,
}

struct Job {
    file: usize,
    article: usize,
}

fn all_jobs(plans: &[FilePlan]) -> Vec<Job> {
    let mut jobs = Vec::new();
    for (fi, p) in plans.iter().enumerate() {
        for ai in 0..p.articles.len() {
            jobs.push(Job {
                file: fi,
                article: ai,
            });
        }
    }
    jobs
}

pub fn connection_count(cfg: &Config, servers: &[ServerConf]) -> usize {
    let total: usize = servers
        .iter()
        .filter(|s| s.enabled)
        .map(|s| s.connections)
        .sum();
    total.max(1).min(cfg.thread.max(1))
}

/// Post every planned article and write the NZB on full success.
pub fn post(
    plans: Vec<FilePlan>,
    cfg: &Config,
    servers: &[ServerConf],
    nzb_path: &Path,
    debug: u8,
    archive_pass: &str,
) -> Result<PostOutcome, String> {
    let jobs = all_jobs(&plans);
    let fail_counter = AtomicUsize::new(0);
    let done_counter = AtomicUsize::new(0);
    // Finished article bytes and the posting start, for the BAR average speed.
    let posted_bytes = AtomicU64::new(0);
    let posting_start = std::time::Instant::now();
    let jobs = Arc::new(jobs);
    let next = Arc::new(AtomicUsize::new(0));
    let failures: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let plans = Arc::new(plans);
    let total = jobs.len();
    // FILES mode logs each file the moment its last article is up, so every
    // file keeps a countdown and a "start announced" flag.
    let files_left: Vec<AtomicUsize> = plans
        .iter()
        .map(|p| AtomicUsize::new(p.articles.len()))
        .collect();
    let files_started: Vec<AtomicBool> = plans.iter().map(|_| AtomicBool::new(false)).collect();
    // ngPost opens one connection per configured slot, whatever the work.
    let workers = connection_count(cfg, servers);
    let timeout = Duration::from_secs(cfg.sock_timeout.max(1));
    let server_list: Vec<ServerConf> = servers.iter().filter(|s| s.enabled).cloned().collect();
    if server_list.is_empty() {
        return Err("No enabled NNTP server configured".into());
    }
    // ngPost opens the NZB before posting and never overwrites one: a taken
    // name gets a _1, _2 suffix. A missing folder fails here, before any post.
    let mut target = nzb_path.to_path_buf();
    let mut renamed = false;
    let mut n = 1;
    while target.exists() {
        let stem = nzb_path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        target = nzb_path.with_file_name(format!("{stem}_{n}.nzb"));
        n += 1;
        renamed = true;
    }
    let mut nzb_file = std::fs::File::create(&target).map_err(|_| {
        format!(
            "Error: Can't create nzb output file: {}",
            crate::util::nzb_display(&target, renamed, false)
        )
    })?;
    // Connections currently lost, and whether the "all lost" notice was printed.
    let disconnected = AtomicUsize::new(0);
    let lost_all = AtomicBool::new(false);
    // Set by the worker that announces the pause, so it prints only once.
    let pause_printed = AtomicBool::new(false);
    // ngPost logs one empty line as soon as the first connection is ready.
    let conn_ready = AtomicBool::new(false);
    let resume_wait = cfg.resume_wait.max(30);
    // SOCKS5 is configured once and shared by every connection.
    let proxy = cfg
        .proxy_socks5
        .as_deref()
        .and_then(|value| parse_socks5(value).ok());

    // ngPost draws the BAR from a QTimer every 500 ms, not per finished
    // article; the channel only exists to stop that timer promptly.
    let (bar_tx, bar_rx) = std::sync::mpsc::channel::<()>();
    std::thread::scope(|scope| {
        let mut worker_handles = Vec::new();
        if cfg.disp_progress == DispProgress::Bar {
            let done_counter = &done_counter;
            let posted_bytes = &posted_bytes;
            scope.spawn(move || loop {
                match bar_rx.recv_timeout(Duration::from_millis(500)) {
                    Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                }
                let done = done_counter.load(Ordering::SeqCst);
                print_bar(done, total, current_speed(posted_bytes, posting_start));
                // Like the original, the last tick is not rescheduled.
                if done >= total {
                    break;
                }
            });
        }
        for w in 0..workers {
            let jobs = Arc::clone(&jobs);
            let plans = Arc::clone(&plans);
            let next = Arc::clone(&next);
            let failures = Arc::clone(&failures);
            let done_counter = &done_counter;
            let posted_bytes = &posted_bytes;
            let fail_counter = &fail_counter;
            let disconnected = &disconnected;
            let lost_all = &lost_all;
            let pause_printed = &pause_printed;
            let conn_ready = &conn_ready;
            let files_left = &files_left;
            let files_started = &files_started;
            let server_list = &server_list;
            let proxy = &proxy;
            worker_handles.push(scope.spawn(move || {
                let server = &server_list[w % server_list.len()];
                let con_no = w + 1;
                // ngPost gives every connection its own poster thread.
                let poster_no = w;
                let prefix = format!("[Poster #{poster_no} {{NntpCon #{con_no}}}]");
                let mut conn: Option<Connection> = None;
                let mut lost = false;
                // ngPost opens every connection before posting starts, so an
                // unreachable server is reported by each one, idle or not.
                while conn.is_none() && !lost_all.load(Ordering::SeqCst) {
                    match Connection::open(server, proxy.as_ref(), timeout) {
                        Ok(c) => {
                            conn = Some(c);
                            if !conn_ready.swap(true, Ordering::SeqCst) {
                                outln!();
                            }
                        }
                        Err(e) => {
                            errln!("{prefix} Error Socket: {}", socket_reason(&e));
                            let n = disconnected.fetch_add(1, Ordering::SeqCst) + 1;
                            errln!("Error: disconnected connection: #{con_no}");
                            errln!();
                            if cfg.no_resume_auto {
                                if n >= workers && !lost_all.swap(true, Ordering::SeqCst) {
                                    errln!("we lost all the connections...");
                                }
                                break;
                            }
                            if n >= workers && !pause_printed.swap(true, Ordering::SeqCst) {
                                errln!("we lost all the connections...");
                                outln!("Sleep for {resume_wait} sec before trying to reconnect");
                                outln!("Pause posting...");
                                std::thread::sleep(Duration::from_secs(resume_wait));
                                outln!("Try to resume posting");
                                outln!("Resume posting...");
                            } else {
                                std::thread::sleep(Duration::from_secs(resume_wait));
                            }
                        }
                    }
                }
                if lost_all.load(Ordering::SeqCst) {
                    return;
                }
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= jobs.len() || lost_all.load(Ordering::SeqCst) {
                        if debug >= 1 && !lost_all.load(Ordering::SeqCst) {
                            outln!("{prefix} No more articles");
                            outln!("{prefix} Closing connection...");
                        }
                        break;
                    }
                    let job = &jobs[i];
                    let plan = &plans[job.file];
                    let article = &plan.articles[job.article];
                    // -d plus FILES also announces a file before its first part.
                    if cfg.disp_progress == DispProgress::Files
                        && debug >= 1
                        && !files_started[job.file].swap(true, Ordering::SeqCst)
                    {
                        outln!(
                            "[{}][avg. speed: {}] >>>>> [{}/{}] {}",
                            crate::util::now_stamp(),
                            crate::tools::human_speed(current_speed(&posted_bytes, posting_start)),
                            job.file + 1,
                            plans.len(),
                            plan.name
                        );
                    }
                    // Render this part now (bounded RAM) instead of keeping every body.
                    let body = match plan.render_article(job.article) {
                        Ok(b) => b,
                        Err(e) => {
                            fail_counter.fetch_add(1, Ordering::SeqCst);
                            failures
                                .lock()
                                .unwrap()
                                .push(format!("{} {}: {e}", plan.name, article.number));
                            continue;
                        }
                    };
                    let article_label = |attempts: usize| {
                        // ngPost logs the bare uuid here, not the full message-id.
                        let id = article.message_id.split('@').next().unwrap_or("");
                        format!(
                            "[{}/{}] {} - Article #{}/{} <id: {}, nbTrySend: {}>",
                            job.file + 1,
                            plans.len(),
                            plan.name,
                            article.number,
                            plan.articles.len(),
                            id,
                            attempts
                        )
                    };
                    // `attempt` counts clean failures only (441 rejections and
                    // connect errors); losing the socket is handled by resume.
                    let mut attempt = 0usize;
                    let mut posted = false;
                    loop {
                        if lost_all.load(Ordering::SeqCst) {
                            break;
                        }
                        if conn.is_none() {
                            match Connection::open(server, proxy.as_ref(), timeout) {
                                Ok(c) => {
                                    conn = Some(c);
                                    if lost {
                                        lost = false;
                                        disconnected.fetch_sub(1, Ordering::SeqCst);
                                    }
                                }
                                Err(e) => {
                                    // Like the original, a refused or timed out
                                    // connect is a lost connection, not a retry.
                                    errln!("{prefix} Error Socket: {}", socket_reason(&e));
                                    let n = disconnected.fetch_add(1, Ordering::SeqCst) + 1;
                                    errln!("Error: disconnected connection: #{con_no}");
                                    errln!();
                                    if cfg.no_resume_auto {
                                        failures
                                            .lock()
                                            .unwrap()
                                            .push(format!("connect {}: {e}", server.host));
                                        attempt += 1;
                                        if attempt > cfg.retry {
                                            break;
                                        }
                                        std::thread::sleep(Duration::from_millis(
                                            200 * attempt as u64,
                                        ));
                                        continue;
                                    }
                                    if n >= workers && !pause_printed.swap(true, Ordering::SeqCst) {
                                        errln!("we lost all the connections...");
                                        outln!(
                                            "Sleep for {resume_wait} sec before trying to reconnect"
                                        );
                                        outln!("Pause posting...");
                                        std::thread::sleep(Duration::from_secs(resume_wait));
                                        outln!("Try to resume posting");
                                        outln!("Resume posting...");
                                    } else {
                                        std::thread::sleep(Duration::from_secs(resume_wait));
                                    }
                                    continue;
                                }
                            }
                        }
                        let c = conn.as_mut().expect("connection is open");
                        match c.post(&body) {
                            Ok(true) => {
                                posted = true;
                                done_counter.fetch_add(1, Ordering::SeqCst);
                                posted_bytes.fetch_add(article.bytes as u64, Ordering::SeqCst);
                                if cfg.disp_progress == DispProgress::Files
                                    && files_left[job.file].fetch_sub(1, Ordering::SeqCst) == 1
                                {
                                    outln!(
                                        "[{}][avg. speed: {}] <<<<< [{}/{}] {}",
                                        crate::util::now_stamp(),
                                        crate::tools::human_speed(current_speed(
                                            &posted_bytes,
                                            posting_start
                                        )),
                                        job.file + 1,
                                        plans.len(),
                                        plan.name
                                    );
                                }
                                break;
                            }
                            Ok(false) => {
                                // Clean 441/440 rejection: ordinary retry, no resume.
                                conn = None;
                                attempt += 1;
                                if attempt > cfg.retry {
                                    break;
                                }
                                std::thread::sleep(Duration::from_millis(200 * attempt as u64));
                            }
                            Err(e) => {
                                errln!("{prefix} Error Socket: {e}");
                                let n = disconnected.fetch_add(1, Ordering::SeqCst) + 1;
                                conn = None;
                                lost = true;
                                // The label keeps nbTrySend: socket losses are not
                                // clean send attempts, so it stays as it was.
                                let label = article_label(attempt);
                                errln!("Error: disconnected connection: #{con_no}");
                                errln!();
                                if cfg.no_resume_auto {
                                    errln!("give up on Article: {label}");
                                    errln!("{prefix} Closing connection, Failed Article: {label}");
                                    if n >= workers && !lost_all.swap(true, Ordering::SeqCst) {
                                        errln!("we lost all the connections...");
                                    }
                                    break;
                                }
                                // The poster hands the article back to the queue.
                                outln!("{prefix} releasing Article: {label}");
                                if n >= workers && !pause_printed.swap(true, Ordering::SeqCst) {
                                    errln!("we lost all the connections...");
                                    outln!(
                                        "Sleep for {resume_wait} sec before trying to reconnect"
                                    );
                                    outln!("Pause posting...");
                                    std::thread::sleep(Duration::from_secs(resume_wait));
                                    outln!("Try to resume posting");
                                    outln!("Resume posting...");
                                } else {
                                    std::thread::sleep(Duration::from_secs(resume_wait));
                                }
                            }
                        }
                    }
                    if !posted {
                        fail_counter.fetch_add(1, Ordering::SeqCst);
                        failures.lock().unwrap().push(format!(
                            "{} {}: gave up after {} attempts",
                            plan.name,
                            article.number,
                            cfg.retry + 1
                        ));
                    }
                    if lost_all.load(Ordering::SeqCst) {
                        break;
                    }
                }
            }));
        }
        for handle in worker_handles {
            let _ = handle.join();
        }
        // Stops the BAR timer; the scope then joins it.
        let _ = bar_tx.send(());
    });

    let failed = fail_counter.load(Ordering::SeqCst);
    let posted = done_counter.load(Ordering::SeqCst);
    // ngPost's _finishPosting draws one last BAR before the summary.
    if cfg.disp_progress == DispProgress::Bar && posted > 0 {
        print_bar(posted, total, current_speed(&posted_bytes, posting_start));
        outln!();
    }
    if failed > 0 {
        let msgs = failures.lock().unwrap();
        return Err(format!(
            "{failed} article(s) failed to post\n{}",
            msgs.join("\n")
        ));
    }

    let date = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // ngPost writes the archive password as a trailing <meta> after the config's own.
    let mut meta = cfg.meta.clone();
    if !archive_pass.is_empty() {
        meta.push(("password".to_string(), archive_pass.to_string()));
    }
    let nzb = Nzb {
        meta,
        files: plans.iter().map(|p| p.to_nzb_file(date)).collect(),
    };
    nzb_file
        .write_all(nzb.render().as_bytes())
        .map_err(|e| format!("Could not write {}: {e}", target.display()))?;
    Ok(PostOutcome {
        nzb_path: target,
        renamed,
        posted: done_counter.load(Ordering::SeqCst),
        failed: 0,
        bytes: plans
            .iter()
            .flat_map(|p| p.articles.iter())
            .map(|a| a.bytes)
            .sum(),
    })
}

fn print_bar(done: usize, total: usize, speed_bps: f64) {
    out!("\r{}", bar_text(done, total, speed_bps));
    let _ = std::io::stdout().flush();
}

/// ngPost's BAR display: a 50-column bar filled with '=' up to the share, a
/// '>' head while incomplete, then the percent, the counts and the average
/// speed seen so far. Redrawn in place, so the text carries no newline.
fn bar_text(done: usize, total: usize, speed_bps: f64) -> String {
    const WIDTH: usize = 50;
    let share = if total == 0 {
        1.0
    } else {
        done as f64 / total as f64
    };
    // pos is the column the '>' head sits on; a full bar has no head.
    let pos = (share * WIDTH as f64).floor() as usize;
    let mut bar = String::with_capacity(WIDTH);
    for i in 0..WIDTH {
        bar.push(match i.cmp(&pos) {
            std::cmp::Ordering::Less => '=',
            std::cmp::Ordering::Equal => '>',
            std::cmp::Ordering::Greater => ' ',
        });
    }
    format!(
        "[{bar}] {} % ({} / {}) avg. speed: {}",
        (share * 100.0) as usize,
        done,
        total,
        crate::tools::human_speed(speed_bps)
    )
}

/// Average speed so far, like PostingJob::avgSpeed: uploaded bytes over the
/// time spent posting.
fn current_speed(posted_bytes: &AtomicU64, start: std::time::Instant) -> f64 {
    let secs = start.elapsed().as_secs_f64();
    if secs > 0.0 {
        posted_bytes.load(Ordering::SeqCst) as f64 / secs
    } else {
        0.0
    }
}
/// Qt's socket error strings for the connect failures a user hits daily.
///
/// The OS text is localized (Windows says "hedef makine etkin olarak
/// reddetti..." on a Turkish box), so the platform error number decides.
fn socket_reason(msg: &str) -> String {
    // ponytail: os-error numbers instead of a typed error; widen if another
    // errno has to map to a Qt socket string.
    let refused = msg.contains("os error 10061") || msg.contains("os error 111");
    let timed_out = msg.contains("os error 10060") || msg.contains("os error 110");
    if refused {
        "Connection refused".into()
    } else if timed_out {
        "Connection timed out".into()
    } else {
        "Unknown error".into()
    }
}

#[cfg(test)]
mod tests {
    use super::bar_text;

    #[test]
    fn bar_matches_the_original_layout() {
        // 40 %: 20 '=', a '>' head, then spaces; percent right-aligned in 3.
        assert_eq!(
            bar_text(2, 5, 0.0),
            format!(
                "[{}>{}] 40 % (2 / 5) avg. speed: {}",
                "=".repeat(20),
                " ".repeat(29),
                crate::tools::human_speed(0.0)
            )
        );
        // A full bar has no head and fills all 50 columns.
        assert_eq!(
            bar_text(5, 5, 0.0),
            format!(
                "[{}] 100 % (5 / 5) avg. speed: {}",
                "=".repeat(50),
                crate::tools::human_speed(0.0)
            )
        );
    }
}
