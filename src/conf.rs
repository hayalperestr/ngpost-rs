//! ngPost.conf parsing with the documented defaults.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GroupPolicy {
    #[default]
    All,
    EachPost,
    EachFile,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum DispProgress {
    #[default]
    None,
    Bar,
    Files,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PackFlag {
    Compress,
    GenName,
    GenPass,
    GenPar2,
}

impl PackFlag {
    /// Upper-case keyword, as `PACKing auto using:` lists it.
    pub fn code(self) -> &'static str {
        match self {
            PackFlag::Compress => "COMPRESS",
            PackFlag::GenName => "GEN_NAME",
            PackFlag::GenPass => "GEN_PASS",
            PackFlag::GenPar2 => "GEN_PAR2",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ServerConf {
    pub host: String,
    pub port: u16,
    pub ssl: bool,
    pub user: String,
    pub pass: String,
    pub connections: usize,
    pub enabled: bool,
    pub nzb_check: bool,
}

impl ServerConf {
    pub fn default_for(host: &str) -> Self {
        Self {
            host: host.to_string(),
            port: if host.is_empty() { 0 } else { 119 },
            ssl: false,
            user: String::new(),
            pass: String::new(),
            connections: 1,
            enabled: true,
            nzb_check: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub lang: String,
    pub meta: Vec<(String, String)>,
    pub nzb_path: PathBuf,
    pub groups: Vec<String>,
    pub group_policy: GroupPolicy,
    pub from: Option<String>,
    pub gen_from: bool,
    pub thread: usize,
    pub disp_progress: DispProgress,
    pub msg_id: String,
    pub article_size: u64,
    pub retry: usize,
    pub obfuscate: bool,
    pub nzb_rm_accents: bool,
    pub resume_wait: u64,
    pub no_resume_auto: bool,
    pub sock_timeout: u64,
    pub prepare_packing: bool,
    pub log_in_file: bool,
    pub pack: Vec<PackFlag>,
    pub tmp_dir: PathBuf,
    pub tmp_ram: Option<PathBuf>,
    /// None when the key is absent (the original only validates it when set).
    pub tmp_ram_ratio: Option<f64>,
    /// The key was present but not a number.
    pub tmp_ram_ratio_invalid: bool,
    pub rar_path: Option<PathBuf>,
    pub rar_extra: Vec<String>,
    pub rar_size: u64,
    pub rar_max: usize,
    pub rar_name: Option<String>,
    pub rar_pass: Option<String>,
    pub par2_pct: u64,
    pub par2_path: Option<PathBuf>,
    pub par2_args: String,
    pub length_name: usize,
    pub length_pass: usize,
    pub keep_rar: bool,
    pub rar_no_root_folder: bool,
    pub post_history: Option<PathBuf>,
    pub field_separator: char,
    pub nzb_upload_url: Option<String>,
    pub nzb_post_cmds: Vec<String>,
    pub shutdown_cmd: Option<String>,
    pub monitor_nzb_folders: bool,
    pub monitor_extensions: Vec<String>,
    pub monitor_ignore_dir: bool,
    pub monitor_sec_delay_scan: u64,
    pub proxy_socks5: Option<String>,
    pub servers: Vec<ServerConf>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: "EN".into(),
            meta: Vec::new(),
            // Empty means "the folder the command runs in": the original joins
            // nzbPath only when the key is present.
            nzb_path: PathBuf::new(),
            groups: vec!["alt.binaries.test".into(), "alt.binaries.misc".into()],
            group_policy: GroupPolicy::All,
            from: None,
            gen_from: false,
            thread: std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4),
            disp_progress: DispProgress::None,
            msg_id: "ngPost".into(),
            article_size: 716_800,
            retry: 5,
            obfuscate: false,
            nzb_rm_accents: false,
            resume_wait: 30,
            no_resume_auto: false,
            sock_timeout: 30,
            prepare_packing: false,
            log_in_file: false,
            pack: Vec::new(),
            tmp_dir: PathBuf::new(), // empty: no TMP_DIR configured
            tmp_ram: None,
            tmp_ram_ratio: None,
        tmp_ram_ratio_invalid: false,
            rar_path: None,
            rar_extra: Vec::new(),
            rar_size: 0,
            rar_max: 99,
            rar_name: None,
            rar_pass: None,
            par2_pct: 0,
            par2_path: None,
            par2_args: String::new(),
            length_name: 17,
            length_pass: 13,
            keep_rar: false,
            rar_no_root_folder: false,
            post_history: None,
            field_separator: ';',
            nzb_upload_url: None,
            nzb_post_cmds: Vec::new(),
            shutdown_cmd: None,
            monitor_nzb_folders: false,
            monitor_extensions: Vec::new(),
            monitor_ignore_dir: false,
            monitor_sec_delay_scan: 1,
            proxy_socks5: None,
            servers: Vec::new(),
        }
    }
}

fn parse_bool(v: &str) -> bool {
    let v = v.trim().to_ascii_lowercase();
    matches!(v.as_str(), "true" | "1" | "yes" | "on")
}

fn parse_pack(v: &str) -> Vec<PackFlag> {
    v.split(',')
        .filter_map(|t| match t.trim().to_ascii_uppercase().as_str() {
            "COMPRESS" => Some(PackFlag::Compress),
            "GEN_NAME" => Some(PackFlag::GenName),
            "GEN_PASS" => Some(PackFlag::GenPass),
            "GEN_PAR2" => Some(PackFlag::GenPar2),
            _ => None,
        })
        .collect()
}

impl Config {
    pub fn load(path: &Path) -> std::io::Result<(Self, Vec<String>)> {
        let text = std::fs::read_to_string(path)?;
        Ok((Self::parse(&text), Self::key_order(&text)))
    }

    fn key_order(text: &str) -> Vec<String> {
        // Only used for diagnostics: which keys were seen.
        text.lines()
            .filter_map(|l| {
                let l = l.trim();
                if l.is_empty() || l.starts_with('#') || l.starts_with('[') {
                    None
                } else {
                    l.split('=').next().map(|k| k.trim().to_uppercase())
                }
            })
            .collect()
    }

    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        let mut cur: Option<ServerConf> = None;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') {
                if let Some(s) = cur.take() {
                    cfg.servers.push(s);
                }
                if line.eq_ignore_ascii_case("[server]") {
                    cur = Some(ServerConf::default_for(""));
                }
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let key = k.trim().to_ascii_uppercase();
            let val = v.trim();
            if let Some(s) = cur.as_mut() {
                match key.as_str() {
                    "HOST" => s.host = val.to_string(),
                    "PORT" => s.port = val.parse().unwrap_or(s.port),
                    "SSL" => s.ssl = parse_bool(val),
                    "USER" => s.user = val.to_string(),
                    "PASS" => s.pass = val.to_string(),
                    "CONNECTION" => s.connections = val.parse().unwrap_or(1).max(1),
                    "ENABLED" => s.enabled = parse_bool(val),
                    "NZBCHECK" => s.nzb_check = parse_bool(val),
                    _ => {}
                }
                continue;
            }
            match key.as_str() {
                "LANG" => cfg.lang = val.to_string(),
                "NZBPATH" => cfg.nzb_path = PathBuf::from(val),
                "GROUPS" => {
                    cfg.groups = val.split(',').map(|g| g.trim().to_string()).filter(|g| !g.is_empty()).collect()
                }
                "GROUP_POLICY" => {
                    cfg.group_policy = match val.replace(' ', "_").to_ascii_uppercase().as_str() {
                        "EACH_POST" => GroupPolicy::EachPost,
                        "EACH_FILE" => GroupPolicy::EachFile,
                        _ => GroupPolicy::All,
                    }
                }
                "FROM" => cfg.from = Some(val.to_string()),
                "GEN_FROM" => cfg.gen_from = parse_bool(val),
                "THREAD" => cfg.thread = val.parse().unwrap_or(cfg.thread).max(1),
                "DISP_PROGRESS" => {
                    cfg.disp_progress = match val.to_ascii_lowercase().as_str() {
                        "bar" => DispProgress::Bar,
                        "files" => DispProgress::Files,
                        _ => DispProgress::None,
                    }
                }
                "MSG_ID" => cfg.msg_id = val.to_string(),
                "ARTICLE_SIZE" => cfg.article_size = val.parse().unwrap_or(cfg.article_size).max(1),
                "RETRY" => cfg.retry = val.parse().unwrap_or(cfg.retry),
                "OBFUSCATE" => cfg.obfuscate = val.eq_ignore_ascii_case("article") || parse_bool(val),
                "NZB_RM_ACCENTS" => cfg.nzb_rm_accents = parse_bool(val),
                "RESUME_WAIT" => cfg.resume_wait = val.parse().unwrap_or(cfg.resume_wait),
                "NO_RESUME_AUTO" => cfg.no_resume_auto = parse_bool(val),
                "SOCK_TIMEOUT" => cfg.sock_timeout = val.parse().unwrap_or(cfg.sock_timeout),
                "PREPARE_PACKING" => cfg.prepare_packing = parse_bool(val),
                "LOG_IN_FILE" => cfg.log_in_file = parse_bool(val),
                "PACK" => cfg.pack = parse_pack(val),
                "TMP_DIR" => cfg.tmp_dir = PathBuf::from(val),
                "TMP_RAM" => cfg.tmp_ram = Some(PathBuf::from(val)),
                // Kept as-is: a bad or out-of-range value is rejected after the config line.
            "TMP_RAM_RATIO" => match val.parse::<f64>() {
                Ok(r) => cfg.tmp_ram_ratio = Some(r),
                Err(_) => cfg.tmp_ram_ratio_invalid = true,
            },
                "RAR_PATH" => cfg.rar_path = Some(PathBuf::from(val)),
                "RAR_EXTRA" => cfg.rar_extra = val.split_whitespace().map(str::to_string).collect(),
                "RAR_SIZE" => cfg.rar_size = val.parse().unwrap_or(0),
                "RAR_MAX" => cfg.rar_max = val.parse().unwrap_or(99),
                "RAR_NAME" => cfg.rar_name = Some(val.to_string()),
                "RAR_PASS" => cfg.rar_pass = Some(val.to_string()),
                "PAR2_PCT" => cfg.par2_pct = val.parse().unwrap_or(0),
                "PAR2_PATH" => cfg.par2_path = Some(PathBuf::from(val)),
                "PAR2_ARGS" => cfg.par2_args = val.to_string(),
                "LENGTH_NAME" => cfg.length_name = val.parse().unwrap_or(cfg.length_name),
                "LENGTH_PASS" => cfg.length_pass = val.parse().unwrap_or(cfg.length_pass),
                "KEEP_RAR" => cfg.keep_rar = parse_bool(val),
                "RAR_NO_ROOT_FOLDER" => cfg.rar_no_root_folder = parse_bool(val),
                "POST_HISTORY" => cfg.post_history = Some(PathBuf::from(val)),
                "FIELD_SEPARATOR" => cfg.field_separator = val.chars().next().unwrap_or(';'),
                "NZB_UPLOAD_URL" => cfg.nzb_upload_url = Some(val.to_string()),
                "NZB_POST_CMD" => cfg.nzb_post_cmds.push(val.to_string()),
                "SHUTDOWN_CMD" => cfg.shutdown_cmd = Some(val.to_string()),
                "MONITOR_NZB_FOLDERS" => cfg.monitor_nzb_folders = parse_bool(val),
                "MONITOR_EXTENSIONS" => {
                    cfg.monitor_extensions = val.split(',').map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect()
                }
                "MONITOR_IGNORE_DIR" => cfg.monitor_ignore_dir = parse_bool(val),
                "PROXY_SOCKS5" => {
                    cfg.proxy_socks5 = if val.trim().is_empty() {
                        None
                    } else {
                        Some(val.trim().to_string())
                    }
                }
                "MONITOR_SEC_DELAY_SCAN" => cfg.monitor_sec_delay_scan = val.parse().unwrap_or(1).clamp(1, 120),
                _ => {}
            }
        }
        if let Some(s) = cur.take() {
            cfg.servers.push(s);
        }
        cfg.servers.retain(|s| !s.host.is_empty());
        cfg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_documented_defaults() {
        let c = Config::parse(
            "article_size = 4096\ngroups = alt.a, alt.b\n[server]\nhost = h\nport = 563\nssl = true\nconnection = 4\n",
        );
        assert_eq!(c.article_size, 4096);
        assert_eq!(c.groups, vec!["alt.a", "alt.b"]);
        assert_eq!(c.servers.len(), 1);
        assert_eq!(c.servers[0].port, 563);
        assert!(c.servers[0].ssl);
        assert_eq!(c.servers[0].connections, 4);
    }

    #[test]
    fn nzb_path_key_is_case_insensitive_but_the_underscore_matters() {
        // The original's key is "nzbPath": any casing works, "NZB_PATH" does not.
        assert_eq!(Config::parse("nzbPath = C:/out\n").nzb_path, PathBuf::from("C:/out"));
        assert_eq!(Config::parse("NZBPATH = C:/out\n").nzb_path, PathBuf::from("C:/out"));
        assert!(Config::parse("NZB_PATH = C:/out\n").nzb_path.as_os_str().is_empty());
    }

    #[test]
    fn unknown_keys_do_not_reset_defaults() {
        let c = Config::parse("what = ever\n");
        assert_eq!(c.article_size, 716_800);
        assert_eq!(c.msg_id, "ngPost");
    }
}