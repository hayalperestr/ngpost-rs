//! External tools (RAR/7z, par2), folder scanning, history and post hooks.

use crate::conf::Config;
use crate::util;
use crate::{errln, out, outln};
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

// ---- compression ----------------------------------------------------------

/// Everything the compressor needs, taken from the config once.
#[derive(Clone, Debug, Default)]
pub struct CompressOptions {
    pub rar_path: Option<PathBuf>,
    pub rar_extra: Vec<String>,
    pub rar_size: u64,
    pub rar_max: usize,
    pub rar_name: Option<String>,
    pub rar_pass: Option<String>,
    pub length_name: usize,
    pub length_pass: usize,
    pub gen_name: bool,
    pub gen_pass: bool,
    pub rar_no_root_folder: bool,
}

impl CompressOptions {
    pub fn from_config(cfg: &Config) -> Self {
        Self {
            rar_path: cfg.rar_path.clone(),
            rar_extra: cfg.rar_extra.clone(),
            rar_size: cfg.rar_size,
            rar_max: cfg.rar_max,
            rar_name: cfg.rar_name.clone(),
            rar_pass: cfg.rar_pass.clone(),
            length_name: cfg.length_name,
            length_pass: cfg.length_pass,
            gen_name: false,
            gen_pass: false,
            rar_no_root_folder: cfg.rar_no_root_folder,
        }
    }
}

pub struct Compressed {
    pub files: Vec<PathBuf>,
    pub archive_name: String,
    pub archive_pass: String,
    pub ext: &'static str,
    pub dir: PathBuf,
}

/// Folder sizes summed over every entry (files count with their own size).
fn entries_size(entries: &[PathBuf]) -> u64 {
    entries.iter().map(|e| util::dir_size(e)).sum()
}

/// Volume size in MB, clamped so the archive never has more than RAR_MAX parts.
fn volume_size(size: u64, rar_size: u64, rar_max: usize) -> (u64, bool) {
    let mb = size / 1_048_576;
    if rar_size > 0 && rar_max > 0 && mb / rar_size > rar_max as u64 {
        (mb / rar_max as u64 + 1, true)
    } else {
        (rar_size, false)
    }
}

fn is_7z(o: &CompressOptions) -> bool {
    o.rar_path
        .as_ref()
        .map(|p| p.to_string_lossy().to_ascii_lowercase().contains("7z"))
        .unwrap_or(false)
}

