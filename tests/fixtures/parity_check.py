#!/usr/bin/env python3
"""Differential parity check: fzf-rs vs Go fzf v0.76.0.

Usage: python parity_check.py <rust-fzf> <oracle-fzf> [work-dir]
Runs the same (options, query, input) cases through both binaries and
compares exit code, stdout bytes and stderr bytes.
"""
import os
import shutil
import subprocess
import sys

RUST = sys.argv[1]
ORACLE = sys.argv[2]
WORK = sys.argv[3] if len(sys.argv) > 3 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "work")
os.makedirs(WORK, exist_ok=True)

CORPUS = [
    "src/main.rs",
    "src/lib.rs",
    "src/algo/algo.go",
    "src/pattern.go",
    "Cargo.toml",
    "Cargo.lock",
    "README.md",
    "docs/SPEC.md",
    "docs/CONVENTIONS.md",
    "tests/cli_parity.rs",
    "tests/parity_oracle.rs",
    "assets/help.txt",
    "foo",
    "bar",
    "foo bar",
    "bar foo",
    "foobar",
    "foo_bar",
    "foo-bar",
    "foo.bar",
    "FooBar",
    "fooBar",
    "FOOBAR",
    "foo123",
    "123foo",
    "a_b_c",
    "abc",
    "aabbcc",
    "xfoox",
    "  foo",
    "foo  ",
    "  foo bar  ",
    "",
    " ",
    "  ",
    "\tfoo\tbar\t",
    "src/main.rs:12:fn main() {}",
    "/usr/local/bin/fzf",
    "C:\\Users\\demo\\file.txt",
    "alpha beta gamma delta",
    "the quick brown fox jumps over the lazy dog",
    "The Quick Brown Fox",
    "THE QUICK BROWN FOX",
    "fuzzy finder",
    "fuzzyfinder",
    "fuzzy-finder",
    "out-of-bound",
    "foob",
    "foo-bar-baz",
    "foooooo",
    "f_o_o",
    "barfoo",
    "bar foo baz",
    "fb",
    "ff",
    "fzf",
    "z",
    "zz",
    "a",
    "ab",
    "abc abc abc",
    "abcabc",
    "xabcx",
    "xxabc",
    "ab c",
    "a b c",
    "über",
    "uber",
    "Über",
    "UBER",
    "café",
    "cafe",
    "naïve",
    "résumé",
    "straße",
    "日本語",
    "中文测试",
    "ＡＢＣ",
    "ａｂｃ",
    "Ｆｏｏ",
    "１２３",
    "aébc",
    "Ångström",
    "angstrom",
    "İstanbul",
    "istanbul",
    "A_B_C",
    "AbCdEf",
    "camelCaseWord",
    "snake_case_word",
    "kebab-case-word",
    "SCREAMING_SNAKE",
    "dot.separated.name",
    "path/to/SomeFile.rs",
    "path/to/other_file.rs",
    "path/To/AnotherFile.txt",
    "readme",
    "read_me",
    "read-me",
    "README",
    "ReadMe",
    "a" * 120,
    "ab" * 60,
    ("foo bar " * 15).strip(),
    "tab\tseparated\tvalues",
    "colon:separated:values",
    "semi;colon;values",
    "pipe|separated|values",
    "comma,separated,values",
    "slash/separated/values",
    "x",
    "xy",
    "xyz",
    "x y z",
    "foo foo foo",
    "Foo foo FOO",
    "golang",
    "rust",
    "rust-rs",
    "rust_rs",
    "RustRs",
    "rUsT",
    "mkcert",
    "Mkcert",
    "MK cert",
    "cert",
    "certificate",
    "local cert",
    "--flag",
    "-x",
    "--filter=abc",
    "a=b=c",
    "key:value",
    "key = value",
    "one two three four five",
    "five four three two one",
    "abcde",
    "edcba",
]
INPUT = ("\n".join(CORPUS) + "\n").encode("utf-8")
NUL_INPUT = ("\0".join(CORPUS) + "\0").encode("utf-8")

