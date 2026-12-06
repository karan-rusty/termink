use std::io;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::Alignment,
    widgets::{Block, Paragraph},
};

struct App {
    running: bool,
}

impl App {
    fn new() -> Self {
        Self { running: true }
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
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                self.running = false;
            }
        }
        Ok(())
    }
}

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| App::new().run(terminal))
}
