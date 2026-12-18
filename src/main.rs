use fzf_rs::algo::Config;
use fzf_rs::engine::{apply_tail, run_filter, split_items, write_item, Item, Matcher};
use fzf_rs::options::{self, ExitOpt, Options};
use std::io::{IsTerminal, Read, Write};

const HELP: &str = include_str!("../assets/help.txt");
const MAN: &str = include_str!("../assets/fzf.1");
const BASH: &str = include_str!("../assets/bash.txt");
const ZSH: &str = include_str!("../assets/zsh.txt");
const FISH: &str = include_str!("../assets/fish.txt");
const NUSHELL: &str = include_str!("../assets/nushell.txt");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(run(&args));
}

fn print_and_exit(text: &str) -> i32 {
    let mut out = std::io::stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
    0
}

fn read_input() -> Result<Vec<u8>, String> {
    let mut buf = Vec::new();
    std::io::stdin()
        .read_to_end(&mut buf)
        .map_err(|e| format!("failed to read input: {}", e))?;
    Ok(buf)
}

fn exit_early_filter(matcher: &Matcher, items: &[Item], query: &str, select1_out: bool) -> i32 {
    let order = matcher.evaluate(query, items);
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let print0 = matcher.opts.print0;
    if matcher.opts.print_query {
        let _ = write_item(&mut out, query.as_bytes(), print0);
    }
    let mut printed = false;
    if select1_out {
        if let Some(&idx) = order.first() {
            let _ = write_item(&mut out, &items[idx].orig, print0);
            printed = true;
        }
    }
    let _ = out.flush();
    if printed {
        0
    } else {
        1
    }
}

fn run(args: &[String]) -> i32 {
    let parsed = match options::parse(args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{}", e);
            return 2;
        }
    };
    if let Some(exit) = parsed.exit_opt {
        return match exit {
            ExitOpt::Help => print_and_exit(HELP),
            ExitOpt::Version => {
                println!("0.76.0 (rust)");
                0
            }
            ExitOpt::Man => print_and_exit(MAN),
            ExitOpt::Bash => print_and_exit(BASH),
            ExitOpt::Zsh => print_and_exit(ZSH),
            ExitOpt::Fish => print_and_exit(FISH),
            ExitOpt::Nushell => print_and_exit(NUSHELL),
        };
    }

    let stdin_is_tty = std::io::stdin().is_terminal();
    let opts: Options = options::finalize(parsed, stdin_is_tty);
    let scheme = opts.scheme.clone().unwrap_or_else(|| "default".to_string());
    let cfg = match Config::for_scheme(&scheme) {
        Some(c) => c,
        None => {
            eprintln!(
                "invalid scoring scheme: {} (expected: default|path|history)",
                scheme
            );
            return 2;
        }
    };

    let is_filter = opts.filter.is_some();
    if stdin_is_tty && !is_filter {
        if opts.select1 || opts.exit0 {
            // Nothing to select from an empty list.
            if opts.print_query {
                println!("{}", opts.query);
            }
            return 1;
        }
        eprintln!("fzf-rs: interactive mode needs input on stdin, or use --filter (file walker is not ported yet)");
        return 2;
    }

    let buf = match read_input() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{}", e);
            return 2;
        }
    };
    let items = apply_tail(split_items(&buf, opts.read0), opts.tail);
    let matcher = Matcher::new(opts, cfg);

    if let Some(query) = matcher.opts.filter.clone() {
        return run_filter(&matcher, &query, &items);
    }

    let initial_query = matcher.opts.query.clone();
    if matcher.opts.select1 || matcher.opts.exit0 {
        let results = matcher.evaluate(&initial_query, &items);
        if matcher.opts.select1 && results.len() == 1 {
            return exit_early_filter(&matcher, &items, &initial_query, true);
        }
        if matcher.opts.exit0 && results.is_empty() && !matcher.opts.select1 {
            // print query (if requested), no result, exit 1
            if matcher.opts.print_query {
                println!("{}", initial_query);
            }
            return 1;
        }
    }
    match fzf_rs::tui::run_interactive(&matcher, &items, initial_query) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{}", e);
            2
        }
    }
}
