//! Minimal interactive picker (partial parity; see PARITY.md).
//! Supports typing a query, Backspace/Ctrl-U/Ctrl-W, Up/Down/Ctrl-P/Ctrl-N,
//! Enter, Esc/Ctrl-C, and Tab multi-select with `-m`.

use crate::engine::{write_item, Item, Matcher};
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue};
use std::collections::BTreeSet;
use std::io::{stdout, Write};

fn draw(
    out: &mut impl Write,
    matcher: &Matcher,
    items: &[Item],
    results: &[usize],
    query: &str,
    selected: usize,
    marked: &BTreeSet<usize>,
) -> std::io::Result<()> {
    let (w, h) = terminal::size().unwrap_or((80, 24));
    let width = w.max(10) as usize;
    let visible = (h as usize).saturating_sub(2);
    let offset = if selected >= visible {
        selected + 1 - visible
    } else {
        0
    };
    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
    write!(out, "> {}\r\n", query)?;
    for row in 0..visible {
        let pos = offset + row;
        let Some(&idx) = results.get(pos) else { break };
        let line = String::from_utf8_lossy(&items[idx].orig);
        let line: String = line.chars().take(width.saturating_sub(4)).collect();
        let pointer = if pos == selected { ">" } else { " " };
        let marker = if marked.contains(&idx) { "*" } else { " " };
        write!(out, "{}{} {}\r\n", pointer, marker, line)?;
    }
    queue!(
        out,
        MoveTo(0, h.saturating_sub(1)),
        crossterm::style::Print(format!(
            "  {}/{}  {}{}",
            if results.is_empty() { 0 } else { selected + 1 },
            results.len(),
            query,
            if matcher.opts.multi { "  [multi]" } else { "" }
        ))
    )?;
    out.flush()
}

pub fn run_interactive(
    matcher: &Matcher,
    items: &[Item],
    initial_query: String,
) -> Result<i32, String> {
    let mut query = initial_query;
    let mut selected: usize = 0;
    let mut marked: BTreeSet<usize> = BTreeSet::new();
    let mut stdout_locked = stdout();
    let _ = execute!(stdout_locked, EnterAlternateScreen, Hide);
    terminal::enable_raw_mode().map_err(|e| format!("failed to enable raw mode: {}", e))?;

    let result: Result<i32, String> = (|| {
        loop {
            let results = matcher.evaluate(&query, items);
            if results.is_empty() {
                selected = 0;
            } else if selected >= results.len() {
                selected = results.len() - 1;
            }
            draw(
                &mut stdout_locked,
                matcher,
                items,
                &results,
                &query,
                selected,
                &marked,
            )
            .map_err(|e| e.to_string())?;

            let ev = event::read().map_err(|e| e.to_string())?;
            let Event::Key(key) = ev else { continue };
            if key.kind == KeyEventKind::Release {
                continue;
            }
            let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
            match key.code {
                KeyCode::Char('c') if ctrl => return Ok(130),
                KeyCode::Esc => return Ok(130),
                KeyCode::Enter => {
                    terminal::disable_raw_mode().ok();
                    let _ = execute!(stdout_locked, LeaveAlternateScreen, Show);
                    let mut out = stdout_locked.lock();
                    let print0 = matcher.opts.print0;
                    if matcher.opts.print_query {
                        let _ = write_item(&mut out, query.as_bytes(), print0);
                    }
                    let mut printed = false;
                    if matcher.opts.multi && !marked.is_empty() {
                        for &idx in &marked {
                            let _ = write_item(&mut out, &items[idx].orig, print0);
                            printed = true;
                        }
                    } else if let Some(&idx) = results.get(selected) {
                        let _ = write_item(&mut out, &items[idx].orig, print0);
                        printed = true;
                    }
                    let _ = out.flush();
                    return Ok(if printed { 0 } else { 1 });
                }
                KeyCode::Char('u') if ctrl => query.clear(),
                KeyCode::Char('w') if ctrl => {
                    // remove trailing whitespace, then the last word
                    while query.ends_with(' ') {
                        query.pop();
                    }
                    while let Some(c) = query.chars().last() {
                        if c == ' ' {
                            break;
                        }
                        query.pop();
                    }
                }
                KeyCode::Char('p') if ctrl => selected = selected.saturating_sub(1),
                KeyCode::Char('n') if ctrl => {
                    if selected + 1 < results.len() {
                        selected += 1;
                    }
                }
                KeyCode::Char(c) if !ctrl => query.push(c),
                KeyCode::Backspace => {
                    query.pop();
                }
                KeyCode::Up => selected = selected.saturating_sub(1),
                KeyCode::Down => {
                    if selected + 1 < results.len() {
                        selected += 1;
                    }
                }
                KeyCode::PageUp => selected = selected.saturating_sub(10),
                KeyCode::PageDown => {
                    selected = (selected + 10).min(results.len().saturating_sub(1));
                }
                KeyCode::Tab if matcher.opts.multi => {
                    if let Some(&idx) = results.get(selected) {
                        if !marked.remove(&idx) {
                            marked.insert(idx);
                        }
                        if selected + 1 < results.len() {
                            selected += 1;
                        }
                    }
                }
                KeyCode::BackTab if matcher.opts.multi => {
                    if let Some(&idx) = results.get(selected) {
                        if !marked.remove(&idx) {
                            marked.insert(idx);
                        }
                    }
                    selected = selected.saturating_sub(1);
                }
                _ => {}
            }
        }
    })();

    terminal::disable_raw_mode().ok();
    let _ = execute!(stdout_locked, LeaveAlternateScreen, Show);
    result
}
