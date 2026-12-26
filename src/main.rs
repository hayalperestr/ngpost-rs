//! ngPost v4.16 command line behaviour, clean-room Rust port.

use ngpost_rs::check;
use ngpost_rs::cli::{self, banner, Args, ParseOutcome};
use ngpost_rs::conf::{Config, DispProgress, PackFlag, ServerConf};
use ngpost_rs::lang::{self, Lang, Msg};
use ngpost_rs::post::{build_post, PostOptions, SourceFile};
use ngpost_rs::poster::post;
use ngpost_rs::tools::{self, CompressOptions};
use ngpost_rs::upload;
use ngpost_rs::{errln, out, outln};
use ngpost_rs::util;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// What one finished post contributes to the history line and the post hook.
struct Posted {
    nzb_path: PathBuf,
    bytes: u64,
    speed_bps: f64,
    files: usize,
    articles: usize,
    failed: usize,
}

struct Run {
    args: Args,
    cfg: Config,
    debug: u8,
    /// Set by paths that still post successfully but must exit non-zero.
    exit_code: i32,
}

fn main() {
    std::process::exit(run_main());
}

fn run_main() -> i32 {
    let argv: Vec<String> = std::env::args().collect();
    let exe = argv
        .first()
        .map(|a| {
            Path::new(a)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| a.clone())
        })
        .unwrap_or_else(|| "ngPost".to_string());
    let args = match cli::parse(argv.iter().skip(1).cloned().collect::<Vec<_>>()) {
        ParseOutcome::Args(a) => *a,
        ParseOutcome::Error { message, hint } => {
            // Syntax errors print no banner and no config line.
            errln!("{message}");
            if hint {
                errln!("{}", lang::tr(Lang::En, Msg::ListOptionsHint));
            }
            return 3;
        }
    };
    let debug = args.debug;

    let mut cfg = match resolve_config(&args) {
        Ok(ConfOutcome::Explicit(cfg)) => cfg,
        Ok(ConfOutcome::Default(cfg)) => {
            // Quiet mode is applied before the config load, which silences the line.
            if !args.quiet {
                outln!("Using default config file: ngPost.conf");
            }
            cfg
        }
        Ok(ConfOutcome::Missing) => {
            // The original reports this and carries on with the defaults.
            errln!("The default config file doesn't exist:  \"ngPost.conf\"");
            Config::default()
        }
        Err((message, code)) => {
            errln!("{message}");
            return code;
        }
    };
    // TMP_RAM is reported while the config is read: the storage line on success,
    // accumulated messages (each with a trailing blank line) on error.
    let mut conf_errors = String::new();
    if let Some(ram) = cfg.tmp_ram.clone() {
        if !ram.is_dir() {
            conf_errors.push_str("TMP_RAM should be a directory!...\n");
        } else if !util::is_writable(&ram) {
            conf_errors.push_str("TMP_RAM should be writable!...\n");
        } else if let Some((total, available, fs, root)) = util::volume_info(&ram) {
            outln!(
                "Using RAM Storage {}, root: {}, type: {}, size: {}, available: {}",
                ram.display(),
                root,
                fs,
                util::human_size(total),
                util::human_size(available)
            );
        }
    }
    match cfg.tmp_ram_ratio {
        None if !cfg.tmp_ram_ratio_invalid => {}
        Some(r) if (1.1..=2.0).contains(&r) => {}
        _ => conf_errors.push_str("TMP_RAM_RATIO should be a ratio between 1.1 and 2\n"),
    }
    if !conf_errors.is_empty() {
        errln!("{conf_errors}");
        return 2;
    }

    // Quiet mode also drops the debug level and every progress display.
    let debug = if args.quiet { 0 } else { debug };
    let mut args = args;
    if args.quiet {
        args.disp_progress = Some(DispProgress::None);
    }

    // The original prints the config line first, then the language, then the
    // debug banners.
    if let Some(l) = &args.lang {
        cfg.lang = l.clone();
    }
    let lang = lang::from_code(&cfg.lang);
    // The original echoes the -l/--lang value it was given, lowercased, even
    // for "en" and for codes it does not know.
    if let Some(l) = &args.lang {
        outln!("Lang: {}", l.trim().to_ascii_lowercase());
    }
    if debug >= 1 {
        outln!("Extra logs are ON");
    }
    if debug >= 2 {
        outln!("Full debug logs are ON");
    }

    if args.show_version {
        out!("{}", banner());
        return 0;
    }
    if args.show_help || argv.len() == 1 {
        out!("{}", banner());
        out!("{}", lang::help(&exe, lang));
        return 0;
    }


    // `--check <nzb>` is a mode of its own: no input file, no groups, no posting.
    if let Some(path) = args.check.clone() {
        let servers = servers_from(&args, &cfg);
        return match check::check_nzb(&cfg, &servers, &path, debug, args.quiet) {
            Ok(code) => code,
            Err(e) => {
                // The original reports the problem and still exits successfully.
                errln!("{e}");
                0
            }
        };
    }

    if args.inputs.is_empty() && args.auto.is_empty() && args.monitor.is_empty() {
        errln!("{}", lang::tr(lang, Msg::SyntaxErrorNoInput));
        return 4;
    }
    // The upload URL is validated before anything is posted.
    if let Some(url) = &cfg.nzb_upload_url {
        if !upload::is_supported(url) {
            errln!("{}", upload::unsupported_message(url));
            return 2;
        }
    }

    let mut run = Run {
        args,
        cfg,
        debug,
        exit_code: 0,
    };
    // The keywords reported by --pack come from the config only; CLI flags
    // (--compress, --gen_par2, ...) enable the same behaviour but are not listed.
    let pack_keywords: Vec<&str> = run.cfg.pack.iter().map(|p| p.code()).collect();
    run.apply_cli();

    if run.args.pack_given {
        outln!("PACKing auto using: {}", pack_keywords.join(", "));
    }
    if let Some(code) = run.validate() {
        return code;
    }
    let servers = servers_from(&run.args, &run.cfg);

    let opts = PostOptions {
        from: run.cfg.from.clone(),
        gen_from: run.cfg.gen_from,
        obfuscate: run.cfg.obfuscate,
        groups: run.cfg.groups.clone(),
        msg_id_sig: run.cfg.msg_id.clone(),
        article_size: run.cfg.article_size,
        rm_accents: run.cfg.nzb_rm_accents,
    };

    let result = if !run.args.auto.is_empty() || !run.args.monitor.is_empty() {
        run.run_auto(&servers, &opts)
    } else {
        run.run_quick(&servers, &opts)
    };
    match result {
        Ok(()) => run.exit_code,
        Err(e) => {
            if !e.is_empty() {
                errln!("{e}");
            }
            1
        }
    }
}

