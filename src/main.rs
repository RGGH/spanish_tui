mod ui;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use rusqlite::Connection;
use std::io;

#[derive(Debug, PartialEq)]
enum Mode {
    ShowPrompt,
    ShowAnswer,
    Grade,
    Done,
}

pub struct App {
    pub id: i64,
    pub prompt: String,
    pub answer: String,
    pub input: String,
    pub ease: f64,
    pub interval: i64,
    pub mode: Mode,
}

// ---------------- SM-2 ----------------

fn sm2_update(ease: f64, interval: i64, quality: i32) -> (f64, i64) {
    let mut ease = ease;
    ease = ease + (0.1 - (5 - quality) as f64 * (0.08 + (5 - quality) as f64 * 0.02));
    let ease = ease.max(1.3);
    let interval = match quality {
        0 | 1 => 1,
        2 => 1.max((interval as f64 * 1.2) as i64),
        3 => (interval as f64 * ease).round() as i64,
        _ => (interval as f64 * ease).round() as i64,
    };
    (ease, interval)
}

// ---------------- DB ----------------

fn init_db(conn: &Connection) -> anyhow::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS questions (
            id INTEGER PRIMARY KEY,
            prompt TEXT NOT NULL,
            answer TEXT NOT NULL,
            interval INTEGER NOT NULL DEFAULT 1,
            ease REAL NOT NULL DEFAULT 2.5,
            due INTEGER NOT NULL DEFAULT 0
        )",
        [],
    )?;

    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM questions", [], |row| row.get(0))?;

    if count == 0 {
        // Try to load from questions.tsv first
        let tsv_path = "questions.tsv";
        if std::path::Path::new(tsv_path).exists() {
            let content = std::fs::read_to_string(tsv_path)?;
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let parts: Vec<&str> = line.splitn(2, '\t').collect();
                if parts.len() == 2 {
                    conn.execute(
                        "INSERT INTO questions (prompt, answer) VALUES (?1, ?2)",
                        (parts[0], parts[1]),
                    )?;
                }
            }
        } else {
            // Fallback hardcoded examples
            conn.execute(
                "INSERT INTO questions (prompt, answer) VALUES (?1, ?2)",
                ("Yo me ___ temprano", "levanto"),
            )?;
            conn.execute(
                "INSERT INTO questions (prompt, answer) VALUES (?1, ?2)",
                ("Ella ___ al trabajo", "va"),
            )?;
            conn.execute(
                "INSERT INTO questions (prompt, answer) VALUES (?1, ?2)",
                ("Nosotros ___ en casa", "quedamos"),
            )?;
        }
    }

    Ok(())
}

fn today() -> i64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    (now.as_secs() / 86400) as i64
}

fn get_next(conn: &Connection) -> anyhow::Result<Option<(i64, String, String, f64, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT id, prompt, answer, ease, interval
         FROM questions
         WHERE due <= ?1
         ORDER BY due ASC
         LIMIT 1",
    )?;

    let mut rows = stmt.query([today()])?;

    if let Some(row) = rows.next()? {
        Ok(Some((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        )))
    } else {
        Ok(None)
    }
}

// ---------------- MAIN ----------------

fn main() -> anyhow::Result<()> {
    let conn = Connection::open("spanish.db")?;
    init_db(&conn)?;

    let initial = get_next(&conn)?;

    let (id, prompt, answer, ease, interval, mode) = match initial {
        Some((id, prompt, answer, ease, interval)) => {
            (id, prompt, answer, ease, interval, Mode::ShowPrompt)
        }
        None => (0, String::new(), String::new(), 2.5, 1, Mode::Done),
    };

    let mut app = App {
        id,
        prompt,
        answer,
        input: String::new(),
        ease,
        interval,
        mode,
    };

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|frame| {
            ui::draw(frame, &app);
        })?;

        if event::poll(std::time::Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match app.mode {
                    Mode::ShowPrompt => match key.code {
                        KeyCode::Enter => {
                            app.mode = Mode::ShowAnswer;
                        }
                        KeyCode::Char(c) => {
                            app.input.push(c);
                        }
                        KeyCode::Backspace => {
                            app.input.pop();
                        }
                        KeyCode::Esc => break,
                        _ => {}
                    },

                    Mode::ShowAnswer => match key.code {
                        KeyCode::Enter => {
                            app.mode = Mode::Grade;
                        }
                        KeyCode::Esc => break,
                        _ => {}
                    },

                    Mode::Grade => {
                        let quality = match key.code {
                            KeyCode::Char('1') => Some(0),
                            KeyCode::Char('2') => Some(2),
                            KeyCode::Char('3') => Some(3),
                            KeyCode::Char('4') => Some(5),
                            _ => None,
                        };

                        if let Some(q) = quality {
                            let (ease, interval) = sm2_update(app.ease, app.interval, q);
                            let due = today() + interval;

                            conn.execute(
                                "UPDATE questions
                                 SET ease = ?1,
                                     interval = ?2,
                                     due = ?3
                                 WHERE id = ?4",
                                (ease, interval, due, app.id),
                            )?;

                            if let Some((id, prompt, answer, ease, interval)) =
                                get_next(&conn)?
                            {
                                app.id = id;
                                app.prompt = prompt;
                                app.answer = answer;
                                app.ease = ease;
                                app.interval = interval;
                                app.input.clear();
                                app.mode = Mode::ShowPrompt;
                            } else {
                                app.mode = Mode::Done;
                            }
                        }

                        if key.code == KeyCode::Esc {
                            break;
                        }
                    }

                    Mode::Done => {
                        if key.code == KeyCode::Esc {
                            break;
                        }
                    }
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;

    Ok(())
}
