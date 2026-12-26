//! NZB upload to `NZB_UPLOAD_URL` (ftp, http or https).
//!
//! Captured from ngPost v4.16 (see tests/captures.md §7): the HTTP request is a
//! `multipart/form-data` POST with `User-Agent: ngPost C++ app`, a `boundary_.oOo._`
//! prefixed boundary and one part named `file` holding the NZB bytes.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

/// Split `scheme://rest` into a lowercase scheme and the rest.
fn split_scheme(url: &str) -> (&str, &str) {
    match url.split_once("://") {
        Some((s, rest)) => (s, rest),
        None => (url, ""),
    }
}

/// Message printed (on stderr) before posting when the URL scheme is not supported.
pub fn unsupported_message(url: &str) -> String {
    // The original echoes the whole configured URL, not just its scheme.
    format!("Unsupported protocol for NZB_UPLOAD_URL ({url}). You can only use: ftp, http, https")
}

/// `true` when `NZB_UPLOAD_URL` names a protocol this port can upload with.
pub fn is_supported(url: &str) -> bool {
    matches!(
        split_scheme(url).0.to_ascii_lowercase().as_str(),
        "ftp" | "http" | "https"
    )
}

struct Target {
    host: String,
    port: u16,
    path: String,
    user: String,
    pass: String,
}

fn parse_target(url: &str, default_port: u16, default_path: &str) -> Result<Target, String> {
    let (_, rest) = split_scheme(url);
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, default_path),
    };
    let (auth, hostport) = match authority.rsplit_once('@') {
        Some((a, hp)) => (a, hp),
        None => ("", authority),
    };
    let (user, pass) = match auth.split_once(':') {
        Some((u, p)) => (u.to_string(), p.to_string()),
        None => (auth.to_string(), String::new()),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (
            h.to_string(),
            p.parse::<u16>()
                .map_err(|_| format!("Invalid port in NZB_UPLOAD_URL: {p}"))?,
        ),
        None => (hostport.to_string(), default_port),
    };
    if host.is_empty() {
        return Err(format!("Invalid NZB_UPLOAD_URL: {url}"));
    }
    Ok(Target {
        host,
        port,
        path: path.to_string(),
        user,
        pass,
    })
}

fn connect(host: &str, port: u16, tls: bool) -> Result<Box<dyn ReadWrite>, String> {
    let addr = format!("{host}:{port}");
    let tcp = TcpStream::connect(&addr).map_err(|e| format!("Could not connect to {addr}: {e}"))?;
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(30)));
    let _ = tcp.set_write_timeout(Some(Duration::from_secs(30)));
    if tls {
        let ctx = native_tls::TlsConnector::new().map_err(|e| format!("TLS error: {e}"))?;
        let s = ctx
            .connect(host, tcp)
            .map_err(|e| format!("TLS error on {addr}: {e}"))?;
        Ok(Box::new(s))
    } else {
        Ok(Box::new(tcp))
    }
}

trait ReadWrite: Read + Write {}
impl<T: Read + Write> ReadWrite for T {}

/// Upload one NZB. Any transport failure is returned as text; the caller decides
/// whether to report it (ngPost prints nothing about the upload itself).
pub fn upload_nzb(url: &str, path: &Path) -> Result<(), String> {
    let (scheme, _) = split_scheme(url);
    let body = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "post.nzb".to_string());
    match scheme.to_ascii_lowercase().as_str() {
        "http" => http_post(url, &name, &body, false),
        "https" => http_post(url, &name, &body, true),
        "ftp" => ftp_upload(url, &name, &body),
        _ => Err(unsupported_message(url)),
    }
}

/// Boundary alphabet observed in the captures: alphanumerics and `+`.
fn random_boundary_tail() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+";
    let mut rng = rand::thread_rng();
    (0..32)
        .map(|_| {
            use rand::Rng;
            ALPHABET[rng.gen_range(0..ALPHABET.len())] as char
        })
        .collect()
}

/// `multipart/form-data` body: one part named `file`, no per-part Content-Type.
pub fn multipart_body(boundary: &str, filename: &str, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 256);
    out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    out.extend_from_slice(
        format!("Content-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\n")
            .as_bytes(),
    );
    out.extend_from_slice(b"\r\n");
    out.extend_from_slice(data);
    out.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    out
}

fn http_post(url: &str, name: &str, data: &[u8], tls: bool) -> Result<(), String> {
    let t = parse_target(url, if tls { 443 } else { 80 }, "/")?;
    let boundary = format!("boundary_.oOo._{}", random_boundary_tail());
    let body = multipart_body(&boundary, name, data);
    let mut head = String::new();
    head.push_str(&format!("POST {} HTTP/1.1\r\n", t.path));
    head.push_str(&format!("Host: {}:{}\r\n", t.host, t.port));
    head.push_str("User-Agent: ngPost C++ app\r\n");
    head.push_str(&format!(
        "Content-Type: multipart/form-data; boundary=\"{boundary}\"\r\n"
    ));
    head.push_str("MIME-Version: 1.0\r\n");
    head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    // ponytail: Accept-Language is locale specific in the original; omitted rather than faked.
    head.push_str("Connection: Keep-Alive\r\n");
    head.push_str("Accept-Encoding: gzip, deflate\r\n");
    head.push_str("\r\n");

    let mut io = connect(&t.host, t.port, tls)?;
    io.write_all(head.as_bytes())
        .and_then(|_| io.write_all(&body))
        .and_then(|_| io.flush())
        .map_err(|e| format!("Could not upload the nzb: {e}"))?;
    let mut sink = [0u8; 512];
    let _ = io.read(&mut sink); // best effort: the reply is never printed
    Ok(())
}

