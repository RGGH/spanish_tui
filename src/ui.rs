use crate::{App, Mode};

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
};

pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(40),
            Constraint::Percentage(30),
            Constraint::Percentage(30),
        ])
        .split(frame.area());

    let main_text: Text = match app.mode {
        Mode::ShowPrompt => {
            Text::from(format!("{}\n\n> {}", app.prompt, app.input))
        }
        Mode::ShowAnswer => {
            let correct = app.input.trim().to_lowercase() == app.answer.trim().to_lowercase();
            let verdict_span = if correct {
                Span::styled("✓ Correct!", Style::default().fg(Color::Green))
            } else {
                Span::styled("✗ Incorrect", Style::default().fg(Color::Red))
            };
            Text::from(vec![
                Line::from(app.prompt.as_str()),
                Line::from(""),
                Line::from(format!("You typed: {}", app.input)),
                Line::from(format!("Answer:    {}", app.answer)),
                Line::from(""),
                Line::from(verdict_span),
            ])
        }
        Mode::Grade => Text::from("Rate: 1 Again | 2 Hard | 3 Good | 4 Easy"),
        Mode::Done => Text::from("All done for today! Press Esc to quit."),
    };

    let main_title = match app.mode {
        Mode::ShowPrompt => "Prompt",
        Mode::ShowAnswer => "Answer",
        Mode::Grade => "Grade",
        Mode::Done => "Done",
    };

    let main = Paragraph::new(main_text)
        .block(Block::default().title(main_title).borders(Borders::ALL));

    let input = Paragraph::new(app.input.as_str())
        .block(Block::default().title("Input").borders(Borders::ALL));

    let stats = format!(
        "Ease: {:.2} | Interval: {} days | Mode: {:?}",
        app.ease, app.interval, app.mode
    );

    let stats_widget = Paragraph::new(stats)
        .block(Block::default().title("Stats").borders(Borders::ALL));

    frame.render_widget(main, chunks[0]);
    frame.render_widget(input, chunks[1]);
    frame.render_widget(stats_widget, chunks[2]);
}