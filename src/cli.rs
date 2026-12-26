//! Command line parsing and help text, mirroring ngPost v4.16's CLI.

use crate::conf::{DispProgress, ServerConf};
use std::path::PathBuf;

pub const VERSION: &str = "4.16";

const ART: &str = r"                   __________               __
       ____    ____\______   \____  _______/  |_
      /    \  / ___\|     ___/  _ \/  ___/\   __\
     |   |  \/ /_/  >    |  (  <_> )___ \  |  |
     |___|  /\___  /|____|   \____/____  > |__|
          \//_____/                    \/
                          v4.16
";

pub fn banner() -> String {
    format!("{ART}\n")
}

pub fn help(exe: &str) -> String {
    format!(
        r#"ngPost is a CMD/GUI Usenet binary poster developped in C++11/Qt5:
It is designed to be as fast as possible and offer all the main features to post data easily and safely.

Here are the main features and advantages of ngPost:
    - compress (using your external rar binary) and generate the par2 before posting!
    - scan folder(s) and post each file/folder individually after having them compressed
    - monitor folder(s) to post each new file/folder individually after having them compressed
    - auto delete files/folders once posted (only in command line with --auto or --monitor)
    - generate the nzb
    - invisible mode: full article obfuscation, unique feature making all Articles completely unrecognizable without the nzb
    - ...
for more details, cf https://github.com/mbruel/ngPost

If you'd like to translate ngPost in your language, it's easy, please contact me at Matthieu.Bruel@gmail.com

Syntax: {exe} (options)* (-i <file or folder> | --auto <folder> | --monitor <folder>)+
	--help             : Help: display syntax
	-v or --version    : app version
	-c or --conf       : use configuration file (if not provided, we try to load $HOME/.ngPost)
	--disp_progress    : display cmd progressbar: NONE (default), BAR or FILES
	-d or --debug      : display extra information
	--fulldebug        : display full debug information
	-l or --lang       : application language
	--check            : check nzb file (if articles are available on Usenet) cf https://github.com/mbruel/nzbCheck
	-q or --quiet      : quiet mode (no output on stdout)

// automated posting (scanning and/or monitoring)
	--auto             : parse directory and post every file/folder separately. You must use --compress, should add --gen_par2, --gen_name and --gen_pass
	--monitor          : monitor directory and post every new file/folder. You must use --compress, should add --gen_par2, --gen_name and --gen_pass
	--rm_posted        : delete file/folder once posted. You must use --auto or --monitor with this option.

// quick posting (several files/folders)
	-i or --input      : input file to upload (single file or directory), you can use it multiple times
	-o or --output     : output file path (nzb)
	-x or --obfuscate  : obfuscate the subjects of the articles (CAREFUL you won't find your post if you lose the nzb file)
	-g or --groups     : newsgroups where to post the files (coma separated without space)
	-m or --meta       : extra meta data in header (typically "password=qwerty42")
	-f or --from       : poster email (random one if not provided)
	-a or --article_size: article size (default one: 716800)
	-z or --msg_id     : msg id signature, after the @ (default one: ngPost)
	-r or --retry      : number of time we retry to an Article that failed (default: 5)
	-t or --thread     : number of Threads (the connections will be distributed amongs them)
	--gen_from         : generate a new random email for each Post (--auto or --monitor)

// for compression and par2 support
	--tmp_dir          : temporary folder where the compressed files and par2 will be stored
	--rar_path         : RAR absolute file path (external application)
	--rar_size         : size in MB of the RAR volumes (0 by default meaning NO split)
	--rar_max          : maximum number of archive volumes
	--par2_pct         : par2 redundancy percentage (0 by default meaning NO par2 generation)
	--par2_path        : par2 absolute file path (in case of self compilation of ngPost)
	--pack             : Pack posts using config PACK definition with a subset of (COMPRESS, GEN_NAME, GEN_PASS, GEN_PAR2)
	--compress         : compress inputs using RAR or 7z
	--gen_par2         : generate par2 (to be used with --compress)
	--rar_name         : provide the RAR file name (to be used with --compress)
	--rar_pass         : provide the RAR password (to be used with --compress)
	--gen_name         : generate random RAR name (to be used with --compress)
	--gen_pass         : generate random RAR password (to be used with --compress)
	--length_name      : length of the random RAR name (to be used with --gen_name), default: 17
	--length_pass      : length of the random RAR password (to be used with --gen_pass), default: 13
	--rar_no_root_folder: Remove root (parent) folder when compressing Folders using RAR

// you can provide servers in one string using -S and/or split the parameters for ONE SINGLE server (this will overwrite the configuration file)
	-S or --server     : NNTP server following the format (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl
	-h or --host       : NNTP server hostname (or IP)
	-P or --port       : NNTP server port
	-s or --ssl        : use SSL
	-u or --user       : NNTP server username
	-p or --pass       : NNTP server password
	-n or --connection : number of NNTP connections

Examples:
  - with monitoring: {exe} --monitor /data/folder1 --monitor /data/folder2 --auto_compress --rm_posted --disp_progress files
  - with auto post: {exe} --auto /data/folder1 --auto /data/folder2 --compress --gen_par2 --gen_name --gen_pass --rar_size 42 --disp_progress files
  - with compression, filename obfuscation, random password and par2: {exe} -i /tmp/file1 -i /tmp/folder1 -o /nzb/myPost.nzb --compress --gen_name --gen_pass --gen_par2
  - with config file: {exe} -c ~/.ngPost -m "password=qwerty42" -f ngPost@nowhere.com -i /tmp/file1 -i /tmp/file2 -i /tmp/folderToPost1 -i /tmp/folderToPost2
  - with all params:  {exe} -t 1 -m "password=qwerty42" -m "metaKey=someValue" -h news.newshosting.com -P 443 -s -u user -p pass -n 30 -f ngPost@nowhere.com  -g "alt.binaries.test,alt.binaries.test2" -a 64000 -i /tmp/folderToPost -o /tmp/folderToPost.nzb

If you don't provide the output file (nzb file), we will create it in the nzbPath with the name of the first file or folder given in the command line.
so in the second example above, the nzb would be: /tmp/file1.nzb

"#
    )
}

#[derive(Default, Clone, Debug)]
pub struct Args {
    pub conf_path: Option<PathBuf>,
    pub inputs: Vec<PathBuf>,
    pub output: Option<PathBuf>,
    pub obfuscate: bool,
    pub groups: Option<Vec<String>>,
    pub meta: Vec<(String, String)>,
    pub from: Option<String>,
    pub article_size: Option<u64>,
    pub msg_id: Option<String>,
    pub retry: Option<usize>,
    pub thread: Option<usize>,
    /// Values of the options the original validates after loading the config,
    /// each with its own error code; kept raw until then.
    pub article_size_raw: Option<String>,
    pub retry_raw: Option<String>,
    pub thread_raw: Option<String>,
    pub servers_raw: Vec<String>,
    pub host_raw: Option<String>,
    pub port_raw: Option<String>,
    pub ssl_raw: bool,
    pub user_raw: Option<String>,
    pub pass_raw: Option<String>,
    pub conn_raw: Option<String>,
    pub gen_from: bool,
    pub disp_progress: Option<DispProgress>,
    pub lang: Option<String>,
    pub debug: u8,
    pub quiet: bool,
    pub check: Option<PathBuf>,
    pub auto: Vec<PathBuf>,
    pub monitor: Vec<PathBuf>,
    pub rm_posted: bool,
    pub tmp_dir: Option<PathBuf>,
    pub rar_path: Option<PathBuf>,
    pub rar_size: Option<u64>,
    pub rar_max: Option<usize>,
    pub par2_pct: Option<u64>,
    pub par2_path: Option<PathBuf>,
    pub pack_given: bool,
    pub compress: bool,
    pub gen_par2: bool,
    pub rar_name: Option<String>,
    pub rar_pass: Option<String>,
    pub gen_name: bool,
    pub gen_pass: bool,
    pub length_name: Option<usize>,
    pub length_pass: Option<usize>,
    pub rar_no_root_folder: bool,
    pub servers: Vec<ServerConf>,
    pub single_server: Option<ServerConf>,
    pub show_help: bool,
    pub show_version: bool,
}

pub enum ParseOutcome {
    Args(Box<Args>),
    /// `(message, print the "To list the available options" hint)`; both exit 3.
    Error {
        message: String,
        hint: bool,
    },
}

/// `<user>:<pass>@@@`?`<host>:<port>:<nbCons>:(no)?ssl`
pub fn parse_server(spec: &str) -> Result<ServerConf, String> {
    let err = || {
        format!(
            "Syntax error on server details for {spec}, the format should be: (<user>:<pass>@@@)?<host>:<port>:<nbCons>:(no)?ssl"
        )
    };
    let (auth, rest) = match spec.split_once("@@@") {
        Some((a, r)) => (Some(a), r),
        None => (None, spec),
    };
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() != 4 {
        return Err(err());
    }
    let port: u16 = parts[1].parse().map_err(|_| err())?;
    let cons: usize = parts[2].parse().map_err(|_| err())?;
    // An absent mode means SSL; anything starting with 'n' ("no ssl") disables it.
    let ssl = !parts[3].trim().to_ascii_lowercase().starts_with('n');
    let (user, pass) = match auth {
        Some(a) => match a.split_once(':') {
            Some((u, p)) => (u.to_string(), p.to_string()),
            None => return Err(err()),
        },
        None => (String::new(), String::new()),
    };
    Ok(ServerConf {
        host: parts[0].to_string(),
        port,
        ssl,
        user,
        pass,
        connections: cons.max(1),
        enabled: true,
        nzb_check: false,
    })
}

pub fn parse<I: IntoIterator<Item = String>>(args: I) -> ParseOutcome {
    let mut a = Args::default();
    let mut it = args.into_iter();

    while let Some(arg) = it.next() {
        // support "--opt=value"
        let (name, inline) = match arg.split_once('=') {
            Some((n, v)) if n.starts_with('-') => (n.to_string(), Some(v.to_string())),
            _ => (arg.clone(), None),
        };
        // QCommandLineParser accepts bare positional arguments and never reports
        // them, so a stray word (e.g. "-d 1") is silently ignored.
        if !name.starts_with('-') {
            continue;
        }
        let typed = name.clone();
        let mut val = |_opt: &str| -> Result<String, String> {
            match inline.clone() {
                Some(v) => Ok(v),
                None => it
                    .next()
                    .ok_or_else(|| format!("Error syntax: Missing value after '{typed}'.")),
            }
        };
        let r: Result<(), String> = (|| {
            match name.as_str() {
                "--help" => a.show_help = true,
                "-v" | "--version" => a.show_version = true,
                "-c" | "--conf" => a.conf_path = Some(PathBuf::from(val("--conf")?)),
                "-d" | "--debug" => a.debug = 1,
                "--fulldebug" => a.debug = 2,
                "-q" | "--quiet" => a.quiet = true,
                "--check" => a.check = Some(PathBuf::from(val("--check")?)),
                "--disp_progress" => {
                    a.disp_progress = Some(match val("--disp_progress")?.to_ascii_lowercase().as_str() {
                        "bar" => DispProgress::Bar,
                        "files" => DispProgress::Files,
                        _ => DispProgress::None,
                    })
                }
                "-l" | "--lang" => a.lang = Some(val("--lang")?),
                "--auto" => a.auto.push(PathBuf::from(val("--auto")?)),
                "--monitor" => a.monitor.push(PathBuf::from(val("--monitor")?)),
                "--rm_posted" => a.rm_posted = true,
                "-i" | "--input" => a.inputs.push(PathBuf::from(val("--input")?)),
                "-o" | "--output" => a.output = Some(PathBuf::from(val("--output")?)),
                "-x" | "--obfuscate" => a.obfuscate = true,
                "-g" | "--groups" => {
                    a.groups = Some(
                        val("--groups")?
                            .split(',')
                            .map(|g| g.trim().to_string())
                            .filter(|g| !g.is_empty())
                            .collect(),
                    )
                }
                "-m" | "--meta" => {
                    let v = val("--meta")?;
                    match v.split_once('=') {
                        Some((k, v)) => a.meta.push((k.to_string(), v.to_string())),
                        None => return Err(format!("Syntax error on meta data {v}, should be <key>=<value>")),
                    }
                }
                "-f" | "--from" => a.from = Some(val("--from")?),
                "-a" | "--article_size" => a.article_size_raw = Some(val("--article_size")?),
                "-z" | "--msg_id" => a.msg_id = Some(val("--msg_id")?),
                "-r" | "--retry" => a.retry_raw = Some(val("--retry")?),
                "-t" | "--thread" => a.thread_raw = Some(val("--thread")?),
                "--gen_from" => a.gen_from = true,
                "--tmp_dir" => a.tmp_dir = Some(PathBuf::from(val("--tmp_dir")?)),
                "--rar_path" => a.rar_path = Some(PathBuf::from(val("--rar_path")?)),
                "--rar_size" => a.rar_size = parse_u64(&val("--rar_size")?[..]).ok(),
                "--rar_max" => a.rar_max = parse_u64(&val("--rar_max")?[..]).ok().map(|v| v as usize),
                "--par2_pct" => a.par2_pct = parse_u64(&val("--par2_pct")?[..]).ok(),
                "--par2_path" => a.par2_path = Some(PathBuf::from(val("--par2_path")?)),
                // Bare switch: the keywords always come from the config's PACK.
                "--pack" => a.pack_given = true,
                "--compress" | "--auto_compress" => a.compress = true,
                "--gen_par2" => a.gen_par2 = true,
                "--rar_name" => a.rar_name = Some(val("--rar_name")?),
                "--rar_pass" => a.rar_pass = Some(val("--rar_pass")?),
                "--gen_name" => a.gen_name = true,
                "--gen_pass" => a.gen_pass = true,
                "--length_name" => a.length_name = parse_u64(&val("--length_name")?[..]).ok().map(|v| v as usize),
                "--length_pass" => a.length_pass = parse_u64(&val("--length_pass")?[..]).ok().map(|v| v as usize),
                "--rar_no_root_folder" => a.rar_no_root_folder = true,
                "-S" | "--server" => a.servers_raw.push(val("--server")?),
                "-h" | "--host" => a.host_raw = Some(val("--host")?),
                "-P" | "--port" => a.port_raw = Some(val("--port")?),
                "-s" | "--ssl" => a.ssl_raw = true,
                "-u" | "--user" => a.user_raw = Some(val("--user")?),
                "-p" | "--pass" => a.pass_raw = Some(val("--pass")?),
                "-n" | "--connection" => a.conn_raw = Some(val("--connection")?),
                other => {
                    return Err(format!(
                        "Error syntax: Unknown option '{}'.",
                        other.trim_start_matches('-')
                    ))
                }
            }
            Ok(())
        })();
        if let Err(message) = r {
            let hint = message.starts_with("Error syntax: Missing value")
                || message.starts_with("Error syntax: Unknown option");
            return ParseOutcome::Error { message, hint };
        }
    }

    ParseOutcome::Args(Box::new(a))
}

fn parse_u64(v: &str) -> Result<u64, String> {
    v.trim().parse().map_err(|_| format!("Invalid number: {v}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ok(argv: &[&str]) -> Args {
        match parse(argv.iter().map(|s| s.to_string())) {
            ParseOutcome::Args(a) => *a,
            ParseOutcome::Error { message, .. } => panic!("{message}"),
        }
    }

    fn parse_err(argv: &[&str]) -> (String, bool) {
        match parse(argv.iter().map(|s| s.to_string())) {
            ParseOutcome::Args(_) => panic!("expected a parse error"),
            ParseOutcome::Error { message, hint } => (message, hint),
        }
    }

    #[test]
    fn parses_short_and_long_flags() {
        let a = parse_ok(&["-i", "a.bin", "--input", "dir", "-o", "x.nzb", "-a", "64000", "-x", "--gen_from"]);
        assert_eq!(a.inputs.len(), 2);
        assert_eq!(a.article_size_raw.as_deref(), Some("64000"));
        assert!(a.obfuscate);
        assert!(a.gen_from);
    }

    #[test]
    fn parses_server_spec() {
        let s = parse_server("u:p@@@news.example.com:563:8:ssl").unwrap();
        assert_eq!(s.host, "news.example.com");
        assert_eq!(s.port, 563);
        assert_eq!(s.connections, 8);
        assert!(s.ssl);
        assert_eq!(s.user, "u");
        let s2 = parse_server("h:119:2:no ssl").unwrap();
        assert!(!s2.ssl);
        assert_eq!(s2.connections, 2);
        assert!(parse_server("h:119").is_err());
    }

    #[test]
    fn split_server_flags_stay_raw_for_later_validation() {
        let a = parse_ok(&["-h", "h", "-P", "443", "-s", "-u", "u", "-p", "p", "-n", "30"]);
        assert_eq!(a.host_raw.as_deref(), Some("h"));
        assert_eq!(a.port_raw.as_deref(), Some("443"));
        assert!(a.ssl_raw);
        assert_eq!(a.conn_raw.as_deref(), Some("30"));
        assert!(a.single_server.is_none());
    }

    #[test]
    fn meta_needs_equals() {
        let (msg, hint) = parse_err(&["-m", "nope"]);
        assert_eq!(msg, "Syntax error on meta data nope, should be <key>=<value>");
        assert!(!hint);
    }

    #[test]
    fn check_takes_a_value() {
        let a = parse_ok(&["--check", "x.nzb"]);
        assert_eq!(a.check.as_deref(), Some(std::path::Path::new("x.nzb")));
    }

    #[test]
    fn syntax_errors_match_the_original_text() {
        let (msg, hint) = parse_err(&["--check"]);
        assert_eq!(msg, "Error syntax: Missing value after '--check'.");
        assert!(hint);
        // the message quotes the flag as typed, not its canonical long name
        let (msg, _) = parse_err(&["-z"]);
        assert_eq!(msg, "Error syntax: Missing value after '-z'.");
        let (msg, hint) = parse_err(&["--bogus"]);
        assert_eq!(msg, "Error syntax: Unknown option 'bogus'.");
        assert!(hint);
    }
}