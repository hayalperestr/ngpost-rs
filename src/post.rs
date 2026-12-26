//! Post planning: files -> yEnc articles + NZB file records.

use crate::nzb::{nzb_subject, NzbFile, Segment};
use crate::util::{random_poster, rm_accents, uuid4_hex};
use crate::yenc::{encode_part, Part};
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub enum Source {
    File(PathBuf),
    Mem(Vec<u8>),
}

#[derive(Clone, Debug)]
pub struct SourceFile {
    pub name: String,
    pub source: Source,
    pub size: u64,
}

impl SourceFile {
    pub fn from_path(p: &std::path::Path) -> io::Result<Self> {
        let meta = std::fs::metadata(p)?;
        Ok(Self {
            name: p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            source: Source::File(p.to_path_buf()),
            size: meta.len(),
        })
    }

    fn read_range(&self, begin: u64, len: usize) -> io::Result<Vec<u8>> {
        match &self.source {
            Source::Mem(v) => Ok(v.get(begin as usize..begin as usize + len).unwrap_or(&[]).to_vec()),
            Source::File(p) => {
                use std::io::{Read, Seek, SeekFrom};
                let mut f = std::fs::File::open(p)?;
                f.seek(SeekFrom::Start(begin))?;
                let mut buf = vec![0u8; len];
                let n = f.read(&mut buf)?;
                buf.truncate(n);
                Ok(buf)
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Article {
    pub bytes: u64,
    pub number: usize,
    pub message_id: String,
    /// Part start offset in the source (0-based).
    pub begin: u64,
    /// `From:` value for this article (random when obfuscated).
    pub header_from: String,
    /// `Subject:` value for this article (the uuid when obfuscated).
    pub subject: String,
}

#[derive(Clone, Debug)]
pub struct FilePlan {
    pub name: String,
    pub size: u64,
    pub poster: String,
    pub nzb_subject: String,
    pub groups: Vec<String>,
    pub source: Source,
    pub articles: Vec<Article>,
}

impl FilePlan {
    /// Encode one article on demand, so RAM stays bounded by one part.
    pub fn render_article(&self, idx: usize) -> io::Result<Vec<u8>> {
        let a = &self.articles[idx];
        let source = SourceFile {
            name: self.name.clone(),
            source: self.source.clone(),
            size: self.size,
        };
        let data = source.read_range(a.begin, a.bytes as usize)?;
        let body = encode_part(&Part {
            name: &self.name,
            file_size: self.size,
            part: a.number,
            total: self.articles.len(),
            begin: a.begin,
            data: &data,
        });
        Ok(assemble(
            &a.header_from,
            &self.groups,
            &a.subject,
            &a.message_id,
            &body,
        ))
    }

    pub fn to_nzb_file(&self, date: u64) -> NzbFile {
        NzbFile {
            poster: self.poster.clone(),
            date,
            subject: self.nzb_subject.clone(),
            groups: self.groups.clone(),
            segments: self
                .articles
                .iter()
                .map(|a| Segment { bytes: a.bytes, number: a.number, message_id: a.message_id.clone() })
                .collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PostOptions {
    pub from: Option<String>,
    pub gen_from: bool,
    pub obfuscate: bool,
    pub groups: Vec<String>,
    pub msg_id_sig: String,
    pub article_size: u64,
    pub rm_accents: bool,
}

fn assemble(from: &str, groups: &[String], subject: &str, message_id: &str, body: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(body.len() + 256);
    out.extend_from_slice(format!("From: {from}\r\n").as_bytes());
    out.extend_from_slice(format!("Newsgroups: {}\r\n", groups.join(",")).as_bytes());
    out.extend_from_slice(format!("Subject: {subject}\r\n").as_bytes());
    out.extend_from_slice(format!("Message-ID: <{message_id}>\r\n\r\n").as_bytes());
    out.extend_from_slice(body);
    out
}

/// One entry per file, in input order. `index` is 1-based within the post.
pub fn build_post(files: &[SourceFile], o: &PostOptions) -> io::Result<Vec<FilePlan>> {
    let total = files.len();
    let mut plans = Vec::with_capacity(total);
    for (idx, f) in files.iter().enumerate() {
        let name = if o.rm_accents { rm_accents(&f.name) } else { f.name.clone() };
        let poster = match (&o.from, o.gen_from) {
            (Some(from), false) => from.clone(),
            _ => random_poster(),
        };
        let parts = f.size.div_ceil(o.article_size).max(1);
        let mut articles = Vec::with_capacity(parts as usize);
        for p in 1..=parts {
            let begin = (p - 1) * o.article_size;
            let bytes = (f.size - begin).min(o.article_size);
            let uuid = uuid4_hex();
            let message_id = format!("{uuid}@{}", o.msg_id_sig);
            let subject = if o.obfuscate {
                uuid.clone()
            } else {
                format!("[{}/{}] \"{}\" ({}/{})", idx + 1, total, name, p, parts)
            };
            let header_from = if o.obfuscate { random_poster() } else { poster.clone() };
            articles.push(Article {
                bytes,
                number: p as usize,
                message_id,
                begin,
                header_from,
                subject,
            });
        }
        plans.push(FilePlan {
            nzb_subject: nzb_subject(idx + 1, total, &name, 1, parts as usize, f.size),
            name,
            size: f.size,
            poster,
            groups: o.groups.clone(),
            source: f.source.clone(),
            articles,
        });
    }
    Ok(plans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn article_headers_match_ngpost() {
        let f = SourceFile { name: "test.bin".into(), source: Source::Mem(vec![0u8; 16]), size: 16 };
        let o = PostOptions {
            from: Some("tester@example.com".into()),
            gen_from: false,
            obfuscate: false,
            groups: vec!["alt.binaries.test".into()],
            msg_id_sig: "ngPost".into(),
            article_size: 16,
            rm_accents: false,
        };
        let plans = build_post(&[f], &o).unwrap();
        let body = plans[0].render_article(0).unwrap();
        let text = String::from_utf8_lossy(&body);
        assert!(text.starts_with("From: tester@example.com\r\nNewsgroups: alt.binaries.test\r\nSubject: [1/1] \"test.bin\" (1/1)\r\nMessage-ID: <"));
        assert_eq!(plans[0].nzb_subject, "[1/1] - \"test.bin\" yEnc (1/1) 16");
    }

    #[test]
    fn split_counts_parts_by_article_size() {
        let f = SourceFile { name: "a".into(), source: Source::Mem(vec![0u8; 10]), size: 10 };
        let mut o = PostOptions {
            from: None,
            gen_from: false,
            obfuscate: false,
            groups: vec!["g".into()],
            msg_id_sig: "ngPost".into(),
            article_size: 4,
            rm_accents: false,
        };
        o.gen_from = true;
        let plans = build_post(&[f], &o).unwrap();
        assert_eq!(plans[0].articles.len(), 3);
        let sizes: Vec<u64> = plans[0].articles.iter().map(|a| a.bytes).collect();
        assert_eq!(sizes, vec![4, 4, 2]);
    }
}