// refactor: off-thread request handling (more in "asses feasibility of todo list" convo in omp)
use crossterm::event::{self, Event};

use ratatui::layout::{Constraint, Direction, Layout, Position};
use ratatui::style::Modifier;
use ratatui::widgets::{Block, Borders, List, ListState, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use tui_markdown::from_str;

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

#[derive(PartialEq, Clone, Copy, Eq)]
enum Screen {
    Chat,
    Models,
    ModelInfo,
    // no other screens exist but some sensible options are:
    // Settings,
    // ChatHistory,
}
#[derive(PartialEq, Clone, Copy, Eq)]
enum SortTypes {
    Date,
    Maker,
    Model,
}

impl std::fmt::Display for SortTypes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                SortTypes::Date => "Date",
                SortTypes::Maker => "Provider",
                SortTypes::Model => "Model",
            }
        )
    }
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
    follow: bool,

    // model picker stuff
    model_list: Vec<String>,
    list_state: ListState,
    list_index: Vec<usize>,
    current_sort: SortTypes,
    descending_sort: bool,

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

    let model_list_index: Vec<usize> = (0..pure_model_list.len()).collect();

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
        follow: true,
        current_sort: SortTypes::Date,
        descending_sort: true,
        list_index: model_list_index,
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

            if key.modifiers.contains(event::KeyModifiers::CONTROL)
                && key.code == event::KeyCode::Char('s')
            {
                if app.current_screen == Screen::Models {
                    if app.current_sort == SortTypes::Date {
                        app.current_sort = SortTypes::Maker;
                    } else if app.current_sort == SortTypes::Maker {
                        app.current_sort = SortTypes::Model;
                    } else if app.current_sort == SortTypes::Model {
                        app.current_sort = SortTypes::Date;
                    }
                    sort_array(&mut app);
                }
            }
            if key.modifiers.contains(event::KeyModifiers::CONTROL)
                && key.code == event::KeyCode::Char('d')
            {
                app.descending_sort = !app.descending_sort;
                sort_array(&mut app);
            }
            if key.modifiers.contains(event::KeyModifiers::CONTROL)
                && key.code == event::KeyCode::Char('n')
            {
                if app.current_screen == Screen::Models {
                    app.current_screen = Screen::ModelInfo;
                }
            }

            // single inputs - character input, end the session, backspace, arrows, etc...
            if app.current_screen == Screen::Chat {
                match key.code {
                    event::KeyCode::Char(c) => {
                        let byte_index = app
                            .input
                            .char_indices()
                            .nth(app.cursor_pos)
                            .map(|(b, _)| b)
                            .unwrap_or(app.input.len());
                        app.input.insert(byte_index, c);
                        app.cursor_pos += 1;
                    }
                    event::KeyCode::Left => {
                        app.cursor_pos = app.cursor_pos.saturating_sub(1);
                    }

                    event::KeyCode::Right => {
                        app.cursor_pos += 1;
                        app.cursor_pos = app.cursor_pos.clamp(0, app.input.chars().count());
                    }

                    event::KeyCode::Backspace => {
                        // cursor at start
                        if app.cursor_pos == app.input.chars().count() {
                            app.input.pop();
                            app.cursor_pos = app.cursor_pos.saturating_sub(1);
                        }
                        // cursor at end - sidesteps some logic magic
                        else if app.cursor_pos == 0 {
                        }
                        // cursor in the middle - not at the end or the start
                        else {
                            let byte_prev = app
                                .input
                                .char_indices()
                                .nth(app.cursor_pos - 1)
                                .map(|(b, _)| b)
                                .unwrap_or(0);
                            app.input.remove(byte_prev);
                            app.cursor_pos = app.cursor_pos.saturating_sub(1);
                        }
                    }

                    event::KeyCode::Up => {
                        app.follow = false;
                        app.scroll_offset = app.scroll_offset.saturating_sub(1);
                    }
                    event::KeyCode::Down => {
                        app.follow = false;
                        app.scroll_offset = app.scroll_offset.saturating_add(1);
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
                            app.model = app.model_list[app.list_index[index]].clone();
                        }
                        app.current_screen = Screen::Chat;
                    }

                    event::KeyCode::Esc => {
                        app.current_screen = Screen::Chat;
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
            let content_lines = Paragraph::new(from_str(&chat_as_string))
                .wrap(Wrap { trim: true })
                .line_count(inner_chat_area.width) as u16;

            let max_scroll = content_lines.saturating_sub(inner_chat_area.height);

            if app.follow {
                app.scroll_offset = max_scroll;
            } else {
                app.scroll_offset = app.scroll_offset.min(max_scroll);
            }

            frame.render_widget(
                Paragraph::new(from_str(&chat_as_string))
                    .block(chat_block)
                    .wrap(Wrap { trim: true })
                    .scroll((app.scroll_offset, 0)),
                layout[0],
            );

            if app.scroll_offset == max_scroll {
                app.follow = true;
            }

            let input_block = Block::new().borders(Borders::ALL).title("Input");

            let inner_input_area = input_block.clone().inner(layout[1]);
            frame.render_widget(
                Paragraph::new(app.input.as_str())
                    .block(input_block)
                    .wrap(Wrap { trim: true }),
                layout[1],
            );

            frame.render_widget(
                Paragraph::new(from_str("**Any alpha keys** - input | **Esc** - exit ber | **↓** - scroll down | **↑** - scroll up | **Ctrl+P** - select a different model | **↵ Enter** - send prompt | **←/→** - navigate input | **← Backspace** - delete"))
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
                .constraints(vec![
                    Constraint::Percentage(100),
                    Constraint::Length(4),
                    Constraint::Length(3),
                ])
                .split(frame.area());

            frame.render_stateful_widget(
                List::new(
                    app.list_index
                        .iter()
                        .map(|&i| app.model_list[i].clone())
                        .collect::<Vec<_>>(),
                )
                .highlight_style(Modifier::REVERSED)
                .highlight_symbol("> ")
                .block(Block::new().borders(Borders::ALL).title("Models")),
                layout[0],
                &mut app.list_state,
            );

            frame.render_widget(
                Paragraph::new(from_str("**↑** - select previous | **↓** - select next | **↵ Enter** - select model | **Ctrl+P** or **Esc** - return to chat | **Ctrl+N** - show model info | **Ctrl+S** - Cycle sort options: Date, Lab, Model | **Ctrl+D** - flip between descending and ascending sort"))
                    .block(Block::new().borders(Borders::ALL).title("Keybinds"))
                    .wrap(Wrap { trim: true }),
                layout[1],
            );

            let sorts = format!(
                "By {} / {}",
                app.current_sort,
                if app.descending_sort {
                    "Descending"
                } else {
                    "Ascending"
                }
            );

            frame.render_widget(
                Paragraph::new(from_str(&sorts)).block(
                    Block::new()
                        .borders(Borders::ALL)
                        .title("Sort type / Descending or Ascending"),
                ),
                layout[2],
            );
        }
        Screen::ModelInfo => {
            let info_about_model = app.model_json_info["data"]
                [app.list_index[app.list_state.selected().unwrap()]]
            .clone();

            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints(vec![Constraint::Percentage(95), Constraint::Length(3)])
                .split(frame.area());

            let in_price: f64 = match info_about_model["pricing"]["prompt"]
                .as_str()
                .unwrap_or("0.0")
                .parse::<f64>()
            {
                Ok(num) => num * 1000000.0,
                Err(_err) => 0.0,
            };

            let out_price: f64 = match info_about_model["pricing"]["completion"]
                .as_str()
                .unwrap_or("0.0")
                .parse::<f64>()
            {
                Ok(num) => num * 1000000.0,
                Err(_err) => 0.0,
            };

            let basics = format!(
"# Basics \n
- **Name:** {} \n
- **ID:** {} \n
- **Released on:** {} \n
- **Description:** {} \n
- **Context length:** {} \n
___ \n
# Pricing \n
- {:.3}$ / {:.3}$ (In/Out per 1M tokens) \n
___ \n
# Reasoning (coming soon!) \n
- **Supported efforts:** {} \n",
                info_about_model["name"].as_str().unwrap_or(""),
                info_about_model["id"].as_str().unwrap_or(""),
                chrono::DateTime::from_timestamp_secs(
                    info_about_model["created"].as_i64().unwrap_or(0)
                )
                .unwrap()
                .format("%Y-%m-%d"),
                info_about_model["description"].as_str().unwrap_or(""),
                info_about_model["context_length"].as_i64().unwrap_or(0),
                in_price,
                out_price,
                info_about_model["reasoning"]["supported_efforts"].as_array().unwrap_or(&vec![Value::from("Reasoning is not supported on this model. If you wish to use it, try a different model!")]).iter().map(|val| val.as_str().unwrap_or("Reasoning is not supported on this model. If you wish to use it, try a different model!")).rev().collect::<Vec<_>>().join(", ")
            );

            let paragraph = from_str(&basics);

            frame.render_widget(
                Paragraph::new(paragraph)
                    .block(Block::new().borders(Borders::ALL).title("Model info"))
                    .wrap(Wrap { trim: true }),
                layout[0],
            );

            frame.render_widget(
                Paragraph::new(from_str(
                    "**Esc** - return to model list | **Ctrl+P** - return to chat",
                ))
                .block(Block::new().borders(Borders::ALL).title("Keybinds"))
                .wrap(Wrap { trim: true }),
                layout[1],
            );
        }
    };
}

