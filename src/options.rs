//! Command-line option parsing (subset of fzf v0.76.0 `src/options.go`).
//! Options that change matching/output semantics but are not ported yet are
//! rejected with an explicit error instead of being silently ignored.

use crate::options_table::{NO_ARG_OPTS, OPTIONAL_VALUE_OPTS, VALUE_OPTS};
use crate::pattern::{AlgoKind, CaseMode};
use crate::result::{parse_scheme, parse_tiebreak, Criterion};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExitOpt {
    Help,
    Version,
    Man,
    Bash,
    Zsh,
    Fish,
    Nushell,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub fuzzy: bool,
    pub algo: AlgoKind,
    pub extended: bool,
    pub case: CaseMode,
    pub normalize: bool,
    pub scheme: Option<String>,
    pub criteria: Vec<Criterion>,
    pub sort: bool,
    pub tac: bool,
    pub filter: Option<String>,
    pub print_query: bool,
    pub read0: bool,
    pub print0: bool,
    pub header_lines: i64,
    pub tail: Option<i64>,
    pub query: String,
    pub multi: bool,
    pub select1: bool,
    pub exit0: bool,
    pub disabled: bool,
    pub exit_opt: Option<ExitOpt>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            fuzzy: true,
            algo: AlgoKind::V2,
            extended: true,
            case: CaseMode::Smart,
            normalize: true,
            scheme: None,
            criteria: Vec::new(),
            sort: true,
            tac: false,
            filter: None,
            print_query: false,
            read0: false,
            print0: false,
            header_lines: 0,
            tail: None,
            query: String::new(),
            multi: false,
            select1: false,
            exit0: false,
            disabled: false,
            exit_opt: None,
        }
    }
}

fn unsupported(arg: &str) -> Result<Options, String> {
    Err(format!(
        "option {} is not supported by fzf-rs yet (see PARITY.md)",
        arg
    ))
}