/// One archive holding every entry, in <tmp>/<base>/<base>.<rar|7z>.
pub fn compress_inputs(
    entries: &[PathBuf],
    base: &str,
    tmp: &Path,
    o: &CompressOptions,
    debug: u8,
) -> Result<Compressed, String> {
    let exe = o.rar_path.clone().ok_or_else(|| {
        "Error: you must provide the RAR path (RAR_PATH in config or --rar_path)".to_string()
    })?;
    let ext: &'static str = if is_7z(o) { "7z" } else { "rar" };
    let archive_name = if o.gen_name {
        util::random_alnum(o.length_name.max(1))
    } else if let Some(n) = &o.rar_name {
        n.clone()
    } else {
        base.to_string()
    };
    let archive_pass = if o.gen_pass {
        util::random_alnum(o.length_pass.max(1))
    } else {
        o.rar_pass.clone().unwrap_or_default()
    };
    // The original builds the folder as "tmp/name" from the raw config value, so a
    // TMP_RAM path keeps its backslashes and only the appended slash is forward.
    let folder = format!("{}/{}", tmp.display(), archive_name);
    let dir = PathBuf::from(&folder);
    if dir.exists() {
        return Err(format!(
            "The temporary directory '{folder}' already exists... (either remove it or change the archive name)"
        ));
    }
    std::fs::create_dir_all(&dir)
        .map_err(|_| format!("Couldn't create the temporary folder: '{folder}'..."))?;
    let target = format!("{folder}/{archive_name}.{ext}");
    let has_dir = entries.iter().any(|e| e.is_dir());

    let mut args: Vec<String> = vec!["a".into()];
    if is_7z(o) {
        if o.rar_extra.is_empty() {
            args.push("-mx0".into());
            args.push("-mhe=on".into());
        } else {
            args.extend(o.rar_extra.iter().cloned());
        }
        if !archive_pass.is_empty() {
            // 7z spells the password flag -p; rar uses -hp.
            args.push(format!("-p{archive_pass}"));
        }
    } else {
        args.push("-ep1".into());
        if o.rar_extra.is_empty() {
            args.push("-m0".into());
        } else {
            args.extend(o.rar_extra.iter().cloned());
        }
        args.push("-idp".into());
        if !archive_pass.is_empty() {
            args.push(format!("-hp{archive_pass}"));
        }
    }
    let size = entries_size(entries);
    let (volume, clamped) = volume_size(size, o.rar_size, o.rar_max);
    if volume > 0 {
        if clamped {
            outln!("postSize: {} MB => volSize: {}", size / 1_048_576, volume);
        }
        args.push(format!("-v{volume}m"));
    }
    args.push(target.clone());
    for e in entries {
        let mut path = util::forward(&util::absolute(e));
        // A single folder keeps its contents at the archive root.
        if o.rar_no_root_folder && entries.len() == 1 && e.is_dir() {
            path.push('/');
        }
        args.push(path);
    }
    if has_dir {
        args.push("-r".into());
    }
    outln!(
        "[{}] Compressing files: {} {}",
        util::now_stamp(),
        exe.display(),
        args.join(" ")
    );
    outln!();
    let code = run_exe_capture(&exe, &args, 1, debug)?;
    if debug > 0 {
        outln!("=> rar exit code: {code}");
    }
    outln!();
    outln!();
    if code != 0 {
        return Err(format!("Error: {} failed with exit code {code}", exe.display()));
    }
    let files = collect_volumes(&dir, &archive_name)?;
    Ok(Compressed {
        files,
        archive_name,
        archive_pass,
        ext,
        dir,
    })
}

/// The archive file plus every volume, sorted.
pub fn collect_volumes(dir: &Path, name: &str) -> Result<Vec<PathBuf>, String> {
    let prefix = format!("{name}.");
    let mut files: Vec<PathBuf> = Vec::new();
    for entry in
        std::fs::read_dir(dir).map_err(|e| format!("Could not read {}: {e}", dir.display()))?
    {
        let path = entry.map_err(|e| e.to_string())?.path();
        if !path.is_file() {
            continue;
        }
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        if file_name.starts_with(&prefix) {
            files.push(path);
        }
    }
    files.sort();
    if files.is_empty() {
        return Err(format!("No archive found in {}", dir.display()));
    }
    Ok(files)
}

// ---- par2 -----------------------------------------------------------------

fn par2_program(cfg: &Config) -> PathBuf {
    if let Some(path) = &cfg.par2_path {
        return path.clone();
    }
    // The original falls back to the par2 shipped next to its executable.
    let name = if cfg!(windows) { "par2.exe" } else { "par2" };
    let embedded = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join(name)));
    match embedded {
        Some(path) if path.is_file() => path,
        _ => PathBuf::from(name),
    }
}

fn par2_base_args(cfg: &Config) -> Vec<String> {
    let args = cfg.par2_args.trim();
    if args.is_empty() {
        vec!["c".into(), "-l".into(), "-m1024".into()]
    } else {
        args.split_whitespace().map(|s| s.to_string()).collect()
    }
}

fn par2_run(cfg: &Config, args: Vec<String>, debug: u8) -> Result<(), String> {
    let exe = par2_program(cfg);
    let cmdline = format!("{} {}", exe.display(), args.join(" "));
    outln!("[{}] Generating par2: {cmdline}", util::now_stamp());
    let code = run_exe_capture(&exe, &args, 42, debug)?;
    if debug >= 1 {
        outln!("=> par2 exit code: {code}");
    }
    outln!();
    outln!();
    if code != 0 {
        return Err(format!("Error: par2 failed with exit code {code}"));
    }
    Ok(())
}

