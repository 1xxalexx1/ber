use crossterm::event::{self, Event};
use ratatui::layout::{Constraint, Direction, Layout};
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

#[derive(Deserialize, Clone)]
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
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
    let config_path = Path::new(&std::env::var("HOME")?).join(".config/ber/config.toml");

    let config = toml::from_str::<Config>(&std::fs::read_to_string(config_path)?);

    let mut app = App {
        // model: String::from("mistralai/mistral-nemo"),
        model: config.clone()?.model,
        api_key: config.clone()?.api_key,
        messages: vec![],
        input: String::new(),
    };
    let runtime = Runtime::new().unwrap();
    let handle = runtime.handle();
    loop {
        terminal.draw(|frame| render(frame, &app))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Char(c) => {
                    app.input.push(c);
                }
                event::KeyCode::Backspace => {
                    app.input.pop();
                }
                event::KeyCode::Enter => {
                    app.messages.push(Message {
                        role: Roles::User,
                        content: app.input.clone(),
                    });

                    let payload = serde_json::json!({
                        "model": app.model,
                        "messages":  app.messages,
                    });

                    app.input = String::from("");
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

    frame.render_widget(
        Paragraph::new(
            app.messages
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
                .join("\n"),
        )
        .block(Block::new().borders(Borders::ALL).title("Chat"))
        .wrap(Wrap { trim: true }),
        layout[0],
    );
    frame.render_widget(
        Paragraph::new(app.input.as_str())
            .block(Block::new().borders(Borders::ALL).title("Input"))
            .wrap(Wrap { trim: true }),
        layout[1],
    );
}
