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

const RUN_ALL_INDEX: usize = 0;

pub enum MenuSelection {
    All,
    Selected(Vec<TestConfig>),
}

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

fn run_selected_index(config_count: usize) -> usize {
    config_count + 1
}

fn render_menu(
    out: &mut impl Write,
    names: &[&str],
    selected: &[bool],
    cursor: usize,
) -> io::Result<()> {
    let run_selected = run_selected_index(names.len());

    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;

    if cursor == RUN_ALL_INDEX {
        queue!(out, SetAttribute(Attribute::Bold))?;
    }
    queue!(
        out,
        Print(format!("{}     Run all\r\n", cursor_prefix(cursor == RUN_ALL_INDEX))),
        SetAttribute(Attribute::Reset)
    )?;

    for (index, name) in names.iter().enumerate() {
        let item_index = index + 1;
        let marker = if selected[index] { "[x]" } else { "[ ]" };
        queue!(
            out,
            Print(format!(
                "{} {} {}\r\n",
                cursor_prefix(cursor == item_index),
                marker,
                name
            )),
            SetAttribute(Attribute::Reset)
        )?;
    }

    if cursor == run_selected {
        queue!(out, SetAttribute(Attribute::Bold))?;
    }
    queue!(
        out,
        Print(format!(
            "{}     Run selected\r\n",
            cursor_prefix(cursor == run_selected)
        )),
        SetAttribute(Attribute::Reset)
    )?;

    queue!(
        out,
        Print("\r\n"),
        Print("Up/Down: navigate  Space: toggle  Enter: run  Esc: quit\r\n")
    )?;

    out.flush()
}

pub fn select_configs(configs: &[TestConfig]) -> Result<MenuSelection> {
    let names: Vec<&str> = configs.iter().map(|c| c.name.as_str()).collect();
    let mut selected = vec![false; names.len()];
    let mut cursor = RUN_ALL_INDEX;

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

        let run_selected = run_selected_index(names.len());

        match key.code {
            KeyCode::Up => {
                cursor = if cursor == RUN_ALL_INDEX {
                    run_selected
                } else {
                    cursor - 1
                };
            }
            KeyCode::Down => {
                cursor = if cursor == run_selected {
                    RUN_ALL_INDEX
                } else {
                    cursor + 1
                };
            }
            KeyCode::Char(' ') if cursor > RUN_ALL_INDEX && cursor <= names.len() => {
                selected[cursor - 1] = !selected[cursor - 1];
            }
            KeyCode::Enter if cursor == RUN_ALL_INDEX => {
                break Ok(MenuSelection::All);
            }
            KeyCode::Enter if cursor == run_selected => {
                let picks: Vec<TestConfig> = configs
                    .iter()
                    .enumerate()
                    .filter_map(|(index, cfg)| selected[index].then(|| cfg.clone()))
                    .collect();

                if picks.is_empty() {
                    let message_row = names.len() + 4;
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

                break Ok(MenuSelection::Selected(picks));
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