OPTION_SETS = [
    [],
    ["--algo=v1"],
    ["-e"],
    ["+x"],
    ["-e", "+x"],
    ["-i"],
    ["+i"],
    ["-e", "-i"],
    ["--literal"],
    ["--literal", "-i"],
    ["--scheme=default"],
    ["--scheme=path"],
    ["--scheme=history"],
    ["--scheme=path", "--algo=v1"],
    ["--tiebreak=index"],
    ["--tiebreak=length,index"],
    ["--tiebreak=begin"],
    ["--tiebreak=end"],
    ["--tiebreak=chunk"],
    ["--tiebreak=pathname"],
    ["--tiebreak=chunk,length"],
    ["--tiebreak=begin,length"],
    ["--tiebreak=end,begin"],
    ["--tiebreak=pathname,length"],
    ["--tiebreak=index", "--algo=v1"],
    ["+s"],
    ["--no-sort"],
    ["--tac"],
    ["--tac", "--no-sort"],
    ["--tac", "--tiebreak=length"],
    ["--header-lines=3"],
    ["--header-lines=3", "--tac"],
    ["--tail=40"],
    ["--print-query"],
    ["--print0"],
    ["--print-query", "--print0"],
]

QUERIES = [
    "",
    "a",
    "ab",
    "abc",
    "foo",
    "fb",
    "ff",
    "fzf",
    "Foo",
    "FOO",
    "fOo",
    "ob",
    "oob",
    "foo bar",
    "bar foo",
    "foo | bar",
    "foo | bar | baz",
    "foo | bar baz",
    "!foo",
    "!foo bar",
    "!^foo",
    "!foo$",
    "!^foo$",
    "^foo",
    "foo$",
    "^foo$",
    "'foo",
    "'foo'",
    "''foo''",
    "'foo bar",
    "'foo' bar",
    "!foo'",
    "!'foo",
    "!^foo$",
    "^$",
    "!",
    "! foo",
    "$",
    "^",
    "'",
    "|",
    "a | b | c",
    "foo!",
    "foo 'bar'",
    "a\\ b",
    "foo\\ bar",
    "  foo  ",
    "foo  bar",
    "rs$",
    ".rs$",
    "^src",
    "'src",
    "'^main",
    "main",
    "MAIN",
    "Main",
    "camel",
    "CCW",
    "ccw",
    "é",
    "É",
    "uber",
    "über",
    "Über",
    "UBER",
    "cafe",
    "café",
    "日本",
    "ＡＢＣ",
    "abcＡＢＣ",
    "123",
    "foo123",
    "a_b",
    "a-b",
    "ab c",
    "x y",
    "xy",
    "xyz",
    "the fox",
    "tqbf",
    "TQBF",
    "rust",
    "Rust",
    "RUST",
    "mkcert",
    "cert",
    "flag",
    "--filter",
    "a=b",
    "key:value",
    "a b c d e",
    "one five",
    "of",
    "zzz",
    "q",
    "~",
    "\\",
    "a\\",
]


FUZZ_VOCAB = [
    "foo", "bar", "baz", "Foo", "BAR", "fOo", "abc", "aBc", "XYZ", "x", "y", "z",
    "src", "main", "lib", "rs", "go", "md", "txt", "/", "\\", ".", "-", "_", ":", ",",
    "café", "naïve", "über", "日本", "ＡＢ", "1", "23", "007", " ", "  ", "	",
    "ff", "aaa", "abab", "zz", "e", "é", "É", "ss", "ß",
]
FUZZ_QUERIES = [
    "{w}", "{w}{w2}", "{c}{c2}", "^{w}", "{w}$", "'{w}", "'{w}'", "!{w}", "!^{w}",
    "{w} | {w2}", "{w} {w2}", "!{w} {w2}", "{c}{c2}{c3}", "^{w}{c}$", "!{w}$",
    "'{c}", "a{w}", "{w}$ {w2}", "x | {w}", "!a{w}",
]
FUZZ_OPTS = [
    [], ["--algo=v1"], ["-e"], ["+x"], ["-i"], ["+i"], ["--literal"], ["--algo=v1", "-i"],
    ["--scheme=path"], ["--scheme=history"], ["--tiebreak=index"], ["--tiebreak=length"],
    ["--tiebreak=begin"], ["--tiebreak=end"], ["--tiebreak=chunk"], ["--tiebreak=pathname"],
    ["--tiebreak=begin,length"], ["--tiebreak=chunk,pathname"], ["--no-sort"], ["--tac"],
    ["--tac", "--no-sort"], ["-e", "+x"], ["--algo=v1", "--scheme=path"], ["--tac", "--algo=v1"],
    ["--tiebreak=index", "--algo=v1"], ["--literal", "+i"],
]


