use crossterm::event::{self, Event};
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::result;
use std::str::RSplit;
use tokio::runtime::Runtime;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
enum Roles {
    User,
    Assistant,
}

#[derive(Serialize, Deserialize, Clone)]
struct Message {
    role: Roles,
    content: String,
}

struct App {
    model: String,
    messages: Vec<Message>,
    input: String,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("OPENROUTER_API_KEY");

    let mut app = App {
        model: String::from("mistralai/mistral-nemo"),
        messages: vec![],
        input: String::new(),
    };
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

                    // TODO: fix making a new runtime every time

                    // app() is sync so it can be called by ratatui::run directly
                    // .block_on is used for one off async tasks like https requests in this case
                    let runtime = Runtime::new().unwrap();
                    let handle = runtime.handle();

                    let result: Result<Value, Box<dyn std::error::Error>> =
                        handle.block_on(async {
                            let response_body: Value = reqwest::Client::new()
                                .post("https://openrouter.ai/api/v1/chat/completions")
                                .bearer_auth(api_key.clone()?)
                                .json(&payload)
                                .send()
                                .await?
                                .json()
                                .await?;

                            Ok(response_body)
                        });

                    let unwrapper_res = result?;
                    let pure_message = unwrapper_res["choices"][0]["message"]["content"].as_str();

                    app.messages.push(Message {
                        role: Roles::Assistant,
                        content: match pure_message {
                            Some(unwrapped) => String::from(unwrapped),
                            None => String::from("An error has occured. Try again later."),
                        },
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
                .clone()
                .into_iter()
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
        .wrap(Wrap { trim: true }),
        layout[0],
    );
    frame.render_widget(
        Paragraph::new(app.input.as_str())
            .block(Block::new().borders(Borders::ALL))
            .wrap(Wrap { trim: true }),
        layout[1],
    );
}
