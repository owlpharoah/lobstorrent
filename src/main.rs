use std::io;
use std::process::Command;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use std::pin::pin;
use std::time::Duration;
use tokio::time::interval;

const SPINNER: &[&str] = &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::Constraint,
    style::{Modifier, Style},
    widgets::{Cell, Paragraph, Row, Table, TableState},
};

mod pirate_bay;
use crate::pirate_bay::pirate_bay;

mod ottsx;
use crate::ottsx::ottsx;

#[allow(dead_code)]
#[derive(Debug, Clone)]
struct Torrent {
    name: String,
    link: String,
    seeders: u32,
    leechers: u32,
    source: String,
}

enum Mode {
    Input,
    Results,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut terminal = Terminal::new(CrosstermBackend::new(io::stdout()))?;

    let res = run_app(&mut terminal).await;

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    res
}

fn draw(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    input: &str,
    torrents: &[Torrent],
    table_state: &mut TableState,
    status: &str,
    mode: &Mode,
    spinner: Option<&str>,
) -> io::Result<()> {
    terminal.draw(|f| {
        let chunks = ratatui::layout::Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(f.area());

        let prompt = match mode {
            Mode::Input => format!("search: {}_", input),
            Mode::Results => format!("search: {}", input),
        };
        f.render_widget(Paragraph::new(prompt), chunks[0]);

        let header = Row::new(vec!["Name", "S", "L", "Source"]);
        let rows: Vec<Row> = torrents
            .iter()
            .map(|t| {
                Row::new(vec![
                    Cell::new(t.name.clone()),
                    Cell::new(t.seeders.to_string()),
                    Cell::new(t.leechers.to_string()),
                    Cell::new(t.source.clone()),
                ])
            })
            .collect();

        let widths = [
            Constraint::Percentage(60),
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Length(12),
        ];
        let table = Table::new(rows, widths)
            .header(header.style(Style::default().add_modifier(Modifier::BOLD)))
            .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(table, chunks[1], table_state);

        let bar = chunks[2];
        if let Some(sp) = spinner {
            let bar_parts =
                ratatui::layout::Layout::horizontal([Constraint::Min(1), Constraint::Length(2)])
                    .split(bar);
            f.render_widget(Paragraph::new(status), bar_parts[0]);
            f.render_widget(Paragraph::new(sp), bar_parts[1]);
        } else {
            f.render_widget(Paragraph::new(status), bar);
        }
    })?;
    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    let mut torrents: Vec<Torrent> = Vec::new();
    let mut table_state = TableState::default();
    let mut mode = Mode::Input;
    let mut status = String::from("type query, enter to search | esc: quit");

    loop {
        draw(
            terminal,
            &input,
            &torrents,
            &mut table_state,
            &status,
            &mode,
            None,
        )?;

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match &mode {
                Mode::Input => match key.code {
                    KeyCode::Enter if !input.is_empty() => {
                        status = format!("searching '{}'...", input);
                        let mut tick = interval(Duration::from_millis(80));
                        let mut frame: usize = 0;
                        let mut search_fut = pin!(search_torrents(&input));
                        loop {
                            draw(
                                terminal,
                                &input,
                                &torrents,
                                &mut table_state,
                                &status,
                                &mode,
                                Some(SPINNER[frame % SPINNER.len()]),
                            )?;
                            tokio::select! {
                                result = &mut search_fut => {
                                    torrents = result;
                                    break;
                                }
                                _ = tick.tick() => {
                                    frame += 1;
                                }
                            }
                        }
                        status = format!(
                            "{} results | j/k: move  enter: select  /: search  q: quit",
                            torrents.len()
                        );
                        if !torrents.is_empty() {
                            table_state.select(Some(0));
                        }
                        mode = Mode::Results;
                    }
                    KeyCode::Char(c) => input.push(c),
                    KeyCode::Backspace => {
                        input.pop();
                    }
                    KeyCode::Esc => return Ok(()),
                    _ => {}
                },
                Mode::Results => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                    KeyCode::Enter => {
                        if let Some(i) = table_state.selected() {
                            if let Some(t) = torrents.get(i) {
                                let link = t.link.clone();
                                let _ = Command::new("xdg-open")
                                    .arg(&link)
                                    .stdout(std::process::Stdio::null())
                                    .stderr(std::process::Stdio::null())
                                    .spawn();
                                status = format!("opened: {}", t.name);
                            }
                        }
                    }
                    KeyCode::Char('/') => {
                        input.clear();
                        torrents.clear();
                        table_state.select(None);
                        mode = Mode::Input;
                        status = String::from("type query, enter to search | esc: quit");
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        let i = table_state.selected().unwrap_or(0);
                        if i < torrents.len().saturating_sub(1) {
                            table_state.select(Some(i + 1));
                        }
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        let i = table_state.selected().unwrap_or(0);
                        if i > 0 {
                            table_state.select(Some(i - 1));
                        }
                    }
                    _ => {}
                },
            }
        }
    }
}

async fn search_torrents(name: &str) -> Vec<Torrent> {
    let mut torrents: Vec<Torrent> = Vec::new();

    let mut ottx_result = None;
    for _ in 0..3 {
        match ottsx(name).await {
            Ok(vec) => {
                ottx_result = Some(vec);
                break;
            }
            Err(_) => continue,
        }
    }
    if let Some(mut ottx) = ottx_result {
        torrents.append(&mut ottx);
    }

    if let Ok(mut pbay) = pirate_bay(name).await {
        torrents.append(&mut pbay);
    }

    torrents
}
