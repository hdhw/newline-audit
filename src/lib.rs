use std::io::{self, Read};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub bytes: u64,
    pub lf: u64,
    pub crlf: u64,
    pub bare_cr: u64,
    pub missing_final_newline: bool,
}

impl Stats {
    pub fn mixed(&self) -> bool {
        [self.lf, self.crlf, self.bare_cr]
            .iter()
            .filter(|&&count| count > 0)
            .count()
            > 1
    }

    pub fn has_findings(&self) -> bool {
        self.mixed() || self.bare_cr > 0 || self.missing_final_newline
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Any,
    Lf,
    Crlf,
}

pub fn findings(stats: &Stats, required: Style) -> Vec<&'static str> {
    let mut issues = Vec::new();
    if stats.mixed() {
        issues.push("mixed-endings");
    }
    if stats.bare_cr > 0 {
        issues.push("bare-cr");
    }
    if stats.missing_final_newline {
        issues.push("missing-final-newline");
    }
    if required == Style::Lf && stats.crlf > 0 {
        issues.push("unexpected-crlf");
    }
    if required == Style::Crlf && stats.lf > 0 {
        issues.push("unexpected-lf");
    }
    issues
}

/// Inspect a byte stream using bounded memory. CRLF is one ending, even across reads.
pub fn inspect(mut reader: impl Read) -> io::Result<Stats> {
    let mut stats = Stats::default();
    let mut buffer = [0_u8; 8192];
    let mut pending_cr = false;
    let mut last = None;
    loop {
        let length = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(length) => length,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        stats.bytes += length as u64;
        for &byte in &buffer[..length] {
            last = Some(byte);
            if pending_cr {
                pending_cr = false;
                if byte == b'\n' {
                    stats.crlf += 1;
                    continue;
                }
                stats.bare_cr += 1;
            }
            match byte {
                b'\r' => pending_cr = true,
                b'\n' => stats.lf += 1,
                _ => {}
            }
        }
    }
    if pending_cr {
        stats.bare_cr += 1;
    }
    stats.missing_final_newline = last.is_some_and(|byte| byte != b'\n' && byte != b'\r');
    Ok(stats)
}
