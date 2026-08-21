// TODO: all screens need basic keybinds while vim mode is not implemented
// TODO: when a terminal window is too small the text gets cut off

use crossterm::event::{self, Event};
use ratatui::layout::{Constraint, Direction, Layout, Position};
use ratatui::style::Modifier;
use ratatui::widgets::{Block, Borders, List, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use tokio::runtime::Runtime;

use chrono;

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "lowercase")]
enum Roles {
    User,
    Assistant,
}

#[derive(PartialEq, Clone, Copy, Eq)]
enum Screen {
    Chat,
    Models,
    ModelInfo,
    // no other screens exist but some sensible options are:
    // Settings,
    // ChatHistory,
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
    // global
    current_screen: Screen,

    // config stuff
    model: String,
    api_key: String,

    // chat stuff
    messages: Vec<Message>,
    input: String,
    cursor_pos: usize,
    scroll_offset: u16,

    // model picker stuff
    model_list: Vec<String>,
    list_state: ListState,

    // model info stuff
    model_json_info: Value,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
    let model_runtime = Runtime::new().unwrap();
    let model_handle = model_runtime.handle();
    let model_list: Result<Value, Box<dyn std::error::Error>> = model_handle.block_on(async {
        let response_body: Value = reqwest::Client::new()
            .get("https://openrouter.ai/api/v1/models")
            .send()
            .await?
            .json()
            .await?;

        Ok(response_body)
    });

    let pure_model_list: Vec<String> = match model_list {
        Ok(ref res) => res["data"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|model| model["id"].as_str())
            .map(String::from)
            .collect(),
        Err(ref err) => vec![err.to_string()],
    };

    let config_path = Path::new(&std::env::var("HOME")?).join(".config/ber/config.toml");

    let config = toml::from_str::<Config>(&std::fs::read_to_string(config_path)?)?;

    let mut app = App {
        model: config.model,
        api_key: config.api_key,
        messages: vec![],
        input: String::new(),
        cursor_pos: 0,
        scroll_offset: 0,
        model_list: pure_model_list,
        current_screen: Screen::Chat,
        list_state: ListState::default().with_selected(Some(0)),
        model_json_info: model_list?,
    };
    let runtime = Runtime::new().unwrap();
    let handle = runtime.handle();
    loop {
        terminal.draw(|frame| {
            render(frame, &mut app);
        })?;
        if let Event::Key(key) = event::read()? {
            // keyboard shortcuts - ctrl+p, etc...
            if key.modifiers.contains(event::KeyModifiers::CONTROL)
                && key.code == event::KeyCode::Char('p')
            {
                if app.current_screen == Screen::Chat {
                    app.current_screen = Screen::Models;
                    continue;
                } else {
                    app.current_screen = Screen::Chat;
                    continue;
                }
            }

            // single inputs - character input, end the session, backspace, arrows, etc...
            if app.current_screen == Screen::Chat {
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
                            let result: Result<Value, Box<dyn std::error::Error>> = handle
                                .block_on(async {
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
            } else if app.current_screen == Screen::Models {
                match key.code {
                    event::KeyCode::Up => {
                        app.list_state.select_previous();
                    }
                    event::KeyCode::Down => {
                        app.list_state.select_next();
                    }

                    event::KeyCode::Enter => {
                        if let Some(index) = app.list_state.selected() {
                            app.model = app.model_list[index].clone();
                        }
                        app.current_screen = Screen::Chat;
                    }

                    event::KeyCode::Esc => {
                        app.current_screen = Screen::Chat;
                    }

                    event::KeyCode::Char('i') => {
                        app.current_screen = Screen::ModelInfo;
                    }
                    _ => {}
                }
            } else if app.current_screen == Screen::ModelInfo {
                match key.code {
                    event::KeyCode::Esc => {
                        app.current_screen = Screen::Models;
                    }
                    _ => {}
                }
            }
        }
    }
}

fn render(frame: &mut Frame, app: &mut App) {
    match app.current_screen {
        Screen::Chat => {
            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![
                    Constraint::Percentage(75),
                    Constraint::Percentage(25),
                    Constraint::Length(4),
                ])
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

            frame.render_widget(
                Paragraph::new("Any alpha keys - input | Esc - exit ber | ↓ - scroll down | ↑ - scroll up | Ctrl+P - select a different model | ↵ Enter - send prompt | ←/→ - navigate input | ← Backspace - delete")
                    .wrap(Wrap { trim: true })
                    .block(Block::new()
                    .borders(Borders::ALL).title("Keybinds")),
                layout[2],
            );

            let cursor_x = inner_input_area.x + app.cursor_pos as u16;
            let cursor_y = inner_input_area.y;
            frame.set_cursor_position(Position::new(cursor_x, cursor_y));
        }

        Screen::Models => {
            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![Constraint::Percentage(100), Constraint::Length(3)])
                .split(frame.area());

            frame.render_stateful_widget(
                List::new(app.model_list.clone())
                    .highlight_style(Modifier::REVERSED)
                    .highlight_symbol("> ")
                    .block(Block::new().borders(Borders::ALL).title("Models")),
                layout[0],
                &mut app.list_state,
            );

            frame.render_widget(
                Paragraph::new("↑ - select previous | ↓ - select next | ↵ Enter - select model | Ctrl+P or Esc - return to chat | I - show model info")
                    .block(Block::new().borders(Borders::ALL).title("Keybinds"))
                    .wrap(Wrap { trim: true }),
                layout[1],
            );
        }
        Screen::ModelInfo => {
            let info_about_model =
                app.model_json_info["data"][app.list_state.selected().unwrap()].clone();

            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![Constraint::Percentage(95), Constraint::Length(3)])
                .split(frame.area());

            let render_inside_template = format!(
                "Name: {} \n ID: {} \n Released on: {} \n Description: {} \n Context length: {}",
                info_about_model["name"].as_str().unwrap_or(""),
                info_about_model["id"].as_str().unwrap_or(""),
                chrono::DateTime::from_timestamp_secs(
                    info_about_model["created"].as_i64().unwrap_or(0)
                )
                .unwrap()
                .format("%Y-%m-%d"),
                info_about_model["description"].as_str().unwrap_or(""),
                info_about_model["context_length"]
                    .as_i64()
                    .unwrap_or(0)
                    .to_string()
            );

            frame.render_widget(
                Paragraph::new(render_inside_template)
                    .block(Block::new().borders(Borders::ALL).title("Model info"))
                    .wrap(Wrap { trim: true }),
                layout[0],
            );

            frame.render_widget(
                Paragraph::new("Esc - return to model list | Ctrl+P - return to chat")
                    .block(Block::new().borders(Borders::ALL).title("Keybinds"))
                    .wrap(Wrap { trim: true }),
                layout[1],
            );
        }
    };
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