pub fn parse(args: &[String]) -> Result<Options, String> {
    let mut opts = Options::default();
    let mut i: usize = 0;
    while i < args.len() {
        let raw = args[i].clone();
        let (arg, mut val): (String, Option<String>) = match raw.strip_prefix("--") {
            Some(rest) => match rest.find('=') {
                Some(pos) => {
                    let p = pos + 2;
                    (raw[..p].to_string(), Some(raw[p + 1..].to_string()))
                }
                None => (raw.clone(), None),
            },
            None => (raw.clone(), None),
        };

        macro_rules! next_string {
            ($msg:expr) => {{
                match val.take() {
                    Some(v) => v,
                    None => {
                        if i + 1 < args.len() {
                            i += 1;
                            args[i].clone()
                        } else {
                            return Err($msg.to_string());
                        }
                    }
                }
            }};
        }
        macro_rules! optional_next_string {
            () => {{
                match val.take() {
                    Some(v) => Some(v),
                    None => {
                        if i + 1 < args.len()
                            && !args[i + 1].starts_with('-')
                            && !args[i + 1].starts_with('+')
                        {
                            i += 1;
                            Some(args[i].clone())
                        } else {
                            None
                        }
                    }
                }
            }};
        }
        macro_rules! next_int {
            ($msg:expr) => {{
                let s = next_string!($msg);
                match s.parse::<i64>() {
                    Ok(n) => n,
                    Err(_) => return Err($msg.to_string()),
                }
            }};
        }
        macro_rules! set_exit {
            ($v:expr) => {{
                opts.exit_opt = Some($v);
            }};
        }

        let arg_s = arg.as_str();
        match arg_s {
            "--man" => set_exit!(ExitOpt::Man),
            "--bash" => set_exit!(ExitOpt::Bash),
            "--zsh" => set_exit!(ExitOpt::Zsh),
            "--fish" => set_exit!(ExitOpt::Fish),
            "--nushell" => set_exit!(ExitOpt::Nushell),
            "-h" | "--help" => set_exit!(ExitOpt::Help),
            "--version" => set_exit!(ExitOpt::Version),
            "--tmux" | "--popup" => {
                let _ = optional_next_string!();
            }
            "--no-tmux" | "--no-popup" | "--no-winpty" | "--no-force-tty-in" | "--force-tty-in" => {
            }
            "-x" | "--extended" => opts.extended = true,
            "-e" | "--exact" => opts.fuzzy = false,
            "--extended-exact" => {
                opts.fuzzy = false;
                opts.extended = true;
            }
            "+x" | "--no-extended" => opts.extended = false,
            "+e" | "--no-exact" => opts.fuzzy = true,
            "-i" | "--ignore-case" => opts.case = CaseMode::Ignore,
            "+i" | "--no-ignore-case" => opts.case = CaseMode::Respect,
            "--smart-case" => opts.case = CaseMode::Smart,
            "--literal" => opts.normalize = false,
            "--no-literal" => opts.normalize = true,
            "--algo" => {
                let s = next_string!("algorithm required (v1|v2)");
                opts.algo = match s.as_str() {
                    "v1" => AlgoKind::V1,
                    "v2" => AlgoKind::V2,
                    _ => return Err("invalid algorithm (expected: v1 or v2)".to_string()),
                };
            }
            "--scheme" => {
                let s = next_string!("scoring scheme required (default|path|history)");
                let (name, criteria) = parse_scheme(&s)?;
                opts.scheme = Some(name);
                opts.criteria = criteria;
            }
            "--tiebreak" => {
                let s = next_string!("sort criterion required");
                opts.criteria = parse_tiebreak(&s)?;
            }
            "-s" | "--sort" => {
                // optional numeric value; only its presence matters (sort enabled)
                match val.take() {
                    Some(v) => {
                        if v.parse::<i64>().is_err() {
                            return Err("invalid number: ".to_string() + &v);
                        }
                        opts.sort = true;
                    }
                    None => {
                        if i + 1 < args.len()
                            && args[i + 1]
                                .chars()
                                .next()
                                .map(|c| c.is_ascii_digit())
                                .unwrap_or(false)
                        {
                            i += 1;
                            if args[i].parse::<i64>().is_err() {
                                return Err("invalid number".to_string());
                            }
                        }
                        opts.sort = true;
                    }
                }
            }
            "+s" | "--no-sort" => opts.sort = false,
            "--tac" => opts.tac = true,
            "--no-tac" => opts.tac = false,
            "--tail" => {
                let n = next_int!("number of items to keep required");
                if n <= 0 {
                    return Err("number of items to keep must be a positive integer".to_string());
                }
                opts.tail = Some(n);
            }
            "-f" | "--filter" => {
                let q = next_string!("query string required");
                opts.filter = Some(q);
            }
            "-q" | "--query" => {
                let q = next_string!("query string required");
                opts.query = q;
            }
            "--print-query" => opts.print_query = true,
            "--no-print-query" => opts.print_query = false,
            "--read0" => opts.read0 = true,
            "--no-read0" => opts.read0 = false,
            "--print0" => opts.print0 = true,
            "--no-print0" => opts.print0 = false,
            "--header-lines" => {
                opts.header_lines = next_int!("number of header lines required");
            }
            "-1" | "--select-1" => opts.select1 = true,
            "+1" | "--no-select-1" => opts.select1 = false,
            "-0" | "--exit-0" => opts.exit0 = true,
            "+0" | "--no-exit-0" => opts.exit0 = false,
            "-m" | "--multi" => {
                opts.multi = true;
                if let Some(v) = val.take() {
                    if v.parse::<i64>().is_err() {
                        return Err("invalid number: ".to_string() + &v);
                    }
                } else if i + 1 < args.len()
                    && args[i + 1]
                        .chars()
                        .next()
                        .map(|c| c.is_ascii_digit())
                        .unwrap_or(false)
                {
                    i += 1;
                }
            }
            "+m" | "--no-multi" => opts.multi = false,
            "--disabled" | "--phony" => opts.disabled = true,
            "--enabled" | "--no-phony" => opts.disabled = false,
            "--sync" | "--no-sync" | "--async" => {}
            "--height" => {
                let _ = optional_next_string!();
            }
            "-n" | "--nth" | "--with-nth" | "--accept-nth" | "-d" | "--delimiter" | "--ansi"
            | "--id-nth" | "--freeze-left" | "--freeze-right" | "--listen" | "--bind"
            | "--walker" | "--walker-root" | "--walker-skip" => {
                // Consume the value first so the diagnostic is about the option itself.
                let _ = next_string!("value required");
                return unsupported(arg_s);
            }
            "--" => {}
            _ => {
                // Short options with an attached value: -qFOO, -fFOO, -dSTR, -n1, -s, -m2
                let mut handled = false;
                if arg_s.starts_with('-') && !arg_s.starts_with("--") && arg_s.len() > 2 {
                    let prefix = &arg_s[..2];
                    let rest = &arg_s[2..];
                    match prefix {
                        "-q" => {
                            opts.query = rest.to_string();
                            handled = true;
                        }
                        "-f" => {
                            opts.filter = Some(rest.to_string());
                            handled = true;
                        }
                        "-s" => {
                            opts.sort = true;
                            handled = true;
                        }
                        "-m" => {
                            if rest.parse::<i64>().is_err() {
                                return Err("invalid number: ".to_string() + rest);
                            }
                            opts.multi = true;
                            handled = true;
                        }
                        "-d" | "-n" => {
                            return unsupported(prefix);
                        }
                        _ => {}
                    }
                }
                if !handled {
                    if NO_ARG_OPTS.contains(&arg_s) {
                        // Accepted visual/no-op option in this port.
                    } else if VALUE_OPTS.contains(&arg_s) {
                        let _ = next_string!("value required");
                    } else if OPTIONAL_VALUE_OPTS.contains(&arg_s) {
                        let _ = optional_next_string!();
                    } else {
                        return Err(format!("unknown option: {}", arg));
                    }
                }
            }
        }

        if let Some(v) = val {
            return Err(format!("unexpected value for {}: {}", arg, v));
        }
        i += 1;
    }

    if opts.header_lines < 0 {
        return Err("header lines must be a non-negative integer".to_string());
    }
    Ok(opts)
}

/// Finalize scheme/criteria like upstream `ParseOptions`.
pub fn finalize(mut opts: Options, stdin_is_tty: bool) -> Options {
    if opts.scheme.is_none() {
        let scheme = if opts.criteria.is_empty() && stdin_is_tty {
            "path"
        } else {
            "default"
        };
        opts.scheme = Some(scheme.to_string());
        if opts.criteria.is_empty() {
            if let Ok((name, criteria)) = parse_scheme(scheme) {
                opts.scheme = Some(name);
                opts.criteria = criteria;
            }
        }
    }
    opts
}