// helper functions so the code isnt a billion lines long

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
                        Some((_, model_name)) => model_name,
                        None => app.model.as_str(),
                    }
                }
            };

            format!("{}: {} \n", label, m.content)
        })
        .collect::<Vec<_>>()
        .join("\n");
    chat_as_string
}

fn sort_array(app: &mut App) {
    match app.current_sort {
        SortTypes::Date => {
            app.list_index.sort();
            if !app.descending_sort {
                app.list_index.reverse();
            }
        }

        SortTypes::Maker => {
            // OKAY DOENST ACTUALLY SORT BY MODEL MAKER BUT IM TIRED :(
            // app.list_index
            //     .sort_by(|a, b| app.model_list[*a].cmp(&app.model_list[*b]));
            // if !app.descending_sort {
            //     app.list_index.reverse();
            // }
            app.list_index.sort_by(|a, b| {
                let mut model1: &str = "";
                let mut model2: &str = "";
                let c = match app.model_list[*a].rsplit_once('/') {
                    Some((prov, model)) => {
                        model1 = model;
                        prov
                    }
                    None => app.model_list[*a].as_str(),
                };
                let d = match app.model_list[*b].rsplit_once('/') {
                    Some((prov, model)) => {
                        model2 = model;
                        prov
                    }
                    None => app.model_list[*b].as_str(),
                };
                if c != d {
                    c.cmp(d)
                } else if !(model1 == "") && !(model2 == "") {
                    model1.cmp(model2)
                } else {
                    c.cmp(d)
                }
            });
            if !app.descending_sort {
                app.list_index.reverse();
            }
        }

        SortTypes::Model => {
            app.list_index.sort_by(|a, b| {
                let c = match app.model_list[*a].rsplit_once('/') {
                    Some((_, model)) => model,
                    None => app.model_list[*a].as_str(),
                };
                let d = match app.model_list[*b].rsplit_once('/') {
                    Some((_, model)) => model,
                    None => app.model_list[*b].as_str(),
                };
                c.cmp(d)
            });
            if !app.descending_sort {
                app.list_index.reverse();
            }
        }
    }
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

// # long term TODOs/plan

// ## ez:
// feature: model list search
// bug: when a terminal window is too small the text gets cut off - fix or limit the terminal size (former the likelier fix that most harnesses do)

// ## med:
// bug: utf-8 character fix
// bug: after wrapping the cursor disappears :(
// feature: figure out some sort of way to make the input field expand to fit the text
// feature: settings screen

// ## hard:
// feature: response streaming
// feature: other providers

// ## scope creep:
// feature: make the ui more customisable (draggable, rearangable)