// # NOTES:

/*
model response json model:


{
  "data": [
    {
      "id": "string",
      "name": "string",
      "canonical_slug": "string",
      "created": "number (unix timestamp)",
      "description": "string",
      "context_length": "number",

      "architecture": {
        "modality": "string",
        "input_modalities": ["string"],
        "output_modalities": ["string"],
        "tokenizer": "string",
        "instruct_type": "string|null"
      },

      "pricing": {
        "prompt": "string (decimal as text)",
        "completion": "string (decimal as text)",

        "input_cache_read": "string (optional)",
        "input_cache_write": "string (optional)",
        "input_cache_write_1h": "string (optional)",
        "audio": "string (optional)",
        "image": "string (optional)",
        "image_output": "string (optional)",
        "input_audio_cache": "string (optional)",
        "internal_reasoning": "string (optional)",
        "web_search": "string (optional)",

        "overrides": [
          {
            "prompt": "string (optional)",
            "completion": "string (optional)",
            "input_cache_read": "string (optional)",
            "input_cache_write": "string (optional)",
            "audio": "string (optional)",
            "input_audio_cache": "string (optional)",
            "min_prompt_tokens": "number (optional)",
            "utc_start": "number (optional)",
            "utc_end": "number (optional)"
          }
        ]
      },

      "reasoning": {
        "mandatory": "boolean",
        "default_enabled": "boolean (optional)",
        "default_effort": "string (optional)",
        "supported_efforts": ["string (optional)"],
        "supports_max_tokens": "boolean (optional)"
      },

      "top_provider": {
        "context_length": "number|null",
        "max_completion_tokens": "number|null",
        "is_moderated": "boolean"
      },

      "supported_parameters": ["string"],
      "supported_voices": ["string"] ,

      "links": {
        "details": "string"
      },

      "default_parameters": {
        "temperature": "number|null (optional)",
        "top_p": "number|null (optional)",
        "top_k": "number|null (optional)",
        "frequency_penalty": "number|null (optional)",
        "presence_penalty": "number|null (optional)",
        "repetition_penalty": "number|null (optional)"
      },

      "alias_target": {
        "name": "string",
        "slug": "string"
      },

      "benchmarks": {
        "artificial_analysis": {
          "agentic_index": "number|null",
          "coding_index": "number|null",
          "intelligence_index": "number|null"
        },
        "design_arena": [
          {
            "arena": "string",
            "category": "string",
            "elo": "number",
            "rank": "number",
            "win_rate": "number"
          }
        ]
      },

      "knowledge_cutoff": "string|null",
      "hugging_face_id": "string|null",
      "expiration_date": "string|null",
      "per_request_limits": "null|object"
    }
  ],
  "links": {
    "next": "string|null"
  },
  "total_count": "number"
}


 */