/// par2 over the archive volumes created by compress_inputs.
pub fn par2_create_archive(
    cfg: &Config,
    dir: &Path,
    base: &str,
    ext: &str,
    pct: u64,
    debug: u8,
) -> Result<(), String> {
    let mut args = par2_base_args(cfg);
    args.push(format!("-r{pct}"));
    args.push(util::forward(&dir.join(format!("{base}.par2"))));
    args.push(util::forward(&dir.join(format!("{base}*{ext}"))));
    args.push("-q".into());
    par2_run(cfg, args, debug)
}

/// par2 over the raw inputs (no compression).
pub fn par2_create_sources(
    cfg: &Config,
    tmp: &Path,
    base: &str,
    base_dir: &Path,
    files: &[PathBuf],
    pct: u64,
    debug: u8,
) -> Result<Vec<PathBuf>, String> {
    let dir = tmp.join(base);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;
    let mut args = par2_base_args(cfg);
    args.push(format!("-r{pct}"));
    // Windows par2 fills -B with the folder of the first file, then the par2
    // target, then every source: all absolute and backslash-separated, and no
    // -q (only the compressed branch passes it).
    if !base_dir.as_os_str().is_empty() {
        args.push("-B".into());
        args.push(util::back(&util::absolute(base_dir)));
    }
    args.push(util::back(&dir.join(format!("{base}.par2"))));
    for f in files {
        args.push(util::back(&util::absolute(f)));
    }
    par2_run(cfg, args, debug)?;
    let mut created: Vec<PathBuf> = Vec::new();
    for entry in
        std::fs::read_dir(&dir).map_err(|e| format!("Could not read {}: {e}", dir.display()))?
    {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().map(|e| e == "par2").unwrap_or(false) {
            created.push(path);
        }
    }
    created.sort();
    Ok(created)
}

// ---- folder scanning ------------------------------------------------------

/// Direct children (files and folders) in one name-sorted list, like
/// QDir::entryInfoList(QDir::Files|QDir::Dirs, QDir::Name).
pub fn scan_auto(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for entry in
        std::fs::read_dir(dir).map_err(|e| format!("Could not read {}: {e}", dir.display()))?
    {
        paths.push(entry.map_err(|e| e.to_string())?.path());
    }
    paths.sort();
    Ok(paths)
}

/// What the folder monitor has already handled; a file counts as stable once a
/// later scan still sees the same size.
pub struct MonitorState {
    pending: HashMap<PathBuf, u64>,
    seen: HashSet<PathBuf>,
    extensions: Vec<String>,
    ignore_dir: bool,
    debug: u8,
}

impl Default for MonitorState {
    fn default() -> Self {
        Self {
            pending: HashMap::new(),
            seen: HashSet::new(),
            extensions: Vec::new(),
            ignore_dir: false,
            debug: 0,
        }
    }
}

impl MonitorState {
    /// Files already in the folder at startup are the baseline, like
    /// FolderScan's initial previousScan: only later arrivals are posted.
    pub fn new(cfg: &Config, dir: &Path, debug: u8) -> Self {
        Self {
            seen: scan_auto(dir).unwrap_or_default().into_iter().collect(),
            extensions: cfg.monitor_extensions.clone(),
            ignore_dir: cfg.monitor_ignore_dir,
            debug,
            ..Default::default()
        }
    }

    /// MONITOR_EXTENSIONS matches the extension case-sensitively, without the dot.
    fn wanted(&self, path: &Path) -> bool {
        if self.extensions.is_empty() {
            return true;
        }
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default();
        self.extensions.iter().any(|wanted| *wanted == ext)
    }

    fn ready(&mut self, path: &Path, size: u64) -> bool {
        if self.pending.get(path).map(|s| *s == size).unwrap_or(false) {
            self.pending.remove(path);
            return true;
        }
        self.pending.insert(path.to_path_buf(), size);
        false
    }