def fuzz_section():
    import random

    rnd = random.Random(20261217)
    cases = 0
    fails = 0
    lines = []
    for i in range(400):
        n = rnd.choice([1, 1, 2, 2, 3, 3, 4, 5, 6])
        parts = []
        for _ in range(n):
            parts.append(rnd.choice(FUZZ_VOCAB))
            if rnd.random() < 0.4:
                parts.append(rnd.choice(["/", "-", "_", ".", " ", ":", ""]))
        line = "".join(parts)
        if rnd.random() < 0.1:
            line = " " * rnd.randint(1, 3) + line
        if rnd.random() < 0.1:
            line = line + " " * rnd.randint(1, 3)
        lines.append(line)
    # Long lines: exercise the upstream V1 fallback (N*M > 102400) and repeated chars.
    lines.append(("ab" * 700) + "xyz")
    lines.append("a" * 3000)
    lines.append((("foo bar baz " * 80)).strip())
    lines.append(("zz" + "a" * 40) * 25)
    fuzz_input = ("\n".join(lines) + "\n").encode("utf-8")
    for i in range(350):
        opts = rnd.choice(FUZZ_OPTS)
        tmpl = rnd.choice(FUZZ_QUERIES)
        w = rnd.choice(FUZZ_VOCAB)
        w2 = rnd.choice(FUZZ_VOCAB)
        c = rnd.choice("abcXYZfz/.-_ ")
        c2 = rnd.choice("abcxyz019")
        c3 = rnd.choice("aAzZfF")
        query = tmpl.format(w=w.strip() or "a", w2=w2.strip() or "b", c=c.strip() or "/", c2=c2, c3=c3)
        cases += 1
        rc_a, out_a, err_a = run(RUST, opts, query, fuzz_input)
        rc_b, out_b, err_b = run(ORACLE, opts, query, fuzz_input)
        if (rc_a, out_a, err_a) != (rc_b, out_b, err_b):
            fails += 1
            if fails <= 15:
                print("FUZZ MISMATCH opts=%s query=%r" % (" ".join(opts), query))
                la = out_a.split(b"\n")
                lb = out_b.split(b"\n")
                for i2 in range(max(len(la), len(lb))):
                    x = la[i2] if i2 < len(la) else None
                    y = lb[i2] if i2 < len(lb) else None
                    if x != y:
                        print("  first diff at line %d: rust=%r oracle=%r" % (i2, x, y))
                        break
    # Long-pattern and long-text cases with a fixed pattern length sweep.
    long_input = ("\n".join(lines[-(4):]) + "\n").encode("utf-8")
    for plen in (1, 2, 5, 10, 20, 50, 100, 130):
        for ch in ("a", "ab", "z", "abz", "foo "):
            q = (ch * 40)[:plen]
            for opts in ([], ["--algo=v1"], ["--tiebreak=chunk"], ["--tiebreak=end"]):
                cases += 1
                rc_a, out_a, err_a = run(RUST, opts, q, long_input)
                rc_b, out_b, err_b = run(ORACLE, opts, q, long_input)
                if (rc_a, out_a, err_a) != (rc_b, out_b, err_b):
                    fails += 1
                    if fails <= 15:
                        print("LONG MISMATCH opts=%s plen=%d ch=%r" % (" ".join(opts), plen, ch))
                        print("  rust rc=%d out=%r" % (rc_a, out_a[:80]))
                        print("  oracle rc=%d out=%r" % (rc_b, out_b[:80]))
    return cases, fails


