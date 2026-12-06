use std::io;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Margin, Position, Rect},
    style::{Modifier, Style},
    text::Line,
    widgets::Block,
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
        let area = frame.area();
        // everything inside the 1-cell border
        let inner = area.inner(Margin::new(1, 1));

        // keep the cursor inside the border, even after the terminal shrinks
        self.cursor.x = self.cursor.x.min(inner.width.saturating_sub(1));
        self.cursor.y = self.cursor.y.min(inner.height.saturating_sub(1));

        let block = Block::bordered()
            .title(" brushbox ")
            .title_bottom(format!(" {}, {} ", self.cursor.x, self.cursor.y))
            .title_bottom(Line::from(" arrows/hjkl move · q quit ").right_aligned());
        frame.render_widget(block, area);

        let cell = Rect::new(inner.x + self.cursor.x, inner.y + self.cursor.y, 1, 1);
        frame
            .buffer_mut()
            .set_style(cell, Style::new().add_modifier(Modifier::REVERSED));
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