fn read_reply(io: &mut dyn ReadWrite, buf: &mut Vec<u8>) -> Result<String, String> {
    let mut chunk = [0u8; 512];
    loop {
        let n = io
            .read(&mut chunk)
            .map_err(|e| format!("FTP read error: {e}"))?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() >= 4 && buf[buf.len() - 2..] == *b"\r\n" {
            let line = String::from_utf8_lossy(&buf[buf.len() - 4..]).to_string();
            if line.len() >= 4 && line.as_bytes()[3] == b' ' {
                break;
            }
        }
    }
    Ok(String::from_utf8_lossy(buf).trim_end().to_string())
}

fn ftp_cmd(io: &mut dyn ReadWrite, cmd: &str) -> Result<String, String> {
    io.write_all(format!("{cmd}\r\n").as_bytes())
        .map_err(|e| format!("FTP write error: {e}"))?;
    let mut buf = Vec::new();
    read_reply(io, &mut buf)
}

/// Minimal passive-mode FTP upload (`ftp://user:pass@host:port/dir`).
fn ftp_upload(url: &str, name: &str, data: &[u8]) -> Result<(), String> {
    let t = parse_target(url, 21, "/")?;
    let mut io = connect(&t.host, t.port, false)?;
    let mut buf = Vec::new();
    let greeting = read_reply(&mut *io, &mut buf)?;
    if !greeting.starts_with("220") {
        return Err(format!("FTP server refused the connection: {greeting}"));
    }
    if !t.user.is_empty() {
        let r = ftp_cmd(&mut *io, &format!("USER {}", t.user))?;
        if r.starts_with("331") {
            ftp_cmd(&mut *io, &format!("PASS {}", t.pass))?;
        }
    }
    ftp_cmd(&mut *io, "TYPE I")?;
    let pasv = ftp_cmd(&mut *io, "PASV")?;
    let (host, port) = parse_pasv(&pasv).ok_or_else(|| format!("Unexpected PASV reply: {pasv}"))?;
    let mut data_conn = TcpStream::connect(format!("{host}:{port}"))
        .map_err(|e| format!("Could not open the FTP data connection: {e}"))?;
    let remote = format!("{}/{}", t.path.trim_end_matches('/'), name);
    ftp_cmd(&mut *io, &format!("STOR {}", remote.trim_start_matches('/')))?;
    data_conn
        .write_all(data)
        .map_err(|e| format!("FTP data error: {e}"))?;
    drop(data_conn);
    let mut done = Vec::new();
    let _ = read_reply(&mut *io, &mut done);
    let _ = ftp_cmd(&mut *io, "QUIT");
    Ok(())
}

/// `227 Entering Passive Mode (h1,h2,h3,h4,p1,p2)` -> (`h1.h2.h3.h4`, port).
fn parse_pasv(reply: &str) -> Option<(String, u16)> {
    let open = reply.find('(')?;
    let close = reply[open..].find(')')? + open;
    let nums: Vec<u16> = reply[open + 1..close]
        .split(',')
        .filter_map(|n| n.trim().parse().ok())
        .collect();
    if nums.len() != 6 {
        return None;
    }
    Some((
        format!("{}.{}.{}.{}", nums[0], nums[1], nums[2], nums[3]),
        nums[4] * 256 + nums[5],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheme_validation_matches_the_original_message() {
        assert!(is_supported("ftp://u:p@h:21"));
        assert!(is_supported("HTTPS://h/up"));
        assert!(!is_supported(""));
        assert_eq!(
            unsupported_message(""),
            "Unsupported protocol for NZB_UPLOAD_URL (). You can only use: ftp, http, https"
        );
        assert_eq!(
            unsupported_message("sftp://h"),
            "Unsupported protocol for NZB_UPLOAD_URL (sftp://h). You can only use: ftp, http, https"
        );
    }

    #[test]
    fn multipart_body_has_the_captured_length() {
        // 855 byte NZB + 47 char boundary = Content-Length 1027 in the capture.
        let boundary = "boundary_.oOo._4RFz+jKYBnlsV+FTEDGHDJfDYNkqjfwy";
        assert_eq!(boundary.len(), 47);
        let body = multipart_body(boundary, "s1.nzb", &vec![b'x'; 855]);
        assert_eq!(body.len(), 1027);
        let text = String::from_utf8_lossy(&body[..160]).to_string();
        assert!(text.starts_with("--boundary_.oOo._4RFz+jKYBnlsV+FTEDGHDJfDYNkqjfwy\r\n"));
        assert!(text.contains(
            "Content-Disposition: form-data; name=\"file\"; filename=\"s1.nzb\"\r\n\r\n"
        ));
        assert!(body.ends_with(b"\r\n--boundary_.oOo._4RFz+jKYBnlsV+FTEDGHDJfDYNkqjfwy--\r\n"));
    }

    #[test]
    fn target_parsing_handles_auth_and_ports() {
        let t = parse_target("ftp://u:p@host:2121/dir", 21, "/").unwrap();
        assert_eq!((t.host.as_str(), t.port), ("host", 2121));
        assert_eq!((t.user.as_str(), t.pass.as_str()), ("u", "p"));
        assert_eq!(t.path, "/dir");
        let t2 = parse_target("http://127.0.0.1:8099/upload", 80, "/").unwrap();
        assert_eq!((t2.host.as_str(), t2.port), ("127.0.0.1", 8099));
        assert_eq!(t2.path, "/upload");
        assert!(t2.user.is_empty());
    }

    #[test]
    fn pasv_reply_is_decoded() {
        assert_eq!(
            parse_pasv("227 Entering Passive Mode (127,0,0,1,195,80)."),
            Some(("127.0.0.1".to_string(), 50000))
        );
        assert_eq!(parse_pasv("500 nope"), None);
    }
}