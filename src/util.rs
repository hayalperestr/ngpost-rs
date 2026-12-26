use rand::Rng;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// CRC32 (IEEE 802.3), as printed by yEnc `pcrc32=`.
pub fn crc32(data: &[u8]) -> u32 {
    static mut TABLE: [u32; 256] = [0; 256];
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(|| {
        for i in 0..256u32 {
            let mut c = i;
            for _ in 0..8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            }
            unsafe { TABLE[i as usize] = c };
        }
    });
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = unsafe { TABLE[((crc ^ b as u32) & 0xFF) as usize] } ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

pub const ALNUM: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

pub fn random_alnum(len: usize) -> String {
    let mut rng = rand::thread_rng();
    (0..len).map(|_| ALNUM[rng.gen_range(0..ALNUM.len())] as char).collect()
}

/// Random poster, observed as 13 alphanumeric chars + `@ngPost.com`.
pub fn random_poster() -> String {
    format!("{}@ngPost.com", random_alnum(13))
}

/// QUuid::createUuid equivalent: random v4, lowercase hex, no dashes.
pub fn uuid4_hex() -> String {
    let mut b = [0u8; 16];
    rand::thread_rng().fill(&mut b);
    b[6] = (b[6] & 0x0F) | 0x40;
    b[8] = (b[8] & 0x3F) | 0x80;
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn human_size(bytes: u64) -> String {
    const U: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];
    let mut v = bytes as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    format!("{:.2} {}", v, U[i])
}

pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// Remove accents from a file name (NZB_RM_ACCENTS).
pub fn rm_accents(s: &str) -> String {
    let map = [
        ('À', 'A'), ('Á', 'A'), ('Â', 'A'), ('Ã', 'A'), ('Ä', 'A'), ('Å', 'A'),
        ('Æ', 'A'), ('Ç', 'C'), ('È', 'E'), ('É', 'E'), ('Ê', 'E'), ('Ë', 'E'),
        ('Ì', 'I'), ('Í', 'I'), ('Î', 'I'), ('Ï', 'I'), ('Ð', 'D'), ('Ñ', 'N'),
        ('Ò', 'O'), ('Ó', 'O'), ('Ô', 'O'), ('Õ', 'O'), ('Ö', 'O'), ('Ø', 'O'),
        ('Ù', 'U'), ('Ú', 'U'), ('Û', 'U'), ('Ü', 'U'), ('Ý', 'Y'), ('Þ', 'T'),
        ('ß', 's'), ('à', 'a'), ('á', 'a'), ('â', 'a'), ('ã', 'a'), ('ä', 'a'),
        ('å', 'a'), ('æ', 'a'), ('ç', 'c'), ('è', 'e'), ('é', 'e'), ('ê', 'e'),
        ('ë', 'e'), ('ì', 'i'), ('í', 'i'), ('î', 'i'), ('ï', 'i'), ('ð', 'd'),
        ('ñ', 'n'), ('ò', 'o'), ('ó', 'o'), ('ô', 'o'), ('õ', 'o'), ('ö', 'o'),
        ('ø', 'o'), ('ù', 'u'), ('ú', 'u'), ('û', 'u'), ('ü', 'u'), ('ý', 'y'),
        ('þ', 't'), ('ÿ', 'y'), ('İ', 'I'), ('ı', 'i'), ('Ş', 'S'), ('ş', 's'),
        ('Ğ', 'G'), ('ğ', 'g'),
    ];
    s.chars()
        .map(|c| map.iter().find(|(a, _)| *a == c).map(|(_, b)| *b).unwrap_or(c))
        .collect()
}

pub fn file_stem(name: &str) -> &str {
    match name.rfind('.') {
        Some(i) if i > 0 => &name[..i],
        _ => name,
    }
}

/// Broken-down local time: (year, month, day, hour, minute, second, milli).
fn local_parts() -> (i64, u32, u32, u32, u32, u32, u32) {
    #[cfg(windows)]
    {
        // ponytail: raw Win32 call instead of a time-zone crate; UTC fallback elsewhere.
        #[repr(C)]
        struct SysTime {
            year: u16,
            month: u16,
            dow: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milli: u16,
        }
        extern "system" {
            fn GetLocalTime(out: *mut SysTime);
        }
        let mut st = SysTime {
            year: 0,
            month: 0,
            dow: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milli: 0,
        };
        unsafe { GetLocalTime(&mut st) };
        (
            st.year as i64,
            st.month as u32,
            st.day as u32,
            st.hour as u32,
            st.minute as u32,
            st.second as u32,
            st.milli as u32,
        )
    }
    #[cfg(not(windows))]
    {
        let d = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default();
        let days = (d.as_secs() / 86400) as i64;
        let secs = (d.as_secs() % 86400) as u32;
        let (y, m, day) = civil_from_days(days);
        (
            y,
            m,
            day,
            secs / 3600,
            (secs % 3600) / 60,
            secs % 60,
            d.subsec_millis(),
        )
    }
}

