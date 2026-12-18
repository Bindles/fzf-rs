//! Golden tests for `--filter` mode. Outputs were captured from the Go fzf
//! v0.76.0 binary (see tests/fixtures/README.md).

use std::io::Write;
use std::process::{Command, Stdio};

const CORPUS: &[u8] = include_bytes!("fixtures/corpus.txt");

const CASES: &[(&str, &[&str], &str)] = &[
    ("basic", &[], "foo"),
    ("basic_default_sort", &[], "ab"),
    ("algo_v1", &["--algo=v1"], "fb"),
    ("exact", &["-e"], "foo"),
    ("exact_noextended", &["-e", "+x"], "foo"),
    ("extended_or", &[], "foo | bar"),
    ("extended_and", &[], "foo bar"),
    ("inverse", &[], "!foo"),
    ("prefix_suffix", &[], "^foo$"),
    ("boundary_exact", &[], "'foo'"),
    ("equal", &[], "^foo$"),
    ("smart_case", &[], "Foo"),
    ("ignore_case", &["-i"], "FOO"),
    ("respect_case", &["+i"], "foo"),
    ("literal", &["--literal"], "cafe"),
    ("tiebreak_begin", &["--tiebreak=begin"], "a"),
    ("tiebreak_end", &["--tiebreak=end"], "a"),
    ("tiebreak_chunk", &["--tiebreak=chunk"], "ab"),
    ("tiebreak_pathname", &["--tiebreak=pathname"], "rs"),
    ("tiebreak_index", &["--tiebreak=index"], "a"),
    ("scheme_path", &["--scheme=path"], "rs"),
    ("scheme_history", &["--scheme=history"], "foo"),
    ("tac", &["--tac"], "foo"),
    ("nosort", &["--no-sort"], "foo"),
    ("nosort_tac", &["--no-sort", "--tac"], "foo"),
    ("print_query", &["--print-query"], "zzz"),
    ("print0", &["--print0"], "foo"),
    ("empty_query", &[], ""),
    ("header_lines", &["--header-lines=2"], "foo"),
    ("tail", &["--tail=10"], "foo"),
    ("no_match", &[], "qqqq"),
];

fn golden(name: &str, ext: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/fixtures/golden/{}.{}",
        env!("CARGO_MANIFEST_DIR"),
        name,
        ext
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("cannot read {}: {}", path, e))
}

#[test]
fn filter_golden_cases() {
    for (name, opts, query) in CASES {
        let filter_arg = format!("--filter={}", query);
        let mut child = Command::new(env!("CARGO_BIN_EXE_fzf"))
            .args(opts.iter().copied())
            .arg(filter_arg)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn fzf");
        child
            .stdin
            .as_mut()
            .unwrap()
            .write_all(CORPUS)
            .expect("write stdin");
        let out = child.wait_with_output().expect("wait fzf");
        let want_out = golden(name, "out");
        let want_code: i32 = String::from_utf8(golden(name, "code"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert_eq!(out.status.code(), Some(want_code), "exit code for {}", name);
        let got_stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
        let want_stdout = String::from_utf8_lossy(&want_out).replace("\r\n", "\n");
        assert_eq!(got_stdout, want_stdout, "stdout for {}", name);
        assert!(
            out.stderr.is_empty(),
            "stderr for {}: {:?}",
            name,
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn help_and_shell_scripts_are_embedded_verbatim() {
    for (flag, asset) in [
        ("--help", include_str!("../assets/help.txt")),
        ("-h", include_str!("../assets/help.txt")),
        ("--bash", include_str!("../assets/bash.txt")),
        ("--zsh", include_str!("../assets/zsh.txt")),
        ("--fish", include_str!("../assets/fish.txt")),
        ("--nushell", include_str!("../assets/nushell.txt")),
        ("--man", include_str!("../assets/fzf.1")),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_fzf"))
            .arg(flag)
            .stdin(Stdio::null())
            .output()
            .expect("run fzf");
        assert_eq!(out.status.code(), Some(0), "{} exit", flag);
        assert_eq!(out.stdout, asset.as_bytes(), "{} output", flag);
    }
}

#[test]
fn cli_error_messages_and_codes() {
    for (args, want_err) in [
        (vec!["--bogus"], "unknown option: --bogus"),
        (vec!["--filter"], "query string required"),
        (vec!["--algo=bad"], "invalid algorithm (expected: v1 or v2)"),
        (
            vec!["--scheme=bad"],
            "invalid scoring scheme: bad (expected: default|path|history)",
        ),
        (vec!["--tiebreak=bad"], "invalid sort criterion: bad"),
        (
            vec!["--tiebreak=index,length"],
            "index should be the last criterion",
        ),
    ] {
        let out = Command::new(env!("CARGO_BIN_EXE_fzf"))
            .args(&args)
            .stdin(Stdio::null())
            .output()
            .expect("run fzf");
        assert_eq!(out.status.code(), Some(2), "exit for {:?}", args);
        assert_eq!(
            String::from_utf8_lossy(&out.stderr).trim_end(),
            want_err,
            "stderr for {:?}",
            args
        );
        assert!(out.stdout.is_empty(), "stdout for {:?}", args);
    }
}

#[test]
fn read0_and_print0() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fzf"))
        .args(["--read0", "--print0", "--filter=foo"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"foo\0bar\0foobar\0")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(out.stdout, b"foo\0foobar\0");
}

#[test]
fn version_reports_port_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_fzf"))
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.starts_with("0.76.0"), "version output: {}", text);
}