enum ConfOutcome {
    /// `-c <path>`: the original prints no config line.
    Explicit(Config),
    /// `ngPost.conf` in the working directory was used.
    Default(Config),
    /// No `ngPost.conf` in the working directory (the executable's directory is not searched).
    Missing,
}

fn resolve_config(args: &Args) -> Result<ConfOutcome, (String, i32)> {
    if let Some(p) = &args.conf_path {
        return match Config::load(p) {
            Ok((cfg, _)) => Ok(ConfOutcome::Explicit(cfg)),
            Err(_) => Err((
                format!("The config file '{}' is not readable...", p.display()),
                2,
            )),
        };
    }
    let default = Path::new("ngPost.conf");
    if default.exists() {
        return match Config::load(default) {
            Ok((cfg, _)) => Ok(ConfOutcome::Default(cfg)),
            Err(e) => Err((format!("Could not load config: {e}"), 1)),
        };
    }
    Ok(ConfOutcome::Missing)
}

fn servers_from(args: &Args, cfg: &Config) -> Vec<ServerConf> {
    if !args.servers.is_empty() {
        return args.servers.clone();
    }
    if let Some(s) = &args.single_server {
        return vec![s.clone()];
    }
    cfg.servers.clone()
}

impl Run {
    fn apply_cli(&mut self) {
        let a = &self.args;
        let c = &mut self.cfg;
        if let Some(g) = &a.groups {
            c.groups = g.clone();
        }
        if let Some(f) = &a.from {
            c.from = Some(f.clone());
        }
        if a.gen_from {
            c.gen_from = true;
        }
        if a.obfuscate {
            c.obfuscate = true;
        }

        if let Some(v) = &a.msg_id {
            c.msg_id = v.clone();
        }

        if let Some(v) = a.disp_progress {
            c.disp_progress = v;
        }
        if let Some(v) = &a.tmp_dir {
            c.tmp_dir = v.clone();
        }
        if let Some(v) = &a.rar_path {
            c.rar_path = Some(v.clone());
        }
        if let Some(v) = a.rar_size {
            c.rar_size = v;
        }
        if let Some(v) = a.rar_max {
            c.rar_max = v;
        }
        if let Some(v) = a.par2_pct {
            c.par2_pct = v;
        }
        if let Some(v) = &a.par2_path {
            c.par2_path = Some(v.clone());
        }
        if let Some(v) = &a.rar_name {
            c.rar_name = Some(v.clone());
        }
        if let Some(v) = &a.rar_pass {
            c.rar_pass = Some(v.clone());
        }
        if let Some(v) = a.length_name {
            c.length_name = v;
        }
        if let Some(v) = a.length_pass {
            c.length_pass = v;
        }
        if a.rar_no_root_folder {
            c.rar_no_root_folder = true;
        }
        // PACK only counts with --pack on the command line.
        if !a.pack_given {
            c.pack.clear();
        }
        for (k, v) in &a.meta {
            c.meta.push((k.clone(), v.clone()));
        }
        if a.compress {
            c.pack.push(PackFlag::Compress);
        }
        if a.gen_name {
            c.pack.push(PackFlag::GenName);
        }
        if a.gen_pass {
            c.pack.push(PackFlag::GenPass);
        }
        if a.gen_par2 {
            c.pack.push(PackFlag::GenPar2);
        }
        if let Some(l) = &a.lang {
            c.lang = l.clone();
        }
    }

