//! Byte parity against captures made from the original ngPost v4.16.

use ngpost_rs::nzb::{nzb_subject, Nzb, NzbFile, Segment};
use ngpost_rs::post::{build_post, PostOptions, Source, SourceFile};
use ngpost_rs::yenc::{encode_part, Part};
use std::path::PathBuf;

fn fixture(name: &str) -> Vec<u8> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(name);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn split_headers(bytes: &[u8]) -> (Vec<&str>, &[u8]) {
    let pos = bytes.windows(4).position(|w| w == b"\r\n\r\n").expect("header terminator");
    let head = std::str::from_utf8(&bytes[..pos]).unwrap();
    (head.split("\r\n").collect(), &bytes[pos + 4..])
}

fn assert_bytes_eq(got: &[u8], want: &[u8], what: &str) {
    if got == want {
        return;
    }
    let at = got.iter().zip(want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
    let lo = at.saturating_sub(60);
    let hi = (at + 60).min(got.len().min(want.len()));
    panic!(
        "{what} differs at {at}\n got: {:?}\nwant: {:?}",
        String::from_utf8_lossy(&got[lo..hi.min(got.len())]),
        String::from_utf8_lossy(&want[lo..hi.min(want.len())])
    );
}

#[test]
fn article_body_and_headers_match_capture() {
    // lead.bin = 512 bytes of 0x41 with 0xF6 at 0/128/256/384; captured as
    // part 1/1 of a single-article post (yEnc line leading-space quirk).
    let mut data = vec![0x41u8; 512];
    for off in [0usize, 128, 256, 384] {
        data[off] = 0xF6;
    }
    let f = SourceFile { name: "lead.bin".into(), source: Source::Mem(data), size: 512 };
    let o = PostOptions {
        from: Some("tester@example.com".into()),
        gen_from: false,
        obfuscate: false,
        groups: vec!["alt.binaries.test".into()],
        msg_id_sig: "ngPost".into(),
        article_size: 716800,
        rm_accents: false,
    };
    let plan = build_post(&[f], &o).unwrap();
    let expected = fixture("lead-art.bin");
    let (exp_heads, exp_body) = split_headers(&expected);
    let rendered = plan[0].render_article(0).unwrap();
    let (got_heads, got_body) = split_headers(&rendered);
    assert_eq!(&got_heads[0..3], &exp_heads[0..3]);
    assert!(got_heads[3].starts_with("Message-ID: <"));
    assert_bytes_eq(got_body, exp_body, "article body");
}

#[test]
fn single_file_nzb_matches_capture() {
    let n = Nzb {
        meta: vec![],
        files: vec![NzbFile {
            poster: "tester@example.com".into(),
            date: 1_795_118_064,
            subject: nzb_subject(1, 1, "test.bin", 1, 4, 16384),
            groups: vec!["alt.binaries.test".into()],
            segments: vec![
                Segment { bytes: 4096, number: 1, message_id: "48e3013d2dda4599b947df2f34b4d739@ngPost".into() },
                Segment { bytes: 4096, number: 2, message_id: "dbd5867af0c7422b8091698a3242a07b@ngPost".into() },
                Segment { bytes: 4096, number: 3, message_id: "772d2e45c9c24fcf87178a3e76cefe05@ngPost".into() },
                Segment { bytes: 4096, number: 4, message_id: "065940b47b5a42dfad34a70f8483eb10@ngPost".into() },
            ],
        }],
    };
    assert_eq!(n.render(), String::from_utf8(fixture("single.nzb")).unwrap());
}

#[test]
fn meta_nzb_matches_capture() {
    let n = Nzb {
        meta: vec![("password".into(), "secret".into())],
        files: vec![NzbFile {
            poster: "fixed@example.com".into(),
            date: 1_795_118_176,
            subject: nzb_subject(1, 1, "fileB.bin", 1, 1, 1000),
            groups: vec!["alt.binaries.obf".into()],
            segments: vec![Segment {
                bytes: 1000,
                number: 1,
                message_id: "76f259642dd940f4941d74b862f67444@ngPost".into(),
            }],
        }],
    };
    assert_eq!(n.render(), String::from_utf8(fixture("meta.nzb")).unwrap());
}

#[test]
fn obfuscated_article_matches_capture() {
    // Captured fileB.bin content: 7..106 repeating (C:\ngPost\mock2\b\fileB.bin).
    let data: Vec<u8> = (0..1000u32).map(|i| (i % 100 + 7) as u8).collect();
    let body = encode_part(&Part {
        name: "fileB.bin",
        file_size: 1000,
        part: 1,
        total: 1,
        begin: 0,
        data: &data,
    });
    let expected = fixture("obf-art.bin");
    let (_, exp_body) = split_headers(&expected);
    assert_bytes_eq(&body, exp_body, "obfuscated article body");
}

#[test]
fn obfuscated_post_hides_the_name() {
    let f = SourceFile { name: "fileB.bin".into(), source: Source::Mem(vec![0u8; 10]), size: 10 };
    let o = PostOptions {
        from: Some("fixed@example.com".into()),
        gen_from: false,
        obfuscate: true,
        groups: vec!["alt.binaries.obf".into()],
        msg_id_sig: "ngPost".into(),
        article_size: 10,
        rm_accents: false,
    };
    let plan = build_post(&[f], &o).unwrap();
    let rendered = plan[0].render_article(0).unwrap();
    let (heads, _) = split_headers(&rendered);
    let subject = heads[2].trim_start_matches("Subject: ").to_string();
    assert_eq!(format!("Message-ID: <{subject}@ngPost>"), heads[3]);
    assert!(!subject.contains("fileB"));
    let from = heads[0].trim_start_matches("From: ");
    assert!(from.ends_with("@ngPost.com"), "obfuscated From: {from}");
    assert_eq!(plan[0].poster, "fixed@example.com");
}