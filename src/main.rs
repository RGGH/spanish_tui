mod ui;

use crossterm::{
    execute,
    terminal::{
        enable_raw_mode,
        disable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};

use std::io;

pub struct App {
    pub question: String,
    pub input: String,
    pub feedback: String,
}

fn main() -> anyhow::Result<()> {
    let mut app = App {
        question: "Yo me ___ temprano".into(),
        input: "".into(),
        feedback: "Type an answer".into(),
    };

    let mut stdout = io::stdout();

    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen)?;

    let mut terminal = Terminal::new(
        CrosstermBackend::new(stdout)
    )?;

loop {
    terminal.draw(|frame| {
        ui::draw(frame, &app);
    })?;

    if let Event::Key(key) = event::read()? {
        if key.kind != KeyEventKind::Press {
            continue;
        }

        match key.code {
            KeyCode::Char(c) => {
                app.input.push(c);
            }

            KeyCode::Backspace => {
                app.input.pop();
            }

            KeyCode::Enter => {
                if app.input.trim() == "levanto" {
                    app.feedback = "Correct".into();
                } else {
                    app.feedback = "Wrong".into();
                }
            }

            KeyCode::Esc => break,

            _ => {}
        }
    }
}

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;

    Ok(())
}