    /// New files/folders under dir whose size did not change since last scan.
    pub fn new_entries(&mut self, dir: &Path) -> Result<Vec<PathBuf>, String> {
        let mut out = Vec::new();
        for path in scan_auto(dir)? {
            if self.seen.contains(&path) {
                continue;
            }
            if path.is_dir() {
                if self.ignore_dir {
                    self.seen.insert(path.clone());
                    if self.debug > 0 {
                        outln!(
                            "MONITOR_IGNORE_DIR ON => Ignoring new incoming folder {}",
                            util::forward(&util::absolute(&path))
                        );
                    }
                    continue;
                }
                self.seen.insert(path.clone());
                out.push(path);
                continue;
            }
            if !self.wanted(&path) {
                // Ignored files count as scanned, like the original's previousScan.
                self.seen.insert(path.clone());
                if self.debug > 0 {
                    outln!(
                        "MONITOR_EXTENSIONS ON => Ignoring new incoming file {}",
                        util::forward(&util::absolute(&path))
                    );
                }
                continue;
            }
            let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
            if self.ready(&path, size) {
                self.seen.insert(path.clone());
                out.push(path);
            }
        }
        Ok(out)
    }
}

// ---- history --------------------------------------------------------------

pub struct HistoryRow<'a> {
    pub nzb_name: &'a str,
    pub size: u64,
    pub speed: &'a str,
    pub archive_name: &'a str,
    pub archive_pass: &'a str,
    pub groups: &'a [String],
    pub from: &'a str,
}

