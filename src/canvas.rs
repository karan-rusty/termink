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
}
