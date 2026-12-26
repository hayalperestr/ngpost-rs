//! yEnc encoder, byte-identical to ngPost v4.16's observed output.

use crate::util::crc32;

pub struct Part<'a> {
    pub name: &'a str,
    pub file_size: u64,
    pub part: usize,
    pub total: usize,
    pub begin: u64, // 0-based offset of this part
    pub data: &'a [u8],
}

/// Encode one article body:
///
/// ```text
/// =ybegin part=P total=T line=128 size=FILE_SIZE name=NAME\r\n
/// =ypart begin=BEGIN+1 end=BEGIN+LEN\r\n
/// <yEnc data, lines of at most 128 encoded chars>\r\n
/// =yend size=LEN pcrc32=<lowercase hex, no padding>\r\n
/// ```
pub fn encode_part(p: &Part<'_>) -> Vec<u8> {
    let mut out = Vec::with_capacity(p.data.len() + p.data.len() / 2 + 200);
    out.extend_from_slice(
        format!(
            "=ybegin part={} total={} line=128 size={} name={}\r\n",
            p.part, p.total, p.file_size, p.name
        )
        .as_bytes(),
    );
    out.extend_from_slice(
        format!("=ypart begin={} end={}\r\n", p.begin + 1, p.begin + p.data.len() as u64).as_bytes(),
    );

    let mut on_line = 0usize;
    for &b in p.data {
        let v = b.wrapping_add(42);
        // Space, tab and dot are escaped only at the start of a line; 0, LF,
        // CR and '=' always (ngPost's Yenc::encode switch).
        let at_start = on_line == 0 && matches!(v, 0x09 | 0x20 | 0x2E);
        let escaped = matches!(v, 0x00 | 0x0A | 0x0D | 0x3D) || at_start;
        // ngPost breaks *after* a unit reached 128 encoded chars, so a two-char
        // escape pair may end the line at 129 (observed: 31 lines of 128, one of 129).
        if escaped {
            out.push(b'=');
            out.push(v.wrapping_add(64));
            on_line += 2;
        } else {
            out.push(v);
            on_line += 1;
        }
        if on_line >= 128 {
            out.extend_from_slice(b"\r\n");
            on_line = 0;
        }
    }
    if on_line > 0 {
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(
        format!("=yend size={} pcrc32={:x}\r\n", p.data.len(), crc32(p.data)).as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_result_values_0_10_13_61() {
        // escaping applies to (byte + 42): 0xD6->0x00, 0xE0->0x0A, 0xE3->0x0D, 0x13->0x3D
        let data = [0xD6u8, 0xE0, 0xE3, 0x13];
        let body = encode_part(&Part {
            name: "x",
            file_size: 4,
            part: 1,
            total: 1,
            begin: 0,
            data: &data,
        });
        let s = String::from_utf8_lossy(&body);
        let payload = s.split("\r\n").nth(2).unwrap();
        assert_eq!(payload, "=@=J=M=}");
    }

    #[test]
    fn escapes_tab_and_dot_at_line_start_only() {
        // 0xDF + 42 = 0x09 (tab), 0x04 + 42 = 0x2E (dot): escaped only at column 0.
        // Line 1 holds data[0..128], so line 2 starts at 128 and line 3 at 255.
        let mut data = [0x41u8; 400];
        data[128] = 0xDF;
        data[255] = 0x04;
        let body = encode_part(&Part {
            name: "x",
            file_size: data.len() as u64,
            part: 1,
            total: 1,
            begin: 0,
            data: &data,
        });
        let s = String::from_utf8_lossy(&body);
        let lines: Vec<&str> = s.split("\r\n").collect();
        assert!(lines[3].starts_with("=I"), "second body line: {:?}", lines[3]);
        // A leading dot is escaped as "=n" (0x2E + 64).
        assert!(lines[4].starts_with("=n"), "third body line: {:?}", lines[4]);
    }

    #[test]
    fn escapes_space_at_line_start_only() {
        // 0xF6 -> space (0x20) encoded; 0x41 -> "k". A leading space becomes "=`".
        let mut data = [0x41u8; 200];
        data[0] = 0xF6;
        data[130] = 0xF6;
        let body = encode_part(&Part {
            name: "x",
            file_size: data.len() as u64,
            part: 1,
            total: 1,
            begin: 0,
            data: &data,
        });
        let s = String::from_utf8_lossy(&body);
        let lines: Vec<&str> = s.split("\r\n").collect();
        assert!(lines[2].starts_with("=`"), "first body line: {:?}", lines[2]);
        assert_eq!(lines[2].len(), 128);
        // The second line starts with the same byte value but not at line start.
        assert!(lines[3].contains(' '), "second body line: {:?}", lines[3]);
    }
}