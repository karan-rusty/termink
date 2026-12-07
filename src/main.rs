mod canvas;
use std::io;

use crate::canvas::Canvas;
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Margin, Position},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::Block,
};

const CANVAS_WIDTH: u16 = 60;
const CANVAS_HEIGHT: u16 = 20;

struct App {
    running: bool,
    cursor: Position,
    canvas: Canvas,
    pen_down: bool,
    message: String,
}

impl App {
    fn new() -> Self {
        Self {
            running: true,
            cursor: Position::new(0, 0),
            canvas: Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT),
            pen_down: false,
            message: String::new(),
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

    fn move_cursor(&mut self, dx: i32, dy: i32) {
        let x = (self.cursor.x as i32 + dx).clamp(0, self.canvas.width as i32 - 1);
        let y = (self.cursor.y as i32 + dy).clamp(0, self.canvas.height as i32 - 1);
        self.cursor = Position::new(x as u16, y as u16);
        if self.pen_down {
            self.paint();
        }
    }

    /// paint the cell under the cursor.
    fn paint(&mut self) {
        self.canvas.set(self.cursor.x, self.cursor.y, '#');
    }

    fn erase(&mut self) {
        self.canvas.set(self.cursor.x, self.cursor.y, ' ');
    }

    /// canvas to drawing.txt
    fn save(&mut self) {
        self.message = match std::fs::write("drawing.txt", self.canvas.to_text()) {
            Ok(()) => "saved drawing.txt".to_string(),
            Err(err) => format!("could not save: {err}"),
        };
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area();
        // everything inside the 1-cell border
        let inner = area.inner(Margin::new(1, 1));

        let mut block = Block::bordered()
            .title(" termink ")
            .title(Line::from(format!(" {}, {} ", self.cursor.x, self.cursor.y)).right_aligned())
            .title_bottom(
                Line::from(" arrows/hjkl move · space paint · x erase · p pen · s save · q quit ")
                    .right_aligned(),
            );
        if self.pen_down {
            block = block.title(Line::styled(
                " pen down ",
                Style::new().add_modifier(Modifier::REVERSED),
            ));
        }

        if !self.message.is_empty() {
            block = block.title_bottom(Line::from(format!(" {} ", self.message)));
        }
        frame.render_widget(block, area);

        let buf = frame.buffer_mut();
        for y in 0..self.canvas.height {
            for x in 0..self.canvas.width {
                let pos = Position::new(inner.x + x, inner.y + y);
                if !inner.contains(pos) {
                    continue;
                }
                match self.canvas.get(x, y) {
                    ' ' => buf[pos].set_char('·').set_fg(Color::DarkGray),
                    ch => buf[pos].set_char(ch),
                };
            }
        }
        let cursor = Position::new(inner.x + self.cursor.x, inner.y + self.cursor.y);
        if inner.contains(cursor) {
            buf[cursor].set_style(Style::new().add_modifier(Modifier::REVERSED));
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            self.handle_key(key.code);
        }
        Ok(())
    }

    fn handle_key(&mut self, code: KeyCode) {
        self.message.clear();
        match code {
            KeyCode::Char('q') => self.running = false,
            KeyCode::Char(' ') => self.paint(),
            KeyCode::Char('x') => self.erase(),
            KeyCode::Char('s') => self.save(),
            KeyCode::Char('p') => {
                self.pen_down = !self.pen_down;
                if self.pen_down {
                    self.paint();
                }
            }
            KeyCode::Left | KeyCode::Char('h') => self.move_cursor(-1, 0),
            KeyCode::Down | KeyCode::Char('j') => self.move_cursor(0, 1),
            KeyCode::Up | KeyCode::Char('k') => self.move_cursor(0, -1),
            KeyCode::Right | KeyCode::Char('l') => self.move_cursor(1, 0),
            _ => {}
        }
    }
}

fn main() -> std::io::Result<()> {
    let mut app = App::new();
    if let Ok(text) = std::fs::read_to_string("drawing.txt") {
        app.canvas = Canvas::from_text(CANVAS_WIDTH, CANVAS_HEIGHT, &text);
    }
    ratatui::run(|terminal| app.run(terminal))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut App, keys: &str) {
        for ch in keys.chars() {
            app.handle_key(KeyCode::Char(ch));
        }
    }

    #[test]
    fn cursor_stays_on_the_canvas() {
        let mut app = App::new();

        app.handle_key(KeyCode::Left);
        app.handle_key(KeyCode::Up);
        assert_eq!(app.cursor, Position::new(0, 0));

        for _ in 0..100 {
            app.handle_key(KeyCode::Right);
            app.handle_key(KeyCode::Down);
        }
        assert_eq!(
            app.cursor,
            Position::new(CANVAS_WIDTH - 1, CANVAS_HEIGHT - 1)
        );
    }

    #[test]
    fn pen_paints_while_moving() {
        let mut app = App::new();

        press(&mut app, "pll");
        assert_eq!(app.canvas.get(0, 0), '#');
        assert_eq!(app.canvas.get(1, 0), '#');
        assert_eq!(app.canvas.get(2, 0), '#');

        press(&mut app, "pl");
        assert_eq!(app.canvas.get(3, 0), ' ');
    }

    #[test]
    fn x_erases_only_the_cell_under_the_cursor() {
        let mut app = App::new();
        press(&mut app, " l h");
        assert_eq!(app.canvas.get(0, 0), '#');
        assert_eq!(app.canvas.get(1, 0), '#');

        press(&mut app, "x");
        assert_eq!(app.canvas.get(0, 0), ' ');
        assert_eq!(app.canvas.get(1, 0), '#');
    }

    #[test]
    fn q_quits() {
        let mut app = App::new();
        assert!(app.running);
        press(&mut app, "q");
        assert!(!app.running);
    }

    #[test]
    fn message_goes_away_on_the_next_key() {
        let mut app = App::new();
        app.message = "saved drawing.txt".to_string();
        press(&mut app, "l");
        assert_eq!(app.message, "");
    }
}
