# newline-audit

Tiny endings, tidy files. A read-only Rust CLI that counts LF, CRLF, and bare CR
endings in named files. Catch mixed endings and missing final newlines before
they sneak into a commit. No crates or network access needed to build.

## Build and run

Install a stable Rust toolchain, then:

```sh
git clone https://github.com/hdhw/newline-audit.git
cd newline-audit
cargo install --path . --locked
newline-audit README.md Cargo.toml
```

Or use `cargo run -- FILE...` from the checkout.

```sh
# Accept homogeneous LF or CRLF, flag mixed/bare CR/missing final newline.
newline-audit src/main.rs README.md

# Enforce LF for a CI check.
newline-audit --require lf src/main.rs src/lib.rs

# Machine-readable report with separate files and errors arrays.
newline-audit --json --require crlf notes.txt

# Read an option-shaped filename.
newline-audit -- --help
```

Example output for a file containing `a\r\nb\n`:

```text
"mixed.txt": 5 bytes; LF=1 CRLF=1 bare-CR=0 — mixed-endings
```

Quote filenames containing spaces. Supply filenames explicitly; wildcard expansion
depends on your shell. Directories are not scanned recursively.

## Rules and exit codes

| Option | Meaning |
| --- | --- |
| `--require any` | Accept homogeneous LF or CRLF; default |
| `--require lf` | Also flag any CRLF endings |
| `--require crlf` | Also flag any LF endings |
| `--json` | Emit one JSON report for all selected files |
| `-h`, `--help` | Show usage |
| `-V`, `--version` | Show version |
| `--` | Remaining arguments are file paths |

Exit `0` means every file is clean; `1` means at least one finding; `2` means an
argument or file-read error. Read errors take priority over findings, and other
selected files are still inspected. Usage errors go to stderr even with `--json`.

Empty files are clean. CRLF counts as one ending and does not add to the LF count.
A final bare CR counts as a final ending but is still a `bare-cr` finding.
Nonempty files ending in another byte receive `missing-final-newline`. Mixed
means more than one of LF, CRLF, and bare CR occurs.

JSON includes `ok`, `files`, and `errors`. Each file has `path`, byte counts,
`missingFinalNewline`, and an `issues` array. Issue names are `mixed-endings`,
`bare-cr`, `missing-final-newline`, `unexpected-lf`, and `unexpected-crlf`.
Text and JSON reports quote filenames and escape control characters.

## Limits

- Byte-oriented: counts ASCII CR/LF, including in binary or UTF-16 files. It does
  not detect encoding, normalize content, or interpret Unicode line separators.
- Reads named files only; symbolic links follow the operating system's normal
  file-open behavior. File content never appears in reports.
- A concurrent writer can change content while it is being read. Use stable
  files for reliable results.
- Streaming uses an 8 KiB read buffer. JSON retains one short report per input.
  Non-Unicode filenames use a lossy display representation.

## Development

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Tests cover read boundaries, interrupted reads, errors, empty/non-UTF-8 files,
style requirements, JSON escaping, and the actual CLI. CI runs stable Rust on
Linux and Windows. MIT licensed.
