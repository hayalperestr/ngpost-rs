//! Minimal NNTP client: connect, AUTHINFO, POST.

use crate::conf::ServerConf;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

pub trait Rw: Read + Write + Send {}
impl<T: Read + Write + Send> Rw for T {}

pub struct Connection {
    io: BufReader<Box<dyn Rw>>,
    pub host: String,
}

/// Parsed PROXY_SOCKS5 value (user:pass@host:port, credentials optional).
#[derive(Clone, Debug)]
pub struct Socks5 {
    pub user: Option<String>,
    pub pass: Option<String>,
    pub host: String,
    pub port: u16,
}

/// The syntax message the original prints when PROXY_SOCKS5 is malformed.
pub const SOCKS5_SYNTAX: &str = "Error parsing Proxy Socks5 parameters. The syntax should be: ^(([^:]+):([^@]+)@)?([\\w\\.\\-_]+):(\\d+)$";

pub fn parse_socks5(value: &str) -> Result<Socks5, String> {
    let (creds, hostport) = match value.split_once('@') {
        Some((c, h)) => (Some(c), h),
        None => (None, value),
    };
    let (user, pass) = match creds {
        Some(c) => {
            let (u, p) = c.split_once(':').ok_or(SOCKS5_SYNTAX)?;
            if u.is_empty() || p.is_empty() || u.contains(':') {
                return Err(SOCKS5_SYNTAX.into());
            }
            (Some(u.to_string()), Some(p.to_string()))
        }
        None => (None, None),
    };
    let (host, port) = hostport.rsplit_once(':').ok_or(SOCKS5_SYNTAX)?;
    let host_ok = !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !host_ok || port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
        return Err(SOCKS5_SYNTAX.into());
    }
    let port: u16 = port.parse().map_err(|_| SOCKS5_SYNTAX.to_string())?;
    Ok(Socks5 {
        user,
        pass,
        host: host.to_string(),
        port,
    })
}

fn socks_connect(
    proxy: &Socks5,
    host: &str,
    port: u16,
    timeout: Duration,
) -> Result<TcpStream, String> {
    const REFUSED: &str = "Connection refused";
    let sock = (proxy.host.as_str(), proxy.port)
        .to_socket_addrs()
        .map_err(|_| "Connection to proxy refused".to_string())?
        .next()
        .ok_or_else(|| "Connection to proxy refused".to_string())?;
    let mut tcp = TcpStream::connect_timeout(&sock, timeout)
        .map_err(|_| "Connection to proxy refused".to_string())?;
    tcp.set_read_timeout(Some(timeout)).ok();
    tcp.set_write_timeout(Some(timeout)).ok();
    let method = if proxy.user.is_some() { 0x02u8 } else { 0x00 };
    tcp.write_all(&[0x05, 0x01, method])
        .map_err(|_| REFUSED.to_string())?;
    let mut reply = [0u8; 2];
    tcp.read_exact(&mut reply)
        .map_err(|_| "Connection to proxy refused".to_string())?;
    if reply[0] != 0x05 || reply[1] != method {
        return Err(REFUSED.into());
    }
    if let (Some(user), Some(pass)) = (&proxy.user, &proxy.pass) {
        let mut req = vec![0x01u8, user.len() as u8];
        req.extend_from_slice(user.as_bytes());
        req.push(pass.len() as u8);
        req.extend_from_slice(pass.as_bytes());
        tcp.write_all(&req).map_err(|_| REFUSED.to_string())?;
        let mut ar = [0u8; 2];
        tcp.read_exact(&mut ar).map_err(|_| REFUSED.to_string())?;
        if ar[0] != 0x01 || ar[1] != 0x00 {
            return Err(REFUSED.into());
        }
    }
    let mut req = vec![0x05u8, 0x01, 0x00];
    match host.parse::<std::net::Ipv4Addr>() {
        Ok(ip) => {
            req.push(0x01);
            req.extend_from_slice(&ip.octets());
        }
        Err(_) => {
            req.push(0x03);
            req.push(host.len() as u8);
            req.extend_from_slice(host.as_bytes());
        }
    }
    req.extend_from_slice(&port.to_be_bytes());
    tcp.write_all(&req).map_err(|_| REFUSED.to_string())?;
    let mut head = [0u8; 4];
    tcp.read_exact(&mut head).map_err(|_| REFUSED.to_string())?;
    if head[0] != 0x05 || head[1] != 0x00 {
        return Err(REFUSED.into());
    }
    let mut name_len = [0u8; 1];
    let skip = match head[3] {
        0x01 => 4,
        0x04 => 16,
        0x03 => {
            tcp.read_exact(&mut name_len).map_err(|_| REFUSED.to_string())?;
            name_len[0] as usize
        }
        _ => return Err(REFUSED.into()),
    };
    let mut junk = vec![0u8; skip + 2];
    tcp.read_exact(&mut junk).map_err(|_| REFUSED.to_string())?;
    Ok(tcp)
}

