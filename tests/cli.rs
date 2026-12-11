use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("newline-audit-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_newline-audit"));
        command.current_dir(&self.0);
        command
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn cli_distinguishes_clean_findings_and_read_errors_and_preserves_bytes() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("clean.txt"), b"ok\r\n").unwrap();
    fs::write(fixture.0.join("mixed.txt"), b"a\r\nb\n").unwrap();
    assert_eq!(
        fixture.command().arg("clean.txt").status().unwrap().code(),
        Some(0)
    );
    assert_eq!(
        fixture.command().arg("mixed.txt").status().unwrap().code(),
        Some(1)
    );
    let result = fixture
        .command()
        .args(["--json", "missing", "mixed.txt"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    let output = String::from_utf8(result.stdout).unwrap();
    assert!(output.contains("\"ok\":false"));
    assert!(output.contains("\"path\":\"mixed.txt\""));
    assert!(output.contains("\"path\":\"missing\""));
    assert!(output.contains("mixed-endings"));
    assert_eq!(fs::read(fixture.0.join("mixed.txt")).unwrap(), b"a\r\nb\n");
}

#[test]
fn style_requirement_and_empty_file_work_through_json_cli() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("lf"), b"ok\n").unwrap();
    fs::write(fixture.0.join("empty"), b"").unwrap();
    let result = fixture
        .command()
        .args(["--json", "--require", "crlf", "lf"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8(result.stdout)
        .unwrap()
        .contains("unexpected-lf"));
    assert_eq!(
        fixture
            .command()
            .args(["--require", "crlf", "empty"])
            .status()
            .unwrap()
            .code(),
        Some(0)
    );
}

#[test]
fn separator_accepts_option_shaped_filenames() {
    let fixture = Fixture::new();
    fs::write(fixture.0.join("--help"), b"ok\n").unwrap();
    let result = fixture
        .command()
        .args(["--json", "--", "--help"])
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert!(String::from_utf8(result.stdout)
        .unwrap()
        .contains("\"path\":\"--help\""));
}

#[test]
fn invalid_arguments_return_two_and_help_needs_no_files() {
    let fixture = Fixture::new();
    for args in [
        vec![],
        vec!["--require"],
        vec!["--require", "random"],
        vec!["--unknown"],
    ] {
        assert_eq!(
            fixture.command().args(args).output().unwrap().status.code(),
            Some(2)
        );
    }
    let result = fixture.command().arg("--help").output().unwrap();
    assert_eq!(result.status.code(), Some(0));
    assert!(String::from_utf8(result.stdout).unwrap().contains("Usage:"));
}
