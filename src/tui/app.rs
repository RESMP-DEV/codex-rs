//! Terminal UI application

use ratatui::{
    crossterm::event::{self, KeyCode, KeyEvent, KeyEventKind},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};
use anyhow::Result;

/// TUI application state
pub struct App {
    /// Should quit
    pub should_quit: bool,

    /// Input buffer
    input: String,

    /// Chat history
    messages: Vec<Message>,

    /// Current mode
    mode: Mode,
}

/// Application mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Normal mode
    Normal,

    /// Insert mode (editing input)
    Insert,
}

/// Chat message
#[derive(Debug, Clone)]
struct Message {
    /// Sender role
    role: String,

    /// Message content
    content: String,
}

impl App {
    /// Create a new TUI app
    pub fn new() -> Self {
        App {
            should_quit: false,
            input: String::new(),
            messages: Vec::new(),
            mode: Mode::Normal,
        }
    }

    /// Run the TUI
    pub fn run(&mut self) -> Result<()> {
        let mut terminal = ratatui::init();

        // Set up panic handler to restore terminal
        let original_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |panic_info| {
            ratatui::restore();
            original_hook(panic_info);
        }));

        let result = self.run_inner(&mut terminal);

        ratatui::restore();

        result
    }

    /// Inner run loop
    fn run_inner(&mut self, terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>) -> Result<()> {
        loop {
            // Draw
            terminal.draw(|f| self.draw(f))?;

            // Handle events
            if event::poll(std::time::Duration::from_millis(100))? {
                if let event::Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        self.handle_key(key);
                    }
                }
            }

            if self.should_quit {
                break;
            }
        }

        Ok(())
    }

    /// Handle keyboard input
    fn handle_key(&mut self, key: KeyEvent) {
        match self.mode {
            Mode::Normal => match key.code {
                KeyCode::Char('i') => self.mode = Mode::Insert,
                KeyCode::Char('q') => self.should_quit = true,
                _ => {}
            },
            Mode::Insert => match key.code {
                KeyCode::Esc => self.mode = Mode::Normal,
                KeyCode::Enter => {
                    if !self.input.is_empty() {
                        self.messages.push(Message {
                            role: "user".into(),
                            content: self.input.clone(),
                        });
                        self.input.clear();
                        // In a full implementation, this would send to LLM
                    }
                }
                KeyCode::Char(c) => self.input.push(c),
                KeyCode::Backspace => {
                    self.input.pop();
                }
                _ => {}
            },
        }
    }

    /// Draw the UI
    fn draw(&self, f: &mut Frame) {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([Constraint::Min(0), Constraint::Length(3)].as_ref())
            .split(f.size());

        // Chat area
        let chat_text: Vec<Line> = self
            .messages
            .iter()
            .flat_map(|msg| {
                vec![
                    Line::from(format!("{}:", msg.role)).style(Style::default().add_modifier(Modifier::BOLD)),
                    Line::from(msg.content.clone()),
                    Line::from(""),
                ]
            })
            .collect();

        let chat = Paragraph::new(chat_text)
            .block(Block::bordered().title("Chat"))
            .wrap(Wrap { trim: false });

        f.render_widget(chat, chunks[0]);

        // Input area
        let input = Paragraph::new(self.input.as_str())
            .block(Block::bordered().title(format!("Input ({})", if self.mode == Mode::Insert { "INSERT" } else { "NORMAL - press 'i' to insert" })))
            .style(if self.mode == Mode::Insert {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default()
            });

        f.render_widget(input, chunks[1]);
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