fn connect_socket(
    server: &ServerConf,
    proxy: Option<&Socks5>,
    timeout: Duration,
) -> Result<Box<dyn Rw>, String> {
    let addr = format!("{}:{}", server.host, server.port);
    let tcp = match proxy {
        // The original installs the proxy application-wide (QNetworkProxy), so
        // even a loopback server goes through it.
        Some(p) => socks_connect(p, &server.host, server.port, timeout)?,
        _ => {
            let sock = (server.host.as_str(), server.port)
                .to_socket_addrs()
                .map_err(|e| format!("Could not resolve {addr}: {e}"))?
                .next()
                .ok_or_else(|| format!("Could not resolve {addr}"))?;
            TcpStream::connect_timeout(&sock, timeout).map_err(|e| format!("Could not connect to {addr}: {e}"))?
        }
    };
    tcp.set_read_timeout(Some(timeout)).ok();
    tcp.set_write_timeout(Some(timeout)).ok();
    tcp.set_nodelay(true).ok();
    if server.ssl {
        let tls = native_tls::TlsConnector::new().map_err(|e| format!("TLS init failed: {e}"))?;
        let stream = tls
            .connect(&server.host, tcp)
            .map_err(|e| format!("TLS handshake with {} failed: {e}", server.host))?;
        Ok(Box::new(stream))
    } else {
        Ok(Box::new(tcp))
    }
}

impl Connection {
    pub fn open(
        server: &ServerConf,
        proxy: Option<&Socks5>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let io = connect_socket(server, proxy, timeout)?;
        let mut c = Connection { io: BufReader::new(io), host: server.host.clone() };
        let greeting = c.read_line()?;
        if !is_ok(&greeting) {
            return Err(format!("NNTP server rejected connection: {greeting}"));
        }
        if !server.user.is_empty() {
            c.send("AUTHINFO USER ", &server.user)?;
            let resp = c.read_line()?;
            if !(is_ok(&resp) || resp.starts_with("381")) {
                return Err(format!("AUTHINFO USER rejected: {resp}"));
            }
            if !resp.starts_with("281") {
                c.send("AUTHINFO PASS ", &server.pass)?;
                let resp = c.read_line()?;
                if !is_ok(&resp) {
                    return Err(format!("Authentication failed: {resp}"));
                }
            }
        }
        Ok(c)
    }

    fn send(&mut self, prefix: &str, payload: &str) -> Result<(), String> {
        let mut line = String::with_capacity(prefix.len() + payload.len() + 3);
        line.push_str(prefix);
        line.push_str(payload);
        line.push_str("\r\n");
        let io = self.io.get_mut();
        io.write_all(line.as_bytes()).map_err(|e| e.to_string())?;
        io.flush().map_err(|e| e.to_string())
    }

    fn read_line(&mut self) -> Result<String, String> {
        let mut line = String::new();
        self.io.read_line(&mut line).map_err(|e| format!("Read error: {e}"))?;
        Ok(line.trim_end().to_string())
    }

    /// POST one prepared article; returns Ok(true) on 240, Ok(false) on a rejected post.
    pub fn post(&mut self, body: &[u8]) -> Result<bool, String> {
        self.send("POST", "")?;
        let resp = self.read_line()?;
        if !resp.starts_with("340") {
            if resp.starts_with("440") || resp.starts_with("441") {
                return Ok(false);
            }
            return Err(format!("POST rejected: {resp}"));
        }
        let io = self.io.get_mut();
        io.write_all(body).map_err(|e| e.to_string())?;
        io.write_all(b".\r\n").map_err(|e| e.to_string())?;
        io.flush().map_err(|e| e.to_string())?;
        let resp = self.read_line()?;
        if resp.starts_with("240") {
            Ok(true)
        } else if resp.starts_with("44") {
            Ok(false)
        } else {
            Err(format!("Article not accepted: {resp}"))
        }
    }
    /// `STAT` one article: Ok(true) when present, Ok(false) when missing.
    pub fn stat(&mut self, message_id: &str) -> Result<bool, String> {
        let wrapped = if message_id.starts_with('<') && message_id.ends_with('>') {
            message_id.to_string()
        } else {
            format!("<{message_id}>")
        };
        self.send("stat ", &wrapped)?;
        let resp = self.read_line()?;
        classify_stat(&resp)
    }
}

/// Reply-code logic for `stat`, kept pure so it is testable without a socket:
/// `223` = present, `430`/`423` = missing, anything else is an error.
fn classify_stat(resp: &str) -> Result<bool, String> {
    if resp.starts_with("223") {
        Ok(true)
    } else if resp.starts_with("430") || resp.starts_with("423") {
        Ok(false)
    } else {
        Err(format!("STAT rejected: {resp}"))
    }
}

fn is_ok(resp: &str) -> bool {
    resp.starts_with('2')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_codes_detected() {
        assert!(is_ok("200 hello"));
        assert!(!is_ok("400 no"));
    }

    #[test]
    fn stat_reply_codes_are_classified() {
        assert!(matches!(classify_stat("223 0 <a@b>"), Ok(true)));
        assert!(matches!(classify_stat("430 no such article"), Ok(false)));
        assert!(matches!(classify_stat("423 no such article"), Ok(false)));
        assert!(classify_stat("500 unknown command").is_err());
    }
}