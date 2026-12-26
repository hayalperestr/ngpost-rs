//! `--check`: verify that the articles of an NZB are available on the servers.
//!
//! Behaviour captured from ngPost v4.16 (see tests/captures.md).

use crate::conf::{Config, ServerConf};
use crate::outln;
use crate::nntp::Connection;
use crate::nzb::parse_nzb_file;
use std::path::Path;
use std::time::{Duration, Instant};

/// Check every article of `path` with NNTP `STAT`; returns the process exit code
/// (0 = nothing missing, 1 = at least one missing).
pub fn check_nzb(
    cfg: &Config,
    servers: &[ServerConf],
    path: &Path,
    debug: u8,
    quiet: bool,
) -> Result<i32, String> {
    let files = parse_nzb_file(path)?;
    if files.is_empty() {
        return Err(format!("No article found in {}", path.display()));
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let total: usize = files.iter().map(|f| f.segments.len()).sum();
    // A file whose yEnc subject declares more parts than the nzb carries is
    // reported up front; those holes count like missing articles at the end.
    let mut declared_missing = 0usize;
    for f in &files {
        let expected = expected_from_subject(&f.subject).unwrap_or(0);
        if debug >= 1 {
            outln!(
                "The file '{}' has {} articles in the nzb (expected: {})",
                f.subject,
                f.segments.len(),
                expected
            );
        }
        if f.segments.len() < expected {
            if !quiet {
                outln!(
                    "- {} missing Article(s) in nzb for '{}'",
                    expected - f.segments.len(),
                    f.subject
                );
            }
            declared_missing += expected - f.segments.len();
        }
    }
    if !quiet {
        outln!("{name} has {total} articles");
    }

    // Servers flagged `NZBCHECK = true`, or every enabled one when none is.
    let mut used: Vec<&ServerConf> = servers
        .iter()
        .filter(|s| s.enabled && s.nzb_check)
        .collect();
    if used.is_empty() {
        used = servers.iter().filter(|s| s.enabled).collect();
    }
    if used.is_empty() {
        return Err("No NNTP server configured to check the articles".into());
    }

    // One slot per connection, capped by the article count and by THREAD.
    let wanted = total.min(cfg.thread.max(1)).max(1);
    let mut slots: Vec<usize> = Vec::with_capacity(wanted);
    'fill: for (si, s) in used.iter().enumerate() {
        for _ in 0..s.connections.max(1) {
            slots.push(si);
            if slots.len() >= wanted {
                break 'fill;
            }
        }
    }
    let connections = slots.len();
    let servers_used = used.iter().filter(|s| s.nzb_check).count().max(1);
    if debug >= 1 {
        outln!("Using {connections} Connections");
    }

    // Articles go round-robin over the connections, in reverse NZB order: the
    // original's debug log and its missing-article lines both come out reversed.
    let mut articles: Vec<String> = files.iter().flat_map(|f| f.segments.iter().cloned()).collect();
    articles.reverse();
    let mut queues: Vec<Vec<String>> = vec![Vec::new(); connections];
    for (i, id) in articles.into_iter().enumerate() {
        queues[i % connections].push(id);
    }

    let timeout = Duration::from_secs(cfg.sock_timeout.max(1));
    let proxy = cfg
        .proxy_socks5
        .as_deref()
        .and_then(|v| crate::nntp::parse_socks5(v).ok());
    let started = Instant::now();
    let missing = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(connections);
        for (w, queue) in queues.iter().enumerate() {
            let server = used[slots[w]];
            let con = w + 1;
            let proxy = proxy.clone();
            handles.push(scope.spawn(move || -> Result<Vec<String>, String> {
                let mut conn = Connection::open(server, proxy.as_ref(), timeout)?;
                if debug >= 1 {
                    outln!("[Con #{con}] Connected");
                }
                let mut miss = Vec::new();
                for id in queue {
                    if debug >= 1 {
                        outln!("[Con #{con}] Checking article <{id}>");
                    }
                    if !conn.stat(id)? {
                        if !quiet {
                            outln!("+ Missing Article on server: <{id}>");
                        }
                        miss.push(id.clone());
                    }
                }
                if debug >= 1 {
                    outln!("[Con #{con}] No more Article");
                }
                Ok(miss)
            }));
        }
        let mut all = Vec::new();
        for h in handles {
            match h.join() {
                Ok(Ok(m)) => all.extend(m),
                Ok(Err(e)) => return Err(e),
                Err(_) => return Err("check thread panicked".into()),
            }
        }
        Ok(all)
    })?;

    let elapsed = started.elapsed();
    let nb_missing = declared_missing + missing.len();
    if !quiet {
        outln!(
            "Nb Missing Article(s): {}/{total} (check done in {} ({} sec) using {connections} connections on {servers_used} server(s))",
            nb_missing,
            fmt_elapsed(elapsed),
            elapsed.as_secs(),
        );
    }
    // Measured on the original: the exit code is the number of missing articles.
    Ok(nb_missing as i32)
}

/// Part count declared by an nzbCheck-style yEnc subject.
///
/// The original matches `^\[\d+/\d+\]\s+.+\(\d+/(\d+)\)$` with
/// `QRegularExpression`; the greedy `.+` makes the last parenthesised part win.
fn expected_from_subject(subject: &str) -> Option<usize> {
    let rest = subject.strip_prefix('[')?;
    let close = rest.find(']')?;
    let (a, b) = rest[..close].split_once('/')?;
    if !all_digits(a) || !all_digits(b) {
        return None;
    }
    let body = rest[close + 1..].trim_start();
    if body.len() == rest[close + 1..].len() || body.is_empty() {
        return None; // the regex needs whitespace then at least one character
    }
    let body = body.strip_suffix(')')?;
    let open = body.rfind('(')?;
    if open == 0 {
        return None; // ".+" needs one character before the parenthesis
    }
    let (n, m) = body[open + 1..].split_once('/')?;
    if !all_digits(n) || !all_digits(m) {
        return None;
    }
    m.parse().ok()
}

fn all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())
}

/// `HH:MM:SS.mmm`, as printed in the check summary.
fn fmt_elapsed(d: Duration) -> String {
    let ms = d.as_millis();
    let s = ms / 1000;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        s / 3600,
        (s % 3600) / 60,
        s % 60,
        ms % 1000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subject_part_count_needs_a_trailing_part_fraction() {
        assert_eq!(expected_from_subject("[1/3] - \"big.bin\" yEnc (1/12)"), Some(12));
        assert_eq!(expected_from_subject("[2/3] \"f rar\" yEnc (2/12)"), Some(12));
        // Our own posted subjects end with the byte size, so nothing is declared.
        assert_eq!(expected_from_subject("[1/1] - \"big.bin\" yEnc (1/1) 5000"), None);
        assert_eq!(expected_from_subject("no brackets at all"), None);
        assert_eq!(expected_from_subject("[1/1] only text"), None);
    }
    #[test]
    fn elapsed_uses_hh_mm_ss_mmm() {
        assert_eq!(fmt_elapsed(Duration::from_millis(12)), "00:00:00.012");
        assert_eq!(
            fmt_elapsed(Duration::from_millis(3_723_456)),
            "01:02:03.456"
        );
    }
}
