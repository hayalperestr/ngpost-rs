//! NZB writer, byte-format identical to ngPost v4.16 (LF line endings).
//! Also a minimal reader for the subset the writer produces.

use crate::util::xml_escape;
use std::path::Path;

pub struct Segment {
    pub bytes: u64,
    pub number: usize,
    pub message_id: String,
}

pub struct NzbFile {
    pub poster: String,
    pub date: u64,
    pub subject: String,
    pub groups: Vec<String>,
    pub segments: Vec<Segment>,
}

#[derive(Default)]
pub struct Nzb {
    pub meta: Vec<(String, String)>,
    pub files: Vec<NzbFile>,
}

/// `[i/n] - "name" yEnc (p/parts) size` — the NZB `subject` attribute.
pub fn nzb_subject(index: usize, total: usize, name: &str, part: usize, parts: usize, size: u64) -> String {
    format!("[{}/{}] - \"{}\" yEnc ({}/{}) {}", index, total, name, part, parts, size)
}

impl Nzb {
    pub fn render(&self) -> String {
        let mut s = String::new();
        s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        s.push_str("<!DOCTYPE nzb PUBLIC \"-//newzBin//DTD NZB 1.1//EN\" \"http://www.newzbin.com/DTD/nzb/nzb-1.1.dtd\">\n");
        s.push_str("<nzb xmlns=\"http://www.newzbin.com/DTD/2003/nzb\">\n");
        if !self.meta.is_empty() {
            s.push_str("  <head>\n");
            for (k, v) in &self.meta {
                s.push_str(&format!(
                    "    <meta type=\"{}\">{}</meta>\n",
                    xml_escape(k),
                    xml_escape(v)
                ));
            }
            s.push_str("  </head>\n\n");
        }
        for f in &self.files {
            s.push_str(&format!(
                "  <file poster=\"{}\" date=\"{}\" subject=\"{}\">\n",
                xml_escape(&f.poster),
                f.date,
                xml_escape(&f.subject)
            ));
            s.push_str("    <groups>\n");
            for g in &f.groups {
                s.push_str(&format!("      <group>{}</group>\n", xml_escape(g)));
            }
            s.push_str("    </groups>\n");
            s.push_str("    <segments>\n");
            for seg in &f.segments {
                s.push_str(&format!(
                    "      <segment bytes=\"{}\" number=\"{}\">{}</segment>\n",
                    seg.bytes, seg.number, xml_escape(&seg.message_id)
                ));
            }
            s.push_str("    </segments>\n");
            s.push_str("  </file>\n");
        }
        s.push_str("</nzb>\n");
        s
    }
}

/// One `<file ...>` of a parsed NZB: its subject and every segment's message-id,
/// in document order.
#[derive(Debug)]
pub struct ParsedNzbFile {
    pub subject: String,
    pub segments: Vec<String>,
}

/// Minimal reader for the NZB subset `Nzb::render` writes: attribute order,
/// extra whitespace and LF/CRLF line endings are all tolerated. No XML crate.
pub fn parse_nzb(text: &str) -> Vec<ParsedNzbFile> {
    let mut files = Vec::new();
    let mut rest = text;
    while let Some(after) = find_tag(rest, "<file") {
        rest = after;
        let Some(gt) = rest.find('>') else { break };
        let subject = attr(&rest[..gt], "subject").unwrap_or_default();
        rest = &rest[gt + 1..];
        let end = rest.find("</file>").unwrap_or(rest.len());
        files.push(ParsedNzbFile {
            subject,
            segments: parse_segments(&rest[..end]),
        });
        rest = &rest[(end + "</file>".len()).min(rest.len())..];
    }
    files
}

/// Read an NZB from disk; only I/O failures are fatal.
pub fn parse_nzb_file(path: &Path) -> Result<Vec<ParsedNzbFile>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    Ok(parse_nzb(&text))
}

/// Find `<tag` in `hay` that really opens this element (not `<segment` matching
/// `<segments>`), returning the text right after the tag name.
fn find_tag<'a>(hay: &'a str, tag: &str) -> Option<&'a str> {
    let mut from = 0;
    while let Some(i) = hay[from..].find(tag) {
        let after = from + i + tag.len();
        match hay[after..].chars().next() {
            None => return Some(""),
            Some(c) if c.is_whitespace() || c == '>' || c == '/' => return Some(&hay[after..]),
            _ => from = after,
        }
    }
    None
}