/// CSV line appended to POST_HISTORY, with the header written on first use.
pub fn append_history(path: &Path, sep: char, row: &HistoryRow<'_>) -> Result<(), String> {
    use std::io::Write;
    let new = !path.exists();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    if new {
        writeln!(
            f,
            "date{sep}nzb name{sep}size{sep}avg. speed{sep}archive name{sep}archive pass{sep}groups{sep}from"
        )
        .map_err(|e| e.to_string())?;
    }
    writeln!(
        f,
        "{}{sep}{}{sep}{}{sep}{}{sep}{}{sep}{}{sep}{}{sep}{}",
        util::now_csv(),
        row.nzb_name,
        util::human_size(row.size),
        row.speed,
        row.archive_name,
        row.archive_pass,
        row.groups.join(","),
        row.from
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

// ---- post hooks -----------------------------------------------------------

pub struct PostCmdContext<'a> {
    pub nzb_path: &'a str,
    pub groups: &'a [String],
    pub archive_name: &'a str,
    pub archive_pass: &'a str,
    pub size_bytes: u64,
    pub nb_files: usize,
    pub nb_articles: usize,
    pub nb_articles_failed: usize,
}

/// Replace the NZB_POST_CMD placeholders with the post's values.
pub fn substitute_post_cmd(cmd: &str, ctx: &PostCmdContext<'_>) -> String {
    let nzb_name = Path::new(ctx.nzb_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    cmd.replace("__nzbPath__", ctx.nzb_path)
        .replace("__nzbName__", &nzb_name)
        .replace("__groups__", &ctx.groups.join(","))
        .replace("__rarName__", ctx.archive_name)
        .replace("__rarPass__", ctx.archive_pass)
        .replace("__sizeInByte__", &ctx.size_bytes.to_string())
        .replace("__nbFiles__", &ctx.nb_files.to_string())
        .replace("__nbArticles__", &ctx.nb_articles.to_string())
        .replace("__nbArticlesFailed__", &ctx.nb_articles_failed.to_string())
}

// ---- processes ------------------------------------------------------------

/// Run a tool with its stdout swallowed: each chunk read prints one '*' like
/// the original's progress display, and stderr keeps flowing to our stderr.
/// In debug mode the tool's own stdout is echoed instead, like the original.
fn run_exe_capture(
    exe: &Path,
    args: &[String],
    stars_every: usize,
    debug: u8,
) -> Result<i32, String> {
    let mut child = Command::new(exe)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("Could not run {}: {e}", exe.display()))?;
    if let Some(mut piped) = child.stdout.take() {
        let mut chunk = [0u8; 4096];
        let mut seen = 0usize;
        loop {
            match piped.read(&mut chunk) {
                Ok(0) => break,
                Ok(n) => {
                    seen += 1;
                    if debug > 0 {
                        // The original writes the tool's text through Qt's console
                        // stream: bytes it cannot decode become '?' and each '\n'
                        // becomes "\r\n".
                        let text = String::from_utf8_lossy(&chunk[..n])
                            .replace('\u{FFFD}', "?")
                            .replace('\n', "\r\n");
                        out!("{text}");
                    } else if seen % stars_every == 0 {
                        // par2 runs are throttled to every 42nd chunk in the original.
                        out!("*");
                    }
                }
                Err(_) => break,
            }
        }
    }
    let status = child
        .wait()
        .map_err(|e| format!("Could not wait for {}: {e}", exe.display()))?;
    Ok(status.code().unwrap_or(-1))
}

/// Run a config command through the shell.
pub fn run_shell_code(cmd: &str) -> Result<i32, String> {
    #[cfg(windows)]
    let mut c = {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(cmd);
        c
    };
    #[cfg(not(windows))]
    let mut c = {
        let mut c = Command::new("sh");
        c.arg("-c").arg(cmd);
        c
    };
    let status = c
        .status()
        .map_err(|e| format!("Could not run '{cmd}': {e}"))?;
    Ok(status.code().unwrap_or(-1))
}

pub fn run_shell(cmd: &str) -> Result<(), String> {
    run_shell_code(cmd).map(|_| ()).map_err(|e| {
        errln!("{e}");
        e
    })
}

// ---- output formatting ----------------------------------------------------

/// Bytes/s with the binary unit, right-aligned like the posting summary.
pub fn human_speed(bps: f64) -> String {
    const U: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];
    let mut v = bps.max(0.0);
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    format!("{:>6.2} {:>2}/s", v, U[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_uses_the_summary_width() {
        assert_eq!(human_speed(400.0), "400.00  B/s");
        assert_eq!(human_speed(208_302.08), "203.42 kB/s");
        assert_eq!(human_speed(1_363_148.8), "  1.30 MB/s");
    }

    #[test]
    fn volumes_clamp_to_rar_max() {
        // Measured on the original with RAR_SIZE=1: 4MB/3 -> -v2m, 6MB/3 -> -v3m.
        assert_eq!(volume_size(4 * 1_048_576, 1, 3), (2, true));
        assert_eq!(volume_size(6 * 1_048_576, 1, 3), (3, true));
        assert_eq!(volume_size(9 * 1_048_576, 1, 3), (4, true));
        assert_eq!(volume_size(5 * 1_048_576, 1, 5), (1, false));
        assert_eq!(volume_size(5 * 1_048_576, 0, 99), (0, false));
    }

    #[test]
    fn post_cmd_placeholders() {
        let groups = vec!["alt.binaries.test".to_string()];
        let ctx = PostCmdContext {
            nzb_path: "C:/out/c3.nzb",
            groups: &groups,
            archive_name: "iAjZ",
            archive_pass: "AjS",
            size_bytes: 5502,
            nb_files: 1,
            nb_articles: 6,
            nb_articles_failed: 0,
        };
        assert_eq!(
            substitute_post_cmd("__nzbName__ __rarName__ __rarPass__ __sizeInByte__ __nbFiles__ __nbArticles__ __nbArticlesFailed__ __groups__", &ctx),
            "c3 iAjZ AjS 5502 1 6 0 alt.binaries.test"
        );
    }

    #[test]
    fn scan_auto_returns_one_name_sorted_list() {
        let dir = std::env::temp_dir().join(format!("ngpost-scan-{}", util::uuid4_hex()));
        std::fs::create_dir_all(dir.join("zzz")).unwrap();
        std::fs::write(dir.join("bbb.bin"), b"x").unwrap();
        std::fs::write(dir.join("aaa.bin"), b"x").unwrap();
        let names: Vec<String> = scan_auto(&dir)
            .unwrap()
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        assert_eq!(names, vec!["aaa.bin", "bbb.bin", "zzz"]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