    /// Startup checks in the original's order; returns the exit code to use.
    fn validate(&mut self) -> Option<i32> {
        if let Some(value) = &self.cfg.proxy_socks5 {
            if let Err(e) = ngpost_rs::nntp::parse_socks5(value) {
                errln!("{e}");
                return Some(2);
            }
        }
        if !self.cfg.nzb_path.as_os_str().is_empty() && !util::is_writable(&self.cfg.nzb_path) {
            errln!("the nzbPath '{}' is not writable...", self.cfg.nzb_path.display());
            outln!();
            return Some(2);
        }
        if self.args.rm_posted && self.args.auto.is_empty() && self.args.monitor.is_empty() {
            errln!("Error syntax: --del option is only available with --auto or --monitor");
            return Some(5);
        }
        let compress = self.compression().is_some();
        let gen_par2 = self.cfg.pack.contains(&PackFlag::GenPar2);
        if !self.args.auto.is_empty() && !compress && !gen_par2 {
            // ponytail: PACK keywords from the config only count with --pack, like the original.
            errln!("Error syntax: --auto only works with --compress or --gen_par2 or --pack with at least the keywords COMPRESS or GEN_PAR2 in PACK config");
            return Some(6);
        }
        for dir in &self.args.auto {
            if !dir.is_dir() {
                errln!("Error syntax: --auto only uses folders as argument...");
                return Some(7);
            }
        }
        if !self.args.monitor.is_empty()
            && !compress
            && !(gen_par2 && self.cfg.monitor_ignore_dir)
        {
            errln!("Error syntax: --monitor only works with --compress or with --gen_par2 ONLY IF MONITOR_IGNORE_DIR is enabled in config (--pack can be used)");
            return Some(8);
        }
        for dir in &self.args.monitor {
            if !dir.is_dir() {
                errln!("Error syntax: --monitor only uses folders as argument...");
                return Some(9);
            }
        }
        // Numeric server options and -S are validated here, after the config line.
        if let Some(raw) = self.args.thread_raw.clone() {
            match raw.trim().parse::<usize>() {
                Ok(n) => self.cfg.thread = n.max(1),
                Err(_) => {
                    errln!("You should give an integer for the number of threads (option -t)");
                    return Some(10);
                }
            }
        }
        if let Some(raw) = self.args.article_size_raw.clone() {
            match raw.trim().parse::<u64>() {
                Ok(n) => self.cfg.article_size = n,
                Err(_) => {
                    errln!("You should give an integer for the article size (option -a)");
                    return Some(11);
                }
            }
        }
        if let Some(raw) = self.args.retry_raw.clone() {
            match raw.trim().parse::<u16>() {
                Ok(n) => self.cfg.retry = n as usize,
                Err(_) => {
                    errln!("You should give an unisgned integer for the number of retry for posting an Article (option -r)");
                    return Some(12);
                }
            }
        }
        if gen_par2 && self.cfg.par2_pct == 0 && self.cfg.par2_args.trim().is_empty() {
            errln!("Error: can't generate par2 if the redundancy percentage is null or PAR2_ARGS is not provided...");
            errln!("Either use --par2_pct or set PAR2_PCT or PAR2_ARGS in the config file.");
            return Some(13);
        }
        for raw in &self.args.servers_raw {
            match cli::parse_server(raw) {
                Ok(server) => self.args.servers.push(server),
                Err(e) => {
                    errln!("{e}");
                    return Some(14);
                }
            }
        }
        // The command-line server is built only when -h/--host is given:
        // -P, -u, -p, -s and -n on their own are silently ignored, and their
        // integer checks only run inside this branch.
        if self.args.host_raw.is_some() {
            let mut server = ServerConf::default_for(self.args.host_raw.as_deref().unwrap_or(""));
            server.ssl = self.args.ssl_raw;
            server.port = if server.ssl { 563 } else { 119 };
            if let Some(raw) = self.args.port_raw.clone() {
                match raw.trim().parse::<u16>() {
                    Ok(p) => server.port = p,
                    Err(_) => {
                        errln!("You should give an integer for the port (option -P)");
                        return Some(15);
                    }
                }
            }
            server.user = self.args.user_raw.clone().unwrap_or_default();
            server.pass = self.args.pass_raw.clone().unwrap_or_default();
            if let Some(raw) = self.args.conn_raw.clone() {
                match raw.trim().parse::<usize>() {
                    Ok(n) => server.connections = n.max(1),
                    Err(_) => {
                        errln!("You should give an integer for the number of connections (option -n)");
                        return Some(16);
                    }
                }
            }
            self.args.single_server = Some(server);
        }
        for input in &self.args.inputs {
            if !input.exists() {
                errln!("Error: the input file '{}' is not readable...", input.display());
                return Some(17);
            }
        }
        // A folder input without --compress posts its own files only.
        if self.compression().is_none() {
            for input in &self.args.inputs {
                if input.is_dir()
                    && !tools::scan_auto(input)
                        .unwrap_or_default()
                        .iter()
                        .any(|p| !p.is_dir())
                {
                    errln!(
                        "Error: the input folder '{}' has no files... (no recursivity without --compress)",
                        util::forward(&util::absolute(input))
                    );
                    return Some(17);
                }
            }
        }
        None
    }