def run(binary, opts, query, data):
    args = [binary] + opts + ["--filter=" + query]
    p = subprocess.run(args, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    return p.returncode, p.stdout, p.stderr


def main():
    cases = 0
    fails = 0
    for opts in OPTION_SETS:
        for q in QUERIES:
            cases += 1
            rc_a, out_a, err_a = run(RUST, opts, q, INPUT)
            rc_b, out_b, err_b = run(ORACLE, opts, q, INPUT)
            if (rc_a, out_a, err_a) != (rc_b, out_b, err_b):
                fails += 1
                if fails <= 25:
                    print("MISMATCH opts=%s query=%r" % (" ".join(opts), q))
                    print("  rust  : rc=%d lines=%d" % (rc_a, out_a.count(b"\n")))
                    print("  oracle: rc=%d lines=%d" % (rc_b, out_b.count(b"\n")))
                    la = out_a.split(b"\n")
                    lb = out_b.split(b"\n")
                    for i in range(max(len(la), len(lb))):
                        x = la[i] if i < len(la) else None
                        y = lb[i] if i < len(lb) else None
                        if x != y:
                            print("  first diff at line %d: rust=%r oracle=%r" % (i, x, y))
                            break
                    if err_a != err_b:
                        print("  stderr rust=%r oracle=%r" % (err_a[:120], err_b[:120]))
    # NUL-delimited checks
    for opts in (["--read0"], ["--read0", "--print0"], ["--read0", "--tac"], ["--read0", "--algo=v1"]):
        for q in ("", "foo", "a", "!bar"):
            cases += 1
            rc_a, out_a, err_a = run(RUST, opts, q, NUL_INPUT)
            rc_b, out_b, err_b = run(ORACLE, opts, q, NUL_INPUT)
            if (rc_a, out_a, err_a) != (rc_b, out_b, err_b):
                fails += 1
                print("MISMATCH nul opts=%s query=%r" % (" ".join(opts), q))
                print("  rust  : rc=%d %r" % (rc_a, out_a[:120]))
                print("  oracle: rc=%d %r" % (rc_b, out_b[:120]))
    # CLI error and informational checks
    cli_cases = [
        (["--bogus"], b""),
        (["--filter"], b""),
        (["--algo=bad"], b""),
        (["--scheme=bad"], b""),
        (["--tiebreak=bad"], b""),
        (["--tiebreak=index,length"], b""),
        (["--help"], b""),
        (["-h"], b""),
        (["--bash"], b""),
        (["--zsh"], b""),
        (["--fish"], b""),
        (["--nushell"], b""),
        (["--man"], b""),
    ]
    for args, data in cli_cases:
        if args == ["--man"] and shutil.which("man"):
            # The Go binary renders the man page through the system man command.
            # The embedded asset is covered by cargo test; skip this host-dependent case.
            continue
        cases += 1
        a = subprocess.run([RUST] + args, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        b = subprocess.run([ORACLE] + args, input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if args in (["--bash"], ["--zsh"], ["--fish"], ["--nushell"], ["--man"]):
            # Git checkouts on Windows can embed CRLF in the Go oracle assets;
            # the Rust binary embeds the LF copy of the same files.
            same = (
                a.returncode == b.returncode
                and a.stdout.replace(b"\r\n", b"\n") == b.stdout.replace(b"\r\n", b"\n")
                and a.stderr.replace(b"\r\n", b"\n") == b.stderr.replace(b"\r\n", b"\n")
            )
        else:
            same = (a.returncode, a.stdout, a.stderr) == (b.returncode, b.stdout, b.stderr)
        if not same:
            fails += 1
            print("MISMATCH cli args=%r" % (args,))
            print("  rust  : rc=%d out=%d err=%r" % (a.returncode, len(a.stdout), a.stderr[:160]))
            print("  oracle: rc=%d out=%d err=%r" % (b.returncode, len(b.stdout), b.stderr[:160]))
    fz_cases, fz_fails = fuzz_section()
    cases += fz_cases
    fails += fz_fails
    print("cases: %d, failures: %d" % (cases, fails))
    print("RESULT: ALL PASS" if fails == 0 else "RESULT: FAILURES")
    return 0 if fails == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
