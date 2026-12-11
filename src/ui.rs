use crate::buffer::Buffer;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout},
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, Paragraph, Wrap},
    DefaultTerminal, Frame,
};

pub fn run(mut buffer: Buffer) -> std::io::Result<()> {
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &mut buffer);
    ratatui::restore();
    result
}

fn event_loop(terminal: &mut DefaultTerminal, buffer: &mut Buffer) -> std::io::Result<()> {
    let mut message = String::new();
    let mut save_path: Option<String> = None;

    loop {
        terminal.draw(|frame| draw(frame, buffer, &message, save_path.as_deref()))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                if let Some(path) = save_path.as_mut() {
                    match key.code {
                        KeyCode::Esc => {
                            save_path = None;
                            message = "Save canceled".to_owned();
                        }
                        KeyCode::Enter => {
                            let path = path.trim().to_owned();
                            if path.is_empty() {
                                message = "Filename cannot be empty".to_owned();
                            } else {
                                match buffer.save_as(&path) {
                                    Ok(_) => {
                                        message = format!("Created {}", path);
                                        save_path = None;
                                    }
                                    Err(error) => {
                                        message = format!("Create failed: {error}");
                                    }
                                }
                            }
                        }
                        KeyCode::Backspace => {
                            path.pop();
                        }
                        KeyCode::Char(character) => {
                            if !key.modifiers.contains(KeyModifiers::CONTROL) {
                                path.push(character);
                            }
                        }
                        _ => {}
                    }
                    continue;
                }

                message.clear();

                let should_quit = key.code == KeyCode::Esc
                    || (key.code == KeyCode::Char('q')
                        && key.modifiers.contains(KeyModifiers::CONTROL))
                    || (key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL));

                if should_quit {
                    break;
                }

                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    match key.code {
                        KeyCode::Char('n' | 'N') => {
                            *buffer = Buffer::default();
                            message = "New file — no file open. Press Ctrl+S to create a file"
                                .to_owned();
                        }
                        KeyCode::Char('s') => {
                            if let Some(path) = buffer.file_path() {
                                let path = path.to_path_buf();
                                match buffer.save() {
                                    Ok(_) => message = format!("Saved {}", path.display()),
                                    Err(error) => message = format!("Save failed: {error}"),
                                }
                            } else {
                                save_path = Some(String::new());
                            }
                        }
                        _ => {}
                    }
                    continue;
                }

                match key.code {
                    KeyCode::Char(character) => buffer.insert_char(character),
                    KeyCode::Enter => buffer.insert_newline(),
                    KeyCode::Backspace => buffer.delete_char_before_cursor(),
                    KeyCode::Delete => buffer.delete_char_at_cursor(),
                    KeyCode::Left => buffer.move_left(),
                    KeyCode::Right => buffer.move_right(),
                    KeyCode::Up => buffer.move_up(),
                    KeyCode::Down => buffer.move_down(),
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

fn draw(frame: &mut Frame, buffer: &Buffer, message: &str, save_path: Option<&str>) {
    let layout = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(0),
        Constraint::Length(3),
    ])
    .split(frame.area());

    let title_text = match buffer.file_path() {
        Some(path) => path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("No file open")
            .to_owned(),
        None => "No file open — Untitled".to_owned(),
    };
    let title = Paragraph::new(title_text)
        .style(Style::new().add_modifier(Modifier::BOLD))
        .block(Block::bordered().title("TBC's text editor"));
    frame.render_widget(title, layout[0]);

    let content = buffer
        .lines()
        .iter()
        .map(|line| Line::raw(line.as_str()))
        .collect::<Vec<_>>();
    let content = Paragraph::new(content)
        .block(Block::bordered())
        .wrap(Wrap { trim: false });
    frame.render_widget(content, layout[1]);

    let footer_text = match save_path {
        Some(path) => format!("Create file: {path}"),
        None if message.is_empty() => {
            "Ctrl+N new file | Ctrl+S save | Esc/Ctrl+Q quit".to_owned()
        }
        None => message.to_owned(),
    };
    let footer = Paragraph::new(footer_text).block(Block::bordered().title("Controls"));
    frame.render_widget(footer, layout[2]);
}
