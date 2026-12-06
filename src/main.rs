use std::io;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::Alignment,
    style::Style,
    widgets::{Block, Paragraph},
};

struct App {
    running: bool,
    cursor_x: u16,
    cursor_y: u16,
}

impl App {
    fn new() -> Self {
        Self {
            running: true,
            cursor_x: 0,
            cursor_y: 0,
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

    fn draw(&self, frame: &mut Frame) {
        let block = Block::bordered().title(" termink ");
        let text = Paragraph::new("Hello  Press q to quit.")
            .alignment(Alignment::Center)
            .block(block);
        frame.render_widget(text, frame.area());

        // draw the cursor on top of everything else
        frame
            .buffer_mut()
            .set_string(self.cursor_x, self.cursor_y, "@", Style::new());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                return Ok(());
            }
            match key.code {
                KeyCode::Char('q') => self.running = false,
                KeyCode::Left => self.cursor_x -= self.cursor_x.saturating_sub(1),
                KeyCode::Right => self.cursor_x -= 1,
                KeyCode::Up => self.cursor_y = self.cursor_y.saturating_sub(1),
                KeyCode::Down => self.cursor_y += 1,
                _ => {}
            }
        }
        Ok(())
    }
}

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| App::new().run(terminal))
}
