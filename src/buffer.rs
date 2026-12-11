use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buffer {
    lines: Vec<String>,
    cursor_row: usize,
    cursor_col: usize,
    file_path: Option<PathBuf>,
}

impl Default for Buffer {
    fn default() -> Self {
        Self {
            lines: vec![String::new()],
            cursor_row: 0,
            cursor_col: 0,
            file_path: None,
        }
    }
}

impl Buffer {
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path)?;
        let lines = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(str::to_owned).collect()
        };

        Ok(Self {
            lines,
            cursor_row: 0,
            cursor_col: 0,
            file_path: Some(path.to_path_buf()),
        })
    }

    pub fn save(&mut self) -> io::Result<()> {
        let path = self
            .file_path
            .as_ref()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No file path"))?
            .to_path_buf();
        self.save_as(path)
    }

    pub fn save_as(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        fs::write(path, self.text())?;
        self.file_path = Some(path.to_path_buf());
        Ok(())
    }

    pub fn file_path(&self) -> Option<&Path> {
        self.file_path.as_deref()
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn cursor(&self) -> (usize, usize) {
        (self.cursor_row, self.cursor_col)
    }

    pub fn insert_char(&mut self, character: char) {
        let line = &mut self.lines[self.cursor_row];
        let byte_col = line
            .char_indices()
            .nth(self.cursor_col)
            .map(|(index, _)| index)
            .unwrap_or(line.len());
        line.insert(byte_col, character);
        self.cursor_col += 1;
    }

    pub fn insert_newline(&mut self) {
        let line = &mut self.lines[self.cursor_row];
        let byte_col = line
            .char_indices()
            .nth(self.cursor_col)
            .map(|(index, _)| index)
            .unwrap_or(line.len());
        let remainder = line.split_off(byte_col);
        self.cursor_row += 1;
        self.lines.insert(self.cursor_row, remainder);
        self.cursor_col = 0;
    }

    pub fn delete_char_before_cursor(&mut self) {
        if self.cursor_col > 0 {
            let line = &mut self.lines[self.cursor_row];
            let byte_col = line
                .char_indices()
                .nth(self.cursor_col - 1)
                .map(|(index, _)| index)
                .unwrap_or(line.len());
            line.remove(byte_col);
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            let remainder = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].chars().count();
            self.lines[self.cursor_row].push_str(&remainder);
        }
    }

    pub fn delete_char_at_cursor(&mut self) {
        let line = &mut self.lines[self.cursor_row];
        if self.cursor_col < line.chars().count() {
            let byte_col = line
                .char_indices()
                .nth(self.cursor_col)
                .map(|(index, _)| index)
                .unwrap_or(line.len());
            line.remove(byte_col);
        } else if self.cursor_row + 1 < self.lines.len() {
            let remainder = self.lines.remove(self.cursor_row + 1);
            self.lines[self.cursor_row].push_str(&remainder);
        }
    }

    pub fn move_left(&mut self) {
        if self.cursor_col > 0 {
            self.cursor_col -= 1;
        } else if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.cursor_col = self.lines[self.cursor_row].chars().count();
        }
    }

    pub fn move_right(&mut self) {
        let line_len = self.lines[self.cursor_row].chars().count();
        if self.cursor_col < line_len {
            self.cursor_col += 1;
        } else if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
            self.cursor_col = 0;
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor_row > 0 {
            self.cursor_row -= 1;
            self.clamp_cursor_col();
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor_row + 1 < self.lines.len() {
            self.cursor_row += 1;
            self.clamp_cursor_col();
        }
    }

    fn clamp_cursor_col(&mut self) {
        self.cursor_col = self
            .cursor_col
            .min(self.lines[self.cursor_row].chars().count());
    }
}

#[cfg(test)]
mod tests {
    use super::Buffer;

    #[test]
    fn inserts_and_deletes_characters() {
        let mut buffer = Buffer::default();
        buffer.insert_char('h');
        buffer.insert_char('i');
        buffer.move_left();
        buffer.insert_char('!');

        assert_eq!(buffer.text(), "h!i");
        assert_eq!(buffer.cursor(), (0, 2));

        buffer.delete_char_before_cursor();
        assert_eq!(buffer.text(), "hi");
    }

    #[test]
    fn inserts_and_merges_lines() {
        let mut buffer = Buffer::default();
        buffer.insert_char('a');
        buffer.insert_char('b');
        buffer.move_left();
        buffer.insert_newline();

        assert_eq!(buffer.text(), "a\nb");
        buffer.move_up();
        buffer.delete_char_at_cursor();
        assert_eq!(buffer.text(), "\nb");
    }

    #[test]
    fn handles_unicode_cursor_positions() {
        let mut buffer = Buffer::default();
        buffer.insert_char('界');
        buffer.insert_char('!');
        buffer.move_left();

        assert_eq!(buffer.cursor(), (0, 1));
        buffer.delete_char_before_cursor();
        assert_eq!(buffer.text(), "!");
    }
}
