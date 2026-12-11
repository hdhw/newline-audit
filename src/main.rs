use newline_audit::inspect;
use std::{env, fs::File, process::ExitCode};

fn main() -> ExitCode {
    let paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.is_empty() {
        eprintln!("Usage: newline-audit FILE...");
        return ExitCode::from(2);
    }
    let mut status = 0;
    for path in paths {
        match File::open(&path).and_then(inspect) {
            Ok(stats) => {
                println!(
                    "{:?}: LF={} CRLF={} bare-CR={} missing-final={}",
                    path, stats.lf, stats.crlf, stats.bare_cr, stats.missing_final_newline
                );
                if stats.has_findings() && status == 0 {
                    status = 1;
                }
            }
            Err(error) => {
                eprintln!("{:?}: {}", path, error);
                status = 2;
            }
        }
    }
    ExitCode::from(status)
}
