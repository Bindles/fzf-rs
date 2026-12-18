//! Differential tests against the Go fzf v0.76.0 oracle.
//! Skipped unless `ORACLE_BIN` points at the Go binary (see scripts/fetch-oracle.sh).
//! The wide matrix lives in `tests/fixtures/parity_check.py`; this file keeps a
//! compact in-Rust smoke matrix so `cargo test` alone catches drift.

use std::io::Write;
use std::process::{Command, Stdio};

fn oracle() -> Option<String> {
    std::env::var("ORACLE_BIN").ok().filter(|s| !s.is_empty())
}

fn run(bin: &str, args: &[&str], input: &[u8]) -> (Option<i32>, Vec<u8>, Vec<u8>) {
    let mut child = Command::new(bin)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn {}: {}", bin, e));
    child.stdin.as_mut().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code(), out.stdout, out.stderr)
}

fn corpus() -> Vec<u8> {
    let lines = [
        "src/main.rs",
        "src/lib.rs",
        "src/algo/algo.go",
        "README.md",
        "docs/SPEC.md",
        "foo",
        "foo bar",
        "bar foo",
        "FooBar",
        "fooBar",
        "foo_bar",
        "fuzzy-finder",
        "fuzzyfinder",
        "café",
        "日本語",
        "a_b_c",
        "  foo  ",
        "",
        "zzz",
        "the quick brown fox jumps over the lazy dog",
        "camelCaseWord",
        "snake_case_word",
        "kebab-case-word",
    ];
    (lines.join("\n") + "\n").into_bytes()
}

const OPTION_SETS: &[&[&str]] = &[
    &[],
    &["--algo=v1"],
    &["-e"],
    &["+x"],
    &["-i"],
    &["+i"],
    &["--literal"],
    &["--scheme=path"],
    &["--scheme=history"],
    &["--tiebreak=begin"],
    &["--tiebreak=end"],
    &["--tiebreak=chunk"],
    &["--tiebreak=pathname"],
    &["--tiebreak=index"],
    &["--no-sort"],
    &["--tac"],
    &["--tac", "--no-sort"],
    &["--header-lines=2"],
    &["--tail=12"],
    &["--print-query"],
    &["--print0"],
];

const QUERIES: &[&str] = &[
    "",
    "a",
    "ab",
    "foo",
    "fb",
    "ff",
    "Foo",
    "FOO",
    "foo bar",
    "bar foo",
    "foo | bar",
    "!foo",
    "!^foo",
    "^foo",
    "foo$",
    "^foo$",
    "'foo",
    "'foo'",
    "!foo bar",
    "a\\ b",
    "rs$",
    "'src",
    "main",
    "camel",
    "CCW",
    "é",
    "cafe",
    "über",
    "日本",
    "aaa",
    "zzz",
];

#[test]
fn oracle_smoke_matrix() {
    let Some(oracle_bin) = oracle() else {
        eprintln!("ORACLE_BIN not set; skipping oracle smoke matrix");
        return;
    };
    let rust_bin = env!("CARGO_BIN_EXE_fzf");
    let input = corpus();
    let mut failures = 0usize;
    for opts in OPTION_SETS {
        for q in QUERIES {
            let filter = format!("--filter={}", q);
            let mut args: Vec<&str> = opts.to_vec();
            args.push(&filter);
            let a = run(rust_bin, &args, &input);
            let b = run(&oracle_bin, &args, &input);
            if a != b {
                failures += 1;
                if failures <= 10 {
                    eprintln!(
                        "mismatch opts={:?} query={:?}: rust rc={:?} len={} / oracle rc={:?} len={}",
                        opts,
                        q,
                        a.0,
                        a.1.len(),
                        b.0,
                        b.1.len()
                    );
                }
            }
        }
    }
    assert_eq!(failures, 0, "{} oracle mismatches", failures);
}