fn parse_segments(block: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut rest = block;
    while let Some(after) = find_tag(rest, "<segment") {
        rest = after;
        let Some(gt) = rest.find('>') else { break };
        rest = &rest[gt + 1..];
        let Some(end) = rest.find("</segment>") else { break };
        let id = unescape(rest[..end].trim());
        if !id.is_empty() {
            segments.push(id);
        }
        rest = &rest[end + "</segment>".len()..];
    }
    segments
}

/// One attribute value from a tag body (`poster="..." date="..." subject="..."`).
fn attr(tag: &str, name: &str) -> Option<String> {
    let mut from = 0;
    while let Some(i) = tag[from..].find(name) {
        let start = from + i;
        let after = start + name.len();
        let boundary = start == 0 || tag.as_bytes()[start - 1].is_ascii_whitespace();
        let mut v = tag[after..].trim_start();
        if boundary && v.starts_with('=') {
            v = v[1..].trim_start();
            if let Some(q) = v.chars().next().filter(|q| *q == '"' || *q == '\'') {
                let body = &v[q.len_utf8()..];
                if let Some(end) = body.find(q) {
                    return Some(unescape(&body[..end]));
                }
            }
        }
        from = after;
    }
    None
}

/// Decode the XML entities `xml_escape` produces.
fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let mut matched = false;
        for (ent, ch) in [
            ("&amp;", '&'),
            ("&lt;", '<'),
            ("&gt;", '>'),
            ("&quot;", '"'),
            ("&apos;", '\''),
        ] {
            if let Some(tail) = rest.strip_prefix(ent) {
                out.push(ch);
                rest = tail;
                matched = true;
                break;
            }
        }
        if !matched {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_like_ngpost() {
        let n = Nzb {
            meta: vec![],
            files: vec![NzbFile {
                poster: "tester@example.com".into(),
                date: 1795118064,
                subject: nzb_subject(1, 1, "test.bin", 1, 4, 16384),
                groups: vec!["alt.binaries.test".into()],
                segments: vec![Segment { bytes: 4096, number: 1, message_id: "abc@ngPost".into() }],
            }],
        };
        let text = n.render();
        assert!(text.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n"));
        assert!(text.contains("subject=\"[1/1] - &quot;test.bin&quot; yEnc (1/4) 16384\""));
        assert!(text.ends_with("</nzb>\n"));
        assert!(!text.contains("\r"));
    }

    #[test]
    fn parses_single_nzb_fixture() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/single.nzb"
        ))
        .unwrap();
        let files = parse_nzb(&text);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].segments.len(), 4);
        assert_eq!(
            files[0].subject,
            "[1/1] - \"test.bin\" yEnc (1/4) 16384"
        );
        assert_eq!(
            files[0].segments[0],
            "48e3013d2dda4599b947df2f34b4d739@ngPost"
        );
        assert_eq!(
            files[0].segments[3],
            "065940b47b5a42dfad34a70f8483eb10@ngPost"
        );
    }

    #[test]
    fn parses_two_nzb_fixture() {
        let text = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/two.nzb"
        ))
        .unwrap();
        let files = parse_nzb(&text);
        assert_eq!(files.len(), 2);
        let counts: Vec<usize> = files.iter().map(|f| f.segments.len()).collect();
        assert_eq!(counts, vec![2, 1]);
        assert_eq!(files[0].subject, "[1/2] - \"fileA.dat\" yEnc (1/2) 5000");
        assert_eq!(files[1].subject, "[2/2] - \"fileB.bin\" yEnc (1/1) 1000");
        // Document order, not per-file grouping.
        assert_eq!(
            files[0].segments[1],
            "426d87aa8ac5428fbea92af83a8a8876@ngPost"
        );
        assert_eq!(
            files[1].segments[0],
            "71cf2795d2cb4d6db96b693f749525c7@ngPost"
        );
    }

    #[test]
    fn parser_tolerates_attribute_order_and_crlf() {
        let text = "<nzb>\r\n<file subject=\"a &quot;b&quot;\" poster=\"p@x\">\r\n\
                    <segments><segment number=\"1\" bytes=\"5\">one@ng</segment>\r\n\
                    <segment bytes=\"6\" number=\"2\">two@ng</segment></segments>\r\n\
                    </file></nzb>\r\n";
        let files = parse_nzb(text);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].subject, "a \"b\"");
        assert_eq!(files[0].segments, vec!["one@ng", "two@ng"]);
    }

    #[test]
    fn parse_nzb_file_reports_io_errors() {
        let err = parse_nzb_file(Path::new("definitely/missing/x.nzb")).unwrap_err();
        assert!(err.starts_with("Could not read"));
    }
}