/// Current local time as `YYYY/MM/DD HH:MM:SS` (history file).
pub fn now_csv() -> String {
    let (y, m, d, hh, mm, ss, _) = local_parts();
    format!("{y:04}/{m:02}/{d:02} {hh:02}:{mm:02}:{ss:02}")
}

/// Current local time as `HH:MM:SS.mmm`, the `[..]` prefix of debug lines.
pub fn now_stamp() -> String {
    let (_, _, _, hh, mm, ss, ms) = local_parts();
    format!("{hh:02}:{mm:02}:{ss:02}.{ms:03}")
}

// ---- console output -------------------------------------------------------
// ngPost is a Qt app: it writes CRLF line endings on every platform, so the
// port has to do the same for byte-identical output.

/// Convert bare \n line endings to \r\n, leaving existing \r\n alone.
pub fn crlf(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut previous = '\0';
    for c in text.chars() {
        if c == '\n' && previous != '\r' {
            out.push_str("\r\n");
        } else {
            out.push(c);
        }
        previous = c;
    }
    out
}

// Qt prints through QString::toLocal8Bit(), i.e. the system ANSI code page
// (CP_ACP), not UTF-8: 'ğ' leaves as 0xF0 on a Turkish Windows, 'é' as 0xE9,
// and anything unrepresentable as '?'. The port has to write the same bytes.
#[cfg(windows)]
extern "system" {
    fn WideCharToMultiByte(
        code_page: u32,
        flags: u32,
        wide: *const u16,
        wide_len: i32,
        narrow: *mut u8,
        narrow_len: i32,
        default_char: *const u8,
        used_default: *mut i32,
    ) -> i32;
}

pub fn local_bytes(text: &str) -> Vec<u8> {
    #[cfg(windows)]
    {
        const CP_ACP: u32 = 0;
        let wide: Vec<u16> = text.encode_utf16().collect();
        let wide = if wide.is_empty() { vec![0] } else { wide };
        let needed = unsafe {
            WideCharToMultiByte(
                CP_ACP,
                0,
                wide.as_ptr(),
                wide.len() as i32,
                std::ptr::null_mut(),
                0,
                std::ptr::null(),
                std::ptr::null_mut(),
            )
        };
        if needed > 0 {
            let mut buf = vec![0u8; needed as usize];
            let written = unsafe {
                WideCharToMultiByte(
                    CP_ACP,
                    0,
                    wide.as_ptr(),
                    wide.len() as i32,
                    buf.as_mut_ptr(),
                    needed,
                    std::ptr::null(),
                    std::ptr::null_mut(),
                )
            };
            if written > 0 {
                buf.truncate(written as usize);
                return buf;
            }
        }
    }
    text.as_bytes().to_vec()
}

pub fn write_stdout(text: &str) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(&local_bytes(text));
    let _ = out.flush();
}

pub fn write_stderr(text: &str) {
    use std::io::Write;
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(&local_bytes(text));
    let _ = err.flush();
}

/// println! with the original's CRLF line ending.
#[macro_export]
macro_rules! outln {
    () => { $crate::util::write_stdout("\r\n") };
    ($($arg:tt)*) => {
        $crate::util::write_stdout(&$crate::util::crlf(&format!("{}\n", format!($($arg)*))))
    };
}

/// print! with CRLF inside the text (progress bars keep their own \r).
#[macro_export]
macro_rules! out {
    ($($arg:tt)*) => {
        $crate::util::write_stdout(&$crate::util::crlf(&format!($($arg)*)))
    };
}

/// eprintln! with the original's CRLF line ending.
#[macro_export]
macro_rules! errln {
    () => { $crate::util::write_stderr("\r\n") };
    ($($arg:tt)*) => {
        $crate::util::write_stderr(&$crate::util::crlf(&format!("{}\n", format!($($arg)*))))
    };
}

#[cfg(not(windows))]
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

// ---- paths ---------------------------------------------------------------

/// Absolute form of a path (what Qt's absoluteFilePath() prints).
pub fn absolute(path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir().unwrap_or_default().join(path)
    }
}

