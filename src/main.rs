use newline_audit::{findings, inspect, Stats, Style};
use std::{env, ffi::OsString, fmt::Write, fs::File, process::ExitCode};

const HELP: &str = "newline-audit — tiny endings, tidy files

Usage: newline-audit [OPTIONS] FILE...

  --json              Print a JSON report
  --require STYLE     Accepted endings: any (default), lf, crlf
  -h, --help          Show help
  -V, --version       Show version
  --                  Treat remaining arguments as file paths

Reads named files only. Does not rewrite files or scan directories.
Default findings: mixed endings, bare CR, or a missing final newline.
Empty files are clean. Pure LF and pure CRLF are both accepted by default.
Exit codes: 0 clean, 1 findings, 2 argument or read errors.
";

#[derive(Default)]
struct Options {
    json: bool,
    required: Style,
    help: bool,
    version: bool,
    paths: Vec<OsString>,
}

fn parse_args(args: impl Iterator<Item = OsString>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut args = args;
    let mut positional = false;
    while let Some(arg) = args.next() {
        if positional {
            options.paths.push(arg);
        } else if arg == "--" {
            positional = true;
        } else if arg == "--json" {
            options.json = true;
        } else if arg == "--help" || arg == "-h" {
            options.help = true;
        } else if arg == "--version" || arg == "-V" {
            options.version = true;
        } else if arg == "--require" {
            options.required = match args.next().as_deref().and_then(|value| value.to_str()) {
                Some("any") => Style::Any,
                Some("lf") => Style::Lf,
                Some("crlf") => Style::Crlf,
                _ => return Err("--require expects any, lf, or crlf.".into()),
            };
        } else if arg.to_string_lossy().starts_with('-') {
            return Err(
                "Unknown option. Use --help, or -- before a filename beginning with a dash.".into(),
            );
        } else {
            options.paths.push(arg);
        }
    }
    if options.paths.is_empty() && !options.help && !options.version {
        return Err("Provide at least one file. Use --help for usage.".into());
    }
    Ok(options)
}

fn quote(value: &str) -> String {
    let mut output = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                write!(&mut output, "\\u{:04x}", character as u32).unwrap();
            }
            _ => output.push(character),
        }
    }
    output.push('"');
    output
}

fn json_file(path: &str, stats: &Stats, issues: &[&str]) -> String {
    format!(
        "{{\"path\":{},\"bytes\":{},\"lf\":{},\"crlf\":{},\"bareCr\":{},\"missingFinalNewline\":{},\"issues\":[{}]}}",
        quote(path), stats.bytes, stats.lf, stats.crlf, stats.bare_cr,
        stats.missing_final_newline, issues.iter().map(|issue| quote(issue)).collect::<Vec<_>>().join(",")
    )
}

fn main() -> ExitCode {
    let options = match parse_args(env::args_os().skip(1)) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("newline-audit: {error}");
            return ExitCode::from(2);
        }
    };
    if options.help {
        print!("{HELP}");
        return ExitCode::SUCCESS;
    }
    if options.version {
        println!(env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    let mut status = 0;
    let mut files = Vec::new();
    let mut errors = Vec::new();
    for path in options.paths {
        let name = path.to_string_lossy();
        match File::open(&path).and_then(inspect) {
            Ok(stats) => {
                let issues = findings(&stats, options.required);
                if !issues.is_empty() && status == 0 {
                    status = 1;
                }
                if options.json {
                    files.push(json_file(&name, &stats, &issues));
                } else {
                    let label = if issues.is_empty() {
                        "clean".into()
                    } else {
                        issues.join(", ")
                    };
                    println!(
                        "{}: {} bytes; LF={} CRLF={} bare-CR={} — {}",
                        quote(&name),
                        stats.bytes,
                        stats.lf,
                        stats.crlf,
                        stats.bare_cr,
                        label
                    );
                }
            }
            Err(error) => {
                status = 2;
                if options.json {
                    errors.push(format!(
                        "{{\"path\":{},\"error\":{}}}",
                        quote(&name),
                        quote(&error.to_string())
                    ));
                } else {
                    eprintln!("{}: {}", quote(&name), quote(&error.to_string()));
                }
            }
        }
    }
    if options.json {
        println!(
            "{{\"ok\":{},\"files\":[{}],\"errors\":[{}]}}",
            status == 0,
            files.join(","),
            errors.join(",")
        );
    }
    ExitCode::from(status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_escapes_paths_and_control_characters() {
        assert_eq!(quote("a\n\r\t\"\\\0"), "\"a\\n\\r\\t\\\"\\\\\\u0000\"");
        assert_eq!(quote("café"), "\"café\"");
    }

    #[test]
    fn option_values_and_separator_are_not_reinterpreted_as_help() {
        assert!(parse_args(["--require", "--help"].into_iter().map(OsString::from)).is_err());
        let options = parse_args(["--", "--help"].into_iter().map(OsString::from)).unwrap();
        assert!(!options.help);
        assert_eq!(options.paths, vec![OsString::from("--help")]);
    }
}
