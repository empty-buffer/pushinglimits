use std::io::{self, IsTerminal, Write, stdout};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::error::{Error, Result};
use crate::meter::config::{ConfigSource, TestConfig};

const RUN_ALL_INDEX: usize = 0;

#[derive(Debug, Clone)]
pub struct ConfigEntry {
    pub config: TestConfig,
    pub source: ConfigSource,
}

impl ConfigEntry {
    pub fn label(&self) -> String {
        let source = match self.source {
            ConfigSource::File => "File",
            ConfigSource::Stored => "Stored",
        };
        format!("{} | {}", self.config.name, source)
    }
}

pub enum MenuSelection {
    All,
    Selected(Vec<ConfigEntry>),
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

pub fn select_configs(entries: &[ConfigEntry]) -> Result<MenuSelection> {
    let names: Vec<String> = entries.iter().map(|e| e.label()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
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
                let picks: Vec<ConfigEntry> = entries
                    .iter()
                    .enumerate()
                    .filter_map(|(index, entry)| selected[index].then(|| entry.clone()))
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

pub fn select_stored_config(configs: &[TestConfig]) -> Result<TestConfig> {
    if configs.is_empty() {
        return Err(Error::Generic("No stored configurations available".to_string()));
    }

    let names: Vec<&str> = configs.iter().map(|c| c.name.as_str()).collect();
    let mut cursor = 0usize;

    let mut out = stdout();
    terminal::enable_raw_mode().map_err(io_error)?;
    execute!(out, EnterAlternateScreen, Hide, Clear(ClearType::All)).map_err(io_error)?;

    let result = loop {
        queue!(out, MoveTo(0, 0), Clear(ClearType::All)).map_err(io_error)?;
        queue!(out, Print("Select configuration to edit\r\n\r\n")).map_err(io_error)?;

        for (index, name) in names.iter().enumerate() {
            if index == cursor {
                queue!(out, SetAttribute(Attribute::Bold)).map_err(io_error)?;
            }
            queue!(
                out,
                Print(format!("{} {}\r\n", cursor_prefix(index == cursor), name)),
                SetAttribute(Attribute::Reset)
            )
            .map_err(io_error)?;
        }

        queue!(
            out,
            Print("\r\nUp/Down: navigate  Enter: select  Esc: cancel\r\n")
        )
        .map_err(io_error)?;
        out.flush().map_err(io_error)?;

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
            KeyCode::Up => cursor = if cursor == 0 { names.len() - 1 } else { cursor - 1 },
            KeyCode::Down => cursor = if cursor + 1 >= names.len() { 0 } else { cursor + 1 },
            KeyCode::Enter => break Ok(configs[cursor].clone()),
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