/// Path printed with forward slashes, as compression sources are logged.
pub fn forward(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// Path printed with backslashes, as par2 arguments are logged on Windows.
pub fn back(path: &Path) -> String {
    path.display().to_string().replace('/', "\\")
}

/// The `nzb file:` display. A renamed post (`_1`) prints absolute, fully
/// forward-slash; with MONITOR_NZB_FOLDERS the path is printed as built
/// (forward-slash, relative when no -o folder was given); otherwise an
/// absolute, forward-slash directory then a backslash and the file name; a
/// plain file name stays plain.
pub fn nzb_display(path: &Path, renamed: bool, folder_mode: bool) -> String {
    // A renamed file is always printed absolute, fully forward-slash.
    if renamed {
        return forward(&absolute(path));
    }
    if folder_mode {
        return forward(path);
    }
    // A plain file name (no folder in the argument) stays plain.
    let has_dir = match path.parent() {
        Some(dir) => !dir.as_os_str().is_empty(),
        None => false,
    };
    if !has_dir {
        return path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.display().to_string());
    }
    let abs = absolute(path);
    let name = abs
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| abs.display().to_string());
    if renamed {
        return forward(&abs);
    }
    match abs.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => {
            format!("{}\\{name}", dir.to_string_lossy().replace('\\', "/"))
        }
        _ => name,
    }
}

/// Recursive size of a file or directory tree.
pub fn dir_size(path: &Path) -> u64 {
    let meta = match fs::symlink_metadata(path) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let mut total = 0;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            total += dir_size(&entry.path());
        }
    }
    total
}

/// Whether a folder accepts new files (the nzbPath validation of the original).
pub fn is_writable(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    let probe = dir.join(format!(".ngpost-write-{}", random_alnum(8)));
    match fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

/// Volume facts for a path: (total bytes, available bytes, file system, root).
#[cfg(windows)]
pub fn volume_info(path: &Path) -> Option<(u64, u64, String, String)> {
    use std::os::windows::ffi::OsStrExt;
    #[repr(C)]
    #[derive(Default)]
    struct ULarge {
        low: u32,
        high: u32,
    }
    extern "system" {
        fn GetDiskFreeSpaceExW(
            dir: *const u16,
            free_for_caller: *mut ULarge,
            total: *mut ULarge,
            total_free: *mut ULarge,
        ) -> i32;
        fn GetVolumeInformationW(
            root: *const u16,
            volume_name: *mut u16,
            volume_name_len: u32,
            serial: *mut u32,
            max_component: *mut u32,
            flags: *mut u32,
            fs_name: *mut u16,
            fs_name_len: u32,
        ) -> i32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = ULarge::default();
    let mut total = ULarge::default();
    let mut total_free = ULarge::default();
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut total_free) };
    if ok == 0 {
        return None;
    }
    // "C:/" for a drive path, like QStorageInfo::rootPath.
    let text = path.to_string_lossy().replace('\\', "/");
    let root = match text.find(":/") {
        Some(i) => text[..i + 2].to_string(),
        None => text.split('/').next().unwrap_or("").to_string(),
    };
    let root_wide: Vec<u16> = root.encode_utf16().chain(Some(0)).collect();
    let mut fs = [0u16; 64];
    let mut serial = 0u32;
    let mut max_component = 0u32;
    let mut flags = 0u32;
    let mut volume = [0u16; 64];
    let fs_ok = unsafe {
        GetVolumeInformationW(
            root_wide.as_ptr(),
            volume.as_mut_ptr(),
            volume.len() as u32,
            &mut serial,
            &mut max_component,
            &mut flags,
            fs.as_mut_ptr(),
            fs.len() as u32,
        )
    };
    let fs_name = if fs_ok == 0 {
        String::new()
    } else {
        let len = fs.iter().position(|c| *c == 0).unwrap_or(fs.len());
        String::from_utf16_lossy(&fs[..len])
    };
    Some((
        ((total.high as u64) << 32) | total.low as u64,
        ((free.high as u64) << 32) | free.low as u64,
        fs_name,
        root,
    ))
}

/// Free bytes available on the volume holding path.
#[cfg(windows)]
pub fn free_space(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    #[repr(C)]
    #[derive(Default)]
    struct ULarge {
        low: u32,
        high: u32,
    }
    extern "system" {
        fn GetDiskFreeSpaceExW(
            dir: *const u16,
            free_for_caller: *mut ULarge,
            total: *mut ULarge,
            total_free: *mut ULarge,
        ) -> i32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = ULarge::default();
    let mut total = ULarge::default();
    let mut total_free = ULarge::default();
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, &mut total, &mut total_free) };
    if ok == 0 {
        return None;
    }
    Some(((free.high as u64) << 32) | free.low as u64)
}

#[cfg(not(windows))]
pub fn free_space(_path: &Path) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_known_vector() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn accents_are_removed() {
        assert_eq!(rm_accents("Çağrı_İbrahim"), "Cagri_Ibrahim");
    }
}