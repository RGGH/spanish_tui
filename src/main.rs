mod ui;

use crossterm::{
    event,
    execute,
    terminal::{
        enable_raw_mode,
        disable_raw_mode,
        EnterAlternateScreen,
        LeaveAlternateScreen,
    },
};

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
    let app = App {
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

        event::read()?;

        break;
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;

    Ok(())
}