    fn compression(&self) -> Option<CompressOptions> {
        if !self.cfg.pack.contains(&PackFlag::Compress) {
            return None;
        }
        let mut o = CompressOptions::from_config(&self.cfg);
        o.gen_name = self.cfg.pack.contains(&PackFlag::GenName);
        o.gen_pass = self.cfg.pack.contains(&PackFlag::GenPass);
        Some(o)
    }

    /// par2 runs only for the GEN_PAR2 keyword; PAR2_PCT alone is inert.
    fn wants_par2(&self) -> bool {
        self.cfg.pack.contains(&PackFlag::GenPar2)
    }

    /// Temporary directory for one post, using TMP_RAM when it has room.
    /// Compressing needs room for the whole archive (ratio x size), par2 only for the
    /// recovery volumes ((ratio - 1) x size).
    fn tmp_dir_for(&self, entries: &[PathBuf], par2_only: bool) -> Result<PathBuf, String> {
        let need: u64 = entries.iter().map(|e| util::dir_size(e)).sum();
        if let Some(ram) = &self.cfg.tmp_ram {
            let ratio = self.cfg.tmp_ram_ratio.unwrap_or(1.1);
            let size = need as f64;
            let wanted = if par2_only {
                (ratio - 1.0) * size
            } else {
                ratio * size
            };
            if let Some(free) = util::free_space(ram) {
                if wanted < free as f64 {
                    if par2_only {
                        outln!(
                            "Using TMP_RAM path as temporary folder for par2. Post size: {}",
                            util::human_size(need)
                        );
                    } else {
                        outln!(
                            "Using TMP_RAM path as temporary folder. Post size: {}",
                            util::human_size(need)
                        );
                    }
                    return Ok(ram.clone());
                }
                if par2_only {
                    errln!(
                        "Couldn't use TMP_RAM as there is not enough space: {} available for a par2 volume using TMP_RAM_RATIO of {}",
                        util::human_size(free),
                        util::human_size(wanted as u64)
                    );
                } else {
                    errln!(
                        "Couldn't use TMP_RAM as there is not enough space: {} available for a Post with ratio of {}",
                        util::human_size(free),
                        util::human_size(wanted as u64)
                    );
                }
            }
        }
        if self.cfg.tmp_dir.as_os_str().is_empty() {
            return Err("NO_POSSIBLE_COMPRESSION: You must define the temporary directory...".into());
        }
        Ok(self.cfg.tmp_dir.clone())
    }

