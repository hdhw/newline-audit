use newline_audit::{findings, inspect, Stats, Style};
use std::io::{self, Cursor, Read};

#[test]
fn empty_files_are_clean_under_every_style() {
    let stats = inspect(Cursor::new(b"")).unwrap();
    assert_eq!(stats, Stats::default());
    for style in [Style::Any, Style::Lf, Style::Crlf] {
        assert!(findings(&stats, style).is_empty());
    }
}

#[test]
fn counts_all_three_endings_without_double_counting_crlf() {
    let stats = inspect(Cursor::new(b"one\r\ntwo\nthree\rfour")).unwrap();
    assert_eq!(stats.bytes, 19);
    assert_eq!((stats.lf, stats.crlf, stats.bare_cr), (1, 1, 1));
    assert!(stats.mixed());
    assert!(stats.missing_final_newline);
    assert_eq!(
        findings(&stats, Style::Any),
        vec!["mixed-endings", "bare-cr", "missing-final-newline"]
    );
}

#[test]
fn accepts_homogeneous_modern_endings_and_can_require_a_style() {
    let lf = inspect(Cursor::new(b"a\nb\n")).unwrap();
    let crlf = inspect(Cursor::new(b"a\r\nb\r\n")).unwrap();
    assert!(!lf.has_findings());
    assert!(!crlf.has_findings());
    assert!(findings(&lf, Style::Lf).is_empty());
    assert_eq!(findings(&lf, Style::Crlf), vec!["unexpected-lf"]);
    assert_eq!(findings(&crlf, Style::Lf), vec!["unexpected-crlf"]);
}

#[test]
fn final_bare_cr_is_an_ending_and_a_separate_finding() {
    let stats = inspect(Cursor::new(b"a\r\r")).unwrap();
    assert_eq!(stats.bare_cr, 2);
    assert!(!stats.missing_final_newline);
    assert_eq!(findings(&stats, Style::Any), vec!["bare-cr"]);
}

#[test]
fn lone_content_and_non_utf8_are_handled_as_bytes() {
    let stats = inspect(Cursor::new([0xff, 0x00, b'a'])).unwrap();
    assert_eq!(stats.bytes, 3);
    assert_eq!(findings(&stats, Style::Any), vec!["missing-final-newline"]);
}

struct OneByte(Cursor<Vec<u8>>);
impl Read for OneByte {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(&mut buffer[..1])
    }
}

#[test]
fn handles_crlf_split_across_arbitrary_read_boundaries() {
    let data = b"a\r\nb\rc\n\r\n".to_vec();
    assert_eq!(
        inspect(OneByte(Cursor::new(data.clone()))).unwrap(),
        inspect(Cursor::new(data)).unwrap()
    );
    let mut boundary = vec![b'a'; 8191];
    boundary.extend_from_slice(b"\r\n");
    let stats = inspect(Cursor::new(boundary)).unwrap();
    assert_eq!((stats.lf, stats.crlf, stats.bare_cr), (0, 1, 0));
}

struct InterruptedOnce {
    first: bool,
    content: Cursor<Vec<u8>>,
}
impl Read for InterruptedOnce {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.first {
            self.first = false;
            Err(io::Error::from(io::ErrorKind::Interrupted))
        } else {
            self.content.read(buffer)
        }
    }
}

#[test]
fn interrupted_reads_are_retried() {
    let stats = inspect(InterruptedOnce {
        first: true,
        content: Cursor::new(b"ok\n".to_vec()),
    })
    .unwrap();
    assert_eq!(stats.lf, 1);
}

struct BrokenReader;
impl Read for BrokenReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::PermissionDenied))
    }
}

#[test]
fn read_errors_are_propagated() {
    assert_eq!(
        inspect(BrokenReader).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied
    );
}
