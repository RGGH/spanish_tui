use crate::App;

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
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

    let question = Paragraph::new(app.question.as_str())
        .block(
            Block::default()
                .title("Question")
                .borders(Borders::ALL),
        );

    let input = Paragraph::new(app.input.as_str())
        .block(
            Block::default()
                .title("Input")
                .borders(Borders::ALL),
        );

    let feedback = Paragraph::new(app.feedback.as_str())
        .block(
            Block::default()
                .title("Feedback")
                .borders(Borders::ALL),
        );

    frame.render_widget(question, chunks[0]);
    frame.render_widget(input, chunks[1]);
    frame.render_widget(feedback, chunks[2]);
}