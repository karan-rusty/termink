use std::io;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Margin, Position, Rect},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::Block,
};

const CANVAS_WIDTH: u16 = 60;
const CANVAS_HEIGHT: u16 = 20;

struct Canvas {
    width: u16,
    height: u16,
    cells: Vec<char>,
}

impl Canvas {
    fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![' '; width as usize * height as usize],
        }
    }

    fn index(&self, x: u16, y: u16) -> usize {
        y as usize * self.width as usize + x as usize
    }

    fn get(&self, x: u16, y: u16) -> char {
        self.cells[self.index(x, y)]
    }

    fn set(&mut self, x: u16, y: u16, ch: char) {
        let i = self.index(x, y);
        self.cells[i] = ch;
    }
}

struct App {
    running: bool,
    /// Cursor position, relative to the inside of the border.
    cursor: Position,
    canvas: Canvas,
}

impl App {
    fn new() -> Self {
        Self {
            running: true,
            cursor: Position::new(0, 0),
            canvas: Canvas::new(CANVAS_WIDTH, CANVAS_HEIGHT),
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

        // keep the cursor on the cursor and inside the border
        let max_x = inner.width.min(self.canvas.width);
        let max_y = inner.height.min(self.canvas.height);
        self.cursor.x = self.cursor.x.min(max_x.saturating_sub(1));
        self.cursor.y = self.cursor.y.min(max_y.saturating_sub(1));

        let block = Block::bordered()
            .title(" termink ")
            .title(Line::from(format!(" {}, {} ", self.cursor.x, self.cursor.y)).right_aligned())
            .title_bottom(
                Line::from(" arrows/hjkl move · space paint · x erase · q quit ").right_aligned(),
            );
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
                KeyCode::Char(' ') => self.canvas.set(self.cursor.x, self.cursor.y, '#'),
                KeyCode::Char('x') => self.canvas.set(self.cursor.x, self.cursor.y, ' '),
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
