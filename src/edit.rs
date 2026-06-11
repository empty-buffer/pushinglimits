use std::io::{self, Write, stdout};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

use crate::error::{Error, Result};
use crate::meter::config::TestConfig;

#[derive(Clone, Copy)]
enum Field {
    Version,
    Endpoint,
    Method,
    ConcurrentRequests,
    DurationSeconds,
    RequestPerSecond,
}

const FIELDS: [Field; 6] = [
    Field::Version,
    Field::Endpoint,
    Field::Method,
    Field::ConcurrentRequests,
    Field::DurationSeconds,
    Field::RequestPerSecond,
];

impl Field {
    fn label(self) -> &'static str {
        match self {
            Self::Version => "version",
            Self::Endpoint => "endpoint",
            Self::Method => "method",
            Self::ConcurrentRequests => "concurrent_requests",
            Self::DurationSeconds => "duration_seconds",
            Self::RequestPerSecond => "request_per_second",
        }
    }

    fn value(self, config: &TestConfig) -> String {
        match self {
            Self::Version => config.version.clone(),
            Self::Endpoint => config.endpoint.clone(),
            Self::Method => config.method.clone(),
            Self::ConcurrentRequests => config.concurrent_requests.to_string(),
            Self::DurationSeconds => config.duration_seconds.to_string(),
            Self::RequestPerSecond => config
                .request_per_second
                .map(|v| v.to_string())
                .unwrap_or_else(|| "unlimited".to_string()),
        }
    }

    fn apply(self, config: &mut TestConfig, value: &str) -> Result<()> {
        match self {
            Self::Version => config.version = value.to_string(),
            Self::Endpoint => config.endpoint = value.to_string(),
            Self::Method => config.method = value.to_string(),
            Self::ConcurrentRequests => {
                config.concurrent_requests = value
                    .parse()
                    .map_err(|_| invalid_field(self.label(), value))?;
            }
            Self::DurationSeconds => {
                config.duration_seconds = value
                    .parse()
                    .map_err(|_| invalid_field(self.label(), value))?;
            }
            Self::RequestPerSecond => {
                config.request_per_second = if value.eq_ignore_ascii_case("unlimited")
                    || value.is_empty()
                {
                    None
                } else {
                    Some(
                        value
                            .parse()
                            .map_err(|_| invalid_field(self.label(), value))?,
                    )
                };
            }
        }
        Ok(())
    }
}

fn invalid_field(name: &str, value: &str) -> Error {
    Error::Generic(format!("Invalid value for {name}: {value}"))
}

fn cursor_prefix(active: bool) -> &'static str {
    if active {
        ">"
    } else {
        " "
    }
}

fn render_editor(out: &mut impl Write, config: &TestConfig, cursor: usize) -> io::Result<()> {
    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
    queue!(
        out,
        Print(format!("Edit configuration: {}\r\n\r\n", config.name))
    )?;

    for (index, field) in FIELDS.iter().enumerate() {
        if index == cursor {
            queue!(out, SetAttribute(Attribute::Bold))?;
        }
        queue!(
            out,
            Print(format!(
                "{} {}: {}\r\n",
                cursor_prefix(index == cursor),
                field.label(),
                field.value(config)
            )),
            SetAttribute(Attribute::Reset)
        )?;
    }

    queue!(
        out,
        Print("\r\nUp/Down: navigate  Enter: edit  s: save  Esc: cancel\r\n")
    )?;
    out.flush()
}

fn prompt_value(label: &str, current: &str) -> Result<String> {
    let mut out = stdout();
    terminal::disable_raw_mode().map_err(io_error)?;
    execute!(out, Show, LeaveAlternateScreen).map_err(io_error)?;

    print!("\n{label} [{current}]: ");
    out.flush().map_err(io_error)?;

    let mut input = String::new();
    io::stdin().read_line(&mut input).map_err(io_error)?;
    let input = input.trim();

    terminal::enable_raw_mode().map_err(io_error)?;
    execute!(out, EnterAlternateScreen, Hide, Clear(ClearType::All)).map_err(io_error)?;

    if input.is_empty() {
        Ok(current.to_string())
    } else {
        Ok(input.to_string())
    }
}

pub fn edit_stored_config(config: &mut TestConfig) -> Result<()> {
    let mut cursor = 0usize;
    let mut out = stdout();

    terminal::enable_raw_mode().map_err(io_error)?;
    execute!(out, EnterAlternateScreen, Hide, Clear(ClearType::All)).map_err(io_error)?;

    let result = loop {
        render_editor(&mut out, config, cursor).map_err(io_error)?;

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
            KeyCode::Up => cursor = if cursor == 0 { FIELDS.len() - 1 } else { cursor - 1 },
            KeyCode::Down => cursor = if cursor + 1 >= FIELDS.len() { 0 } else { cursor + 1 },
            KeyCode::Char('s') | KeyCode::Char('S') => break Ok(()),
            KeyCode::Enter => {
                let field = FIELDS[cursor];
                let current = field.value(config);
                let updated = prompt_value(field.label(), &current)?;
                field.apply(config, &updated)?;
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
