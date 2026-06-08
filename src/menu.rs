use std::io::{self, IsTerminal, Write, stdout};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::error::{Error, Result};
use crate::meter::config::TestConfig;

const RUN_ITEM_INDEX: usize = usize::MAX;

pub fn is_interactive() -> bool {
    std::io::stdin().is_terminal()
}

fn cursor_prefix(active: bool) -> &'static str {
    if active {
        ">"
    } else {
        " "
    }
}

fn render_menu(
    out: &mut impl Write,
    names: &[&str],
    selected: &[bool],
    cursor: usize,
) -> io::Result<()> {
    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;

    for (index, name) in names.iter().enumerate() {
        let marker = if selected[index] { "[x]" } else { "[ ]" };
        queue!(
            out,
            Print(format!(
                "{} {} {}\r\n",
                cursor_prefix(cursor == index),
                marker,
                name
            )),
            SetAttribute(Attribute::Reset)
        )?;
    }

    let run_line = if cursor == RUN_ITEM_INDEX {
        queue!(out, SetAttribute(Attribute::Bold))?;
        format!("{}     Run\r\n", cursor_prefix(true))
    } else {
        format!("{}     Run\r\n", cursor_prefix(false))
    };
    queue!(out, Print(run_line), SetAttribute(Attribute::Reset))?;

    queue!(
        out,
        Print("\r\n"),
        Print("Up/Down: navigate  Space: toggle  Enter: run  Esc: quit\r\n")
    )?;

    out.flush()
}

pub fn select_configs(configs: &[TestConfig]) -> Result<Vec<TestConfig>> {
    let names: Vec<&str> = configs.iter().map(|c| c.name.as_str()).collect();
    let mut selected = vec![false; names.len()];
    let mut cursor = 0usize;

    let mut out = stdout();
    terminal::enable_raw_mode().map_err(io_error)?;
    execute!(out, EnterAlternateScreen, Hide, Clear(ClearType::All)).map_err(io_error)?;

    let result = loop {
        render_menu(&mut out, &names, &selected, cursor).map_err(io_error)?;

        if !event::poll(std::time::Duration::from_millis(100)).map_err(io_error)? {
            continue;
        }

        let Event::Key(key) = event::read().map_err(io_error)? else {
            continue;
        };

        if key.kind != KeyEventKind::Press {
            continue;
        }

        match key.code {
            KeyCode::Up => {
                cursor = if cursor == 0 {
                    RUN_ITEM_INDEX
                } else if cursor == RUN_ITEM_INDEX {
                    names.len().saturating_sub(1)
                } else {
                    cursor - 1
                };
            }
            KeyCode::Down => {
                cursor = if cursor == RUN_ITEM_INDEX {
                    0
                } else if cursor + 1 >= names.len() {
                    RUN_ITEM_INDEX
                } else {
                    cursor + 1
                };
            }
            KeyCode::Char(' ') if cursor < names.len() => {
                selected[cursor] = !selected[cursor];
            }
            KeyCode::Enter if cursor == RUN_ITEM_INDEX => {
                let picks: Vec<TestConfig> = configs
                    .iter()
                    .enumerate()
                    .filter_map(|(index, cfg)| selected[index].then(|| cfg.clone()))
                    .collect();

                if picks.is_empty() {
                    let message_row = names.len() + 3;
                    execute!(out, MoveTo(0, message_row as u16)).map_err(io_error)?;
                    queue!(
                        out,
                        Print("Select at least one configuration.\r\n")
                    )
                    .map_err(io_error)?;
                    out.flush().map_err(io_error)?;
                    std::thread::sleep(std::time::Duration::from_millis(800));
                    continue;
                }

                break Ok(picks);
            }
            KeyCode::Esc => break Err(Error::Generic("Cancelled".to_string())),
            _ => {}
        }
    };

    terminal::disable_raw_mode().map_err(io_error)?;
    execute!(out, Show, LeaveAlternateScreen, Clear(ClearType::All), MoveTo(0, 0))
        .map_err(io_error)?;

    result
}

fn io_error(err: io::Error) -> Error {
    Error::Generic(err.to_string())
}
