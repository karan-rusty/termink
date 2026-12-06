use std::io;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Position},
    style::Style,
    widgets::{Block, Paragraph},
};

struct App {
    running: bool,
    /// Cursor position, relative to the inside of the border.
    cursor: Position,
}

impl App {
    fn new() -> Self {
        Self {
            running: true,
            cursor: Position::new(0, 0),
        }
    }

    /// Main loop: draw, wait for input, repeat.
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while self.running {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let block = Block::bordered().title(" termink ");
        let inner = block.inner(frame.area());
        let text = Paragraph::new("Hello  Press q to quit.")
            .alignment(Alignment::Center)
            .block(block);
        frame.render_widget(text, frame.area());

        // keep the cursor inside the border, even after the terminal shrinks
        self.cursor.x = self.cursor.x.min(inner.width.saturating_sub(1));
        self.cursor.y = self.cursor.y.min(inner.height.saturating_sub(1));

        // the cursor is relative to the inside of the border
        frame.buffer_mut().set_string(
            inner.x + self.cursor.x,
            inner.y + self.cursor.y,
            "@",
            Style::new(),
        );
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                return Ok(());
            }
            match key.code {
                KeyCode::Char('q') => self.running = false,
                KeyCode::Left | KeyCode::Char('h') => {
                    self.cursor.x = self.cursor.x.saturating_sub(1)
                }
                KeyCode::Down | KeyCode::Char('j') => self.cursor.y += 1,
                KeyCode::Up | KeyCode::Char('k') => self.cursor.y = self.cursor.y.saturating_sub(1),
                KeyCode::Right | KeyCode::Char('l') => self.cursor.x += 1,
                _ => {}
            }
        }
        Ok(())
    }
}

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| App::new().run(terminal))
}
