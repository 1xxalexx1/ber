// TODO: when a terminal window is too small the text gets cut off

use crossterm::event::{self, Event};
use ratatui::layout::{Constraint, Direction, Layout, Position};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use tokio::runtime::Runtime;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
enum Roles {
    User,
    Assistant,
}

#[derive(Deserialize)]
struct Config {
    model: String,
    api_key: String,
}
#[derive(Serialize, Deserialize, Clone)]
struct Message {
    role: Roles,
    content: String,
}

struct App {
    model: String,
    api_key: String,
    messages: Vec<Message>,
    input: String,
    cursor_pos: usize,
    scroll_offset: u16,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = Path::new(&std::env::var("HOME")?).join(".config/ber/config.toml");

    let config = toml::from_str::<Config>(&std::fs::read_to_string(config_path)?)?;

    let mut app = App {
        model: config.model,
        api_key: config.api_key,
        messages: vec![],
        input: String::new(),
        cursor_pos: 0,
        scroll_offset: 0,
    };
    let runtime = Runtime::new().unwrap();
    let handle = runtime.handle();
    loop {
        terminal.draw(|frame| {
            render(frame, &app);
        })?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Char(c) => {
                    app.input.insert(app.cursor_pos, c);
                    app.cursor_pos = app.cursor_pos + 1;
                }
                event::KeyCode::Left => {
                    app.cursor_pos = app.cursor_pos.saturating_sub(1);
                }

                event::KeyCode::Right => {
                    app.cursor_pos = app.cursor_pos + 1;
                    app.cursor_pos = app.cursor_pos.clamp(0, app.input.len());
                }

                event::KeyCode::Backspace => {
                    if app.cursor_pos == app.input.len() {
                        app.input.pop();
                        app.cursor_pos = app.cursor_pos.saturating_sub(1);
                    } else if app.cursor_pos == 0 {
                    } else {
                        app.input.remove(app.cursor_pos - 1);
                        app.cursor_pos = app.cursor_pos.saturating_sub(1);
                    }
                }

                event::KeyCode::Up => {
                    app.scroll_offset = app.scroll_offset.saturating_sub(1);
                }
                event::KeyCode::Down => {
                    let est_line_count = line_count_fn(&app, terminal.size()?.width);

                    app.scroll_offset = app.scroll_offset + 1;
                    app.scroll_offset = app.scroll_offset.clamp(0, est_line_count);
                }

                event::KeyCode::Enter => {
                    let mut scroll_down = false;

                    let est_line_count = line_count_fn(&app, terminal.size()?.width);

                    if app.scroll_offset == est_line_count {
                        scroll_down = true;
                    }

                    app.messages.push(Message {
                        role: Roles::User,
                        content: app.input.clone(),
                    });

                    let payload = serde_json::json!({
                        "model": app.model,
                        "messages":  app.messages,

                    });

                    if !app.input.is_empty() {
                        // app() is sync so it can be called by ratatui::run directly
                        // .block_on is used for one off async tasks like http/s requests in this case
                        let result: Result<Value, Box<dyn std::error::Error>> =
                            handle.block_on(async {
                                let response_body: Value = reqwest::Client::new()
                                    .post("https://openrouter.ai/api/v1/chat/completions")
                                    .bearer_auth(app.api_key.clone())
                                    .json(&payload)
                                    .send()
                                    .await?
                                    .json()
                                    .await?;

                                Ok(response_body)
                            });

                        let pure_message: String = match result {
                            Ok(res) => match res["choices"][0]["message"]["content"].as_str() {
                                Some(acc_res) => String::from(acc_res),
                                None => String::from(
                                    res["error"]["message"].as_str().ok_or(res.to_string())?,
                                ),
                            },
                            Err(err) => err.to_string(),
                        };
                        app.messages.push(Message {
                            role: Roles::Assistant,
                            content: pure_message,
                        });
                    }

                    if scroll_down {
                        let line_count = line_count_fn(&app, terminal.size()?.width);
                        app.scroll_offset = line_count;
                    }

                    app.input = String::from("");

                    app.cursor_pos = 0;
                }

                event::KeyCode::Esc => {
                    break Ok(());
                }
                _ => {}
            }
        }
    }
}

fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Percentage(75), Constraint::Percentage(25)])
        .split(frame.area());

    let chat_block = Block::new().borders(Borders::ALL).title("Chat");

    let inner_chat_area = chat_block.inner(layout[0]);

    let chat_as_string = chat_as_string_fn(app);

    let line_count = chat_as_string.len() as u16 / inner_chat_area.width;

    let clamped_scroll_offset = app.scroll_offset.clamp(0, line_count);

    frame.render_widget(
        Paragraph::new(chat_as_string)
            .block(chat_block)
            .wrap(Wrap { trim: true })
            .scroll((clamped_scroll_offset, 0)),
        layout[0],
    );

    let input_block = Block::new().borders(Borders::ALL).title("Input");

    let inner_input_area = input_block.clone().inner(layout[1]);
    frame.render_widget(
        Paragraph::new(app.input.as_str())
            .block(input_block)
            .wrap(Wrap { trim: true }),
        layout[1],
    );

    let cursor_x = inner_input_area.x + app.cursor_pos as u16;
    let cursor_y = inner_input_area.y;
    frame.set_cursor_position(Position::new(cursor_x, cursor_y));
}

// helper functions so the code isnt a billion lines long

fn line_count_fn(app: &App, terminal_width: u16) -> u16 {
    let chat_as_string = chat_as_string_fn(app);

    let est_line_count = chat_as_string.len() as u16 / terminal_width;
    est_line_count
}

fn chat_as_string_fn(app: &App) -> String {
    let chat_as_string = app
        .messages
        .iter()
        .map(|m| {
            let label = match m.role {
                Roles::User => "You",
                Roles::Assistant => {
                    let rsplit_provider = app.model.rsplit_once('/');
                    match rsplit_provider {
                        Some((_provider, model_name)) => model_name,
                        None => app.model.as_str(),
                    }
                }
            };

            format!("{}: {}", label, m.content)
        })
        .collect::<Vec<_>>()
        .join("\n");
    chat_as_string
}