    /// One post for 'entries' (CLI inputs: files or directories) into 'nzb_path'.
    /// 'initial_pass' is the rar password the NZB advertises before compression
    /// runs: the -i path keeps a configured RAR_PASS, the auto/monitor path clears it.
    fn post_inputs(
        &mut self,
        entries: &[PathBuf],
        nzb_path: &Path,
        servers: &[ServerConf],
        opts: &PostOptions,
        initial_pass: &str,
        input_debug: bool,
    ) -> Result<(), String> {
        let base = nzb_path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "post".into());
        let compress = self.compression();
        let mut browse: Vec<PathBuf> = Vec::new();
        if compress.is_none() {
            for e in entries {
                if e.is_dir() {
                    // Only the folder's own files: subfolders need --compress.
                    browse.extend(
                        tools::scan_auto(e)?
                            .into_iter()
                            .filter(|p| !p.is_dir()),
                    );
                } else {
                    browse.push(e.clone());
                }
            }
        }
        if input_debug && self.debug >= 1 {
            for e in entries {
                if compress.is_some() {
                    if e.is_dir() {
                        outln!(
                            "+ Adding folder to Compress: {}",
                            util::forward(&util::absolute(e))
                        );
                    } else {
                        outln!("+ File to compress: {}", display_name(e));
                    }
                } else if e.is_dir() {
                    for f in browse.iter().filter(|f| f.parent() == Some(e.as_path())) {
                        outln!("+ subFile to post: {}", display_name(f));
                    }
                } else {
                    outln!("+ File to post: {}", display_name(e));
                }
            }
        }
        outln!();
        outln!();
        outln!(
            "[{}] Start posting: {}",
            util::now_stamp(),
            display_name(nzb_path)
        );
        let mut archive = (String::new(), initial_pass.to_string());
        let mut archive_dir: Option<PathBuf> = None;
        let mut files: Vec<PathBuf>;
        match compress {
            Some(o) => {
                let tmp = self.tmp_dir_for(entries, false)?;
                let c = tools::compress_inputs(entries, &base, &tmp, &o, self.debug)?;
                archive = (c.archive_name.clone(), c.archive_pass.clone());
                files = c.files;
                if self.wants_par2() {
                    tools::par2_create_archive(
                        &self.cfg,
                        &c.dir,
                        &c.archive_name,
                        c.ext,
                        self.cfg.par2_pct,
                        self.debug,
                    )?;
                    files = tools::collect_volumes(&c.dir, &c.archive_name)?;
                }
                archive_dir = Some(c.dir);
            }
            None => {
                files = browse;
                if self.wants_par2() {
                    let tmp = self.tmp_dir_for(entries, true)?;
                    let base_dir = entries
                        .first()
                        .map(|e| util::absolute(e))
                        .and_then(|e| {
                            if e.is_dir() {
                                Some(e)
                            } else {
                                e.parent().map(Path::to_path_buf)
                            }
                        })
                        .unwrap_or_default();
                    let created = tools::par2_create_sources(
                        &self.cfg,
                        &tmp,
                        &base,
                        &base_dir,
                        &files,
                        self.cfg.par2_pct,
                        self.debug,
                    )?;
                    files.extend(created);
                    // The original removes its temporary archive folder on success.
                    archive_dir = Some(tmp.join(&base));
                }
            }
        }
        outln!(
            "[{}] Number of available Nntp Connections: {}",
            util::now_stamp(),
            enabled_connections(servers)
        );
        if servers.is_empty() {
            return Err(lang::tr(lang::from_code(&self.cfg.lang), Msg::NoServer).to_string());
        }
        let mut sources = Vec::new();
        for p in &files {
            sources.push(SourceFile::from_path(p).map_err(|e| format!("{}: {e}", p.display()))?);
        }
        let plans = build_post(&sources, opts).map_err(|e| e.to_string())?;
        let wanted: u64 = plans.iter().map(|p| p.size).sum();
        let nb_files = plans.len();
        let started = Instant::now();
        let outcome = post(
            plans,
            &self.cfg,
            servers,
            nzb_path,
            self.debug,
            &archive.1,
        )?;
        let bytes = if outcome.bytes > 0 {
            outcome.bytes
        } else {
            wanted
        };
        let compressed = !archive.0.is_empty();
        let stamp = util::now_stamp();
        let secs = started.elapsed().as_secs_f64().max(0.001);
        if self.debug >= 1 {
            outln!("Finishing posting...");
        }
        let posted = self.summary_block(
            bytes,
            bytes,
            secs,
            &stamp,
            servers,
            &outcome.nzb_path,
            &display_name(nzb_path),
            outcome.renamed,
            self.cfg.monitor_nzb_folders && (self.args.auto.is_empty() == false || !self.args.monitor.is_empty()),
            compressed,
            &archive,
            nb_files,
            outcome.posted + outcome.failed,
            outcome.failed,
        );
        self.finish(&posted, &archive, &self.cfg.from.clone().unwrap_or_default())?;
        if !self.cfg.keep_rar {
            if let Some(dir) = archive_dir {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
        Ok(())
    }

    /// One post: every input (compressed when configured) is posted in a single NZB.
    fn run_quick(&mut self, servers: &[ServerConf], opts: &PostOptions) -> Result<(), String> {
        let nzb_path = match &self.args.output {
            Some(p) => p.clone(),
            None => {
                let first = self
                    .args
                    .inputs
                    .first()
                    .cloned()
                    .unwrap_or_else(|| PathBuf::from("post"));
                let name = util::file_stem(&display_name(&first)).to_string();
                let file = format!("{name}.nzb");
                match self.nzb_output_dir() {
                    Some(dir) => dir.join(file),
                    None => PathBuf::from(file),
                }
            }
        };
        let entries = self.args.inputs.clone();
        let pass = self.cfg.rar_pass.clone().unwrap_or_default();
        self.post_inputs(&entries, &nzb_path, servers, opts, &pass, true)
    }

    /// --auto / --monitor: each entry becomes its own post.
    fn run_auto(&mut self, servers: &[ServerConf], opts: &PostOptions) -> Result<(), String> {
        let mut entries: Vec<PathBuf> = Vec::new();
        for dir in self.args.auto.clone() {
            outln!("===> Auto dir: {}", util::forward(&util::absolute(&dir)));
            let scanned = tools::scan_auto(&dir)?;
            let dirs: Vec<String> = scanned
                .iter()
                .filter(|p| p.is_dir())
                .map(|d| display_name(d))
                .collect();
            if self.compression().is_none() && !dirs.is_empty() {
                errln!("Error: you can only --auto without compression on folders that DON'T have any subfolders.");
                errln!(
                    "That's not the case for '{}' which contains folders: {}",
                    display_name(&dir),
                    dirs.join(", ")
                );
                return Err(String::new());
            }
            entries.extend(scanned);
        }
        let monitors: Vec<PathBuf> = self.args.monitor.clone();
        for dir in &monitors {
            outln!(
                "[FolderMonitor] start monitoring: {} (delay: {}ms)",
                util::forward(&util::absolute(dir)),
                self.cfg.monitor_sec_delay_scan.max(1) * 1000
            );
        }
        let mut states: Vec<tools::MonitorState> = monitors
            .iter()
            .map(|d| tools::MonitorState::new(&self.cfg, d, self.debug))
            .collect();
        loop {
            for (dir, state) in monitors.iter().zip(states.iter_mut()) {
                for entry in state.new_entries(dir)? {
                    outln!(
                        "Processing new incoming file: {}",
                        util::forward(&util::absolute(&entry))
                    );
                    entries.push(entry);
                }
            }
            if entries.is_empty() && monitors.is_empty() {
                return Err("No file or folder found to post".into());
            }
            for entry in std::mem::take(&mut entries) {
                // One NZB per entry: "<name>.nzb" (name = folder name or, for a
                // file, its stem), in the -o folder or else the current folder.
                let name = auto_nzb_name(&entry);
                let folder = display_name(&entry.parent().unwrap_or(Path::new(".")));
                let nzb_path = match (self.cfg.monitor_nzb_folders, self.nzb_output_dir()) {
                    (true, Some(d)) => d.join(&folder).join(format!("{name}.nzb")),
                    (true, None) => PathBuf::from(&folder).join(format!("{name}.nzb")),
                    (false, Some(d)) => d.join(format!("{name}.nzb")),
                    (false, None) => PathBuf::from(format!("{name}.nzb")),
                };
                if let Some(parent) = nzb_path.parent() {
                    if self.cfg.monitor_nzb_folders && !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)
                            .map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
                    }
                }
                // A pending auto/monitor job starts with an empty rar password.
                self.post_inputs(&[entry.clone()], &nzb_path, servers, opts, "", false)?;
                if self.args.rm_posted {
                    let kind = if entry.is_dir() { "folder" } else { "file" };
                    outln!(
                        "Deleting posted {kind}: {}",
                        util::forward(&util::absolute(&entry))
                    );
                    remove_entry(&entry)?;
                }
            }
            if monitors.is_empty() {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_secs(
                self.cfg.monitor_sec_delay_scan.max(1),
            ));
        }
    }
    /// Folder the NZB goes in: the -o parent when given, else the configured
    /// nzbPath, else the current folder (None -> a bare relative name).
    fn nzb_output_dir(&self) -> Option<PathBuf> {
        self.args
            .output
            .as_ref()
            .and_then(|p| p.parent())
            .filter(|d| !d.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .or_else(|| {
                let dir = &self.cfg.nzb_path;
                if dir.as_os_str().is_empty() { None } else { Some(dir.clone()) }
            })
    }
    /// The upload size / nzb file summary printed once (or twice) per post.
    #[allow(clippy::too_many_arguments)]
    fn summary_block(
        &self,
        size_bytes: u64,
        total_bytes: u64,
        secs: f64,
        stamp: &str,
        servers: &[ServerConf],
        nzb_path: &Path,
        nzb_label: &str,
        renamed: bool,
        folder_mode: bool,
        compressed: bool,
        archive: &(String, String),
        nb_files: usize,
        articles: usize,
        failed: usize,
    ) -> Posted {
        let connections = enabled_connections(servers);
        let threads = display_threads(&self.cfg, connections);
        let display = util::nzb_display(nzb_path, renamed, folder_mode);
        outln!(
            "[{}] Upload size: {} in {} ({:.0} sec)                  => average speed: {} ({} connections on {} threads)",
            stamp,
            util::human_size(size_bytes),
            fmt_elapsed(secs),
            secs,
            tools::human_speed(size_bytes as f64 / secs.max(0.001)),
            connections,
            threads
        );
        outln!("[{}] nzb file: {}", stamp, display);
        let nzb_name = nzb_label;
        if compressed {
            if archive.1.is_empty() {
                outln!("[{}] file: {nzb_name}, rar name: {}", stamp, archive.0);
            } else {
                outln!(
                    "[{}] file: {}, rar name: {}, rar pass: {}",
                    stamp,
                    nzb_name,
                    archive.0,
                    archive.1
                );
            }
            outln!();
        } else {
            outln!();
            outln!();
        }
        Posted {
            nzb_path: nzb_path.to_path_buf(),
            bytes: total_bytes,
            speed_bps: total_bytes as f64 / secs.max(0.001),
            files: nb_files,
            articles,
            failed,
        }
    }

    fn finish(
        &self,
        posted: &Posted,
        archive: &(String, String),
        from: &str,
    ) -> Result<(), String> {
        let nzb_path = &posted.nzb_path;
        let nzb_name = nzb_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if let Some(hist) = &self.cfg.post_history {
            let speed = tools::human_speed(posted.speed_bps);
            tools::append_history(
                hist,
                self.cfg.field_separator,
                &tools::HistoryRow {
                    nzb_name: &nzb_name,
                    size: posted.bytes,
                    speed: &speed,
                    archive_name: &archive.0,
                    archive_pass: &archive.1,
                    groups: &self.cfg.groups,
                    from,
                },
            )?;
        }
        for cmd in &self.cfg.nzb_post_cmds {
            let ctx = tools::PostCmdContext {
                nzb_path: &nzb_path.to_string_lossy(),
                groups: &self.cfg.groups,
                archive_name: &archive.0,
                archive_pass: &archive.1,
                size_bytes: posted.bytes,
                nb_files: posted.files,
                nb_articles: posted.articles,
                nb_articles_failed: posted.failed,
            };
            let expanded = tools::substitute_post_cmd(cmd, &ctx);
            let code = tools::run_shell_code(&expanded)?;
            if self.debug >= 1 {
                outln!("NZB Post cmd: {expanded} exitcode: {code}");
            }
        }
        if let Some(url) = &self.cfg.nzb_upload_url {
            // The upload is best effort: the original prints nothing about it.
            if let Err(e) = upload::upload_nzb(url, nzb_path) {
                if self.debug >= 1 {
                    errln!("NZB upload failed: {e}");
                }
            }
        }
        if let Some(cmd) = &self.cfg.shutdown_cmd {
            tools::run_shell(cmd)?;
        }
        Ok(())
    }
}

fn display_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| p.to_string_lossy().to_string())
}

fn auto_nzb_name(p: &Path) -> String {
    if p.is_dir() {
        display_name(p)
    } else {
        util::file_stem(&display_name(p)).to_string()
    }
}

fn enabled_connections(servers: &[ServerConf]) -> usize {
    servers
        .iter()
        .filter(|s| s.enabled)
        .map(|s| s.connections)
        .sum()
}

/// Poster threads shown in the summary: the configured thread count, or the
/// core count when unset. The connection count does not cap it.
fn display_threads(cfg: &Config, _connections: usize) -> usize {
    if cfg.thread > 0 {
        cfg.thread as usize
    } else {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
    }
}

/// `HH:MM:SS.mmm`, the duration format of the posting summary.
fn fmt_elapsed(secs: f64) -> String {
    let ms = (secs.max(0.0) * 1000.0) as u64;
    format!(
        "{:02}:{:02}:{:02}.{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}


fn remove_entry(p: &Path) -> Result<(), String> {
    if p.is_dir() {
        std::fs::remove_dir_all(p).map_err(|e| format!("Could not delete {}: {e}", p.display()))
    } else {
        std::fs::remove_file(p).map_err(|e| format!("Could not delete {}: {e}", p.display()))
    }
}