pub struct Canvas {
    pub width: u16,
    pub height: u16,
    cells: Vec<char>,
}

impl Canvas {
    pub fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![' '; width as usize * height as usize],
        }
    }

    fn index(&self, x: u16, y: u16) -> usize {
        y as usize * self.width as usize + x as usize
    }

    pub fn get(&self, x: u16, y: u16) -> char {
        self.cells[self.index(x, y)]
    }

    pub fn set(&mut self, x: u16, y: u16, ch: char) {
        let i = self.index(x, y);
        self.cells[i] = ch;
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for row in self.cells.chunks(self.width as usize) {
            text.extend(row);
            text.push('\n');
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_canvas_is_empty() {
        let canvas = Canvas::new(3, 2);
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(canvas.get(x, y), ' ');
            }
        }
    }

    #[test]
    fn set_changes_only_that_cell() {
        let mut canvas = Canvas::new(4, 2);
        canvas.set(3, 1, '#');
        assert_eq!(canvas.get(3, 1), '#');
        assert_eq!(canvas.cells.iter().filter(|&&c| c == '#').count(), 1);
    }

    #[test]
    fn to_text_has_one_line_per_row() {
        let mut canvas = Canvas::new(3, 2);
        canvas.set(0, 0, '#');
        canvas.set(2, 1, '#');
        assert_eq!(canvas.to_text(), "#  \n  #\n");
    }
}
