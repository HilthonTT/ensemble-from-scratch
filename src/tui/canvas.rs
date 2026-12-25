//! A grid of characters to draw on, and the panels and text that go on it.

pub type Color = (u8, u8, u8);

pub const ACCENT: Color = (152, 135, 239);
pub const GREY: Color = (140, 140, 140);
pub const INK: Color = (11, 11, 11);

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Style {
    pub text: Option<Color>,
    pub fill: Option<Color>,
    pub bold: bool,
}

pub const PLAIN: Style = Style {
    text: None,
    fill: None,
    bold: false,
};
pub const BOLD: Style = Style {
    bold: true,
    ..PLAIN
};
pub const SELECTED: Style = Style {
    text: Some(INK),
    fill: Some(ACCENT),
    bold: true,
};

pub fn colored(color: Color) -> Style {
    Style {
        text: Some(color),
        ..PLAIN
    }
}

pub fn filled(color: Color) -> Style {
    Style {
        text: Some(INK),
        fill: Some(color),
        bold: false,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Cell {
    symbol: char,
    style: Style,
}

/// A part of the screen, in columns and rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl Rect {
    /// The first rows, and what is left below them.
    pub fn split_top(self, height: usize) -> (Rect, Rect) {
        let height = height.min(self.height);
        let top = Rect { height, ..self };
        let rest = Rect {
            y: self.y + height,
            height: self.height - height,
            ..self
        };
        (top, rest)
    }

    /// The first columns, and what is left beside them.
    pub fn split_left(self, width: usize) -> (Rect, Rect) {
        let width = width.min(self.width);
        let left = Rect { width, ..self };
        let rest = Rect {
            x: self.x + width,
            width: self.width - width,
            ..self
        };
        (left, rest)
    }

    pub fn centered(self, width: usize, height: usize) -> Rect {
        let (width, height) = (width.min(self.width), height.min(self.height));
        Rect {
            x: self.x + (self.width - width) / 2,
            y: self.y + (self.height - height) / 2,
            width,
            height,
        }
    }
}

pub struct Canvas {
    pub area: Rect,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        let empty = Cell {
            symbol: ' ',
            style: PLAIN,
        };
        Canvas {
            area: Rect {
                x: 0,
                y: 0,
                width,
                height,
            },
            cells: vec![empty; width * height],
        }
    }

    /// Draws one character. Anything outside the screen is ignored.
    pub fn set(&mut self, x: usize, y: usize, symbol: char, style: Style) {
        if x < self.area.width && y < self.area.height {
            self.cells[y * self.area.width + x] = Cell { symbol, style };
        }
    }

    /// Writes text over what is there, keeping the colors below it.
    pub fn label(&mut self, x: usize, y: usize, text: &str) {
        for (i, symbol) in text.chars().enumerate() {
            if x + i < self.area.width && y < self.area.height {
                self.cells[y * self.area.width + x + i].symbol = symbol;
            }
        }
    }

    /// Writes one line in an area, shortened if needed. Returns the column after it.
    pub fn text(&mut self, area: Rect, row: usize, text: &str, style: Style) -> usize {
        self.spans(area, row, &[(text, style)])
    }

    /// Like `text`, for pieces with their own styles.
    pub fn spans(&mut self, area: Rect, row: usize, pieces: &[(&str, Style)]) -> usize {
        if row >= area.height {
            return area.x;
        }
        let end = area.x + area.width;
        let length: usize = pieces.iter().map(|(text, _)| text.chars().count()).sum();
        let symbols = pieces
            .iter()
            .flat_map(|(text, style)| text.chars().map(|symbol| (symbol, *style)));

        let mut x = area.x;
        for (symbol, style) in symbols.take(area.width) {
            let cut = length > area.width && x + 1 == end;
            self.set(x, area.y + row, if cut { '…' } else { symbol }, style);
            x += 1;
        }
        x
    }

    pub fn clear(&mut self, area: Rect) {
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                self.set(x, y, ' ', PLAIN);
            }
        }
    }

    /// Draws a border with a title, and a note on the right. Returns the space inside.
    pub fn panel(&mut self, area: Rect, title: &str, note: &str) -> Rect {
        self.border(area, ['╭', '╮', '╰', '╯', '─', '│'], colored(GREY));
        let top = Rect {
            x: area.x + 2,
            width: area.width.saturating_sub(4),
            ..area
        };
        let end = self.text(top, 0, &format!(" {title} "), BOLD);
        let note = format!(" {note} ");
        let length = note.chars().count();
        // The note only shows when there is room next to the title.
        if length > 2 && end + length < top.x + top.width {
            let right = top.split_left(top.width - length).1;
            self.text(right, 0, &note, colored(GREY));
        }
        Rect {
            x: area.x + 1,
            y: area.y + 1,
            width: area.width.saturating_sub(2),
            height: area.height.saturating_sub(2),
        }
    }

    /// Draws a border from its four corners, and its horizontal and vertical line.
    pub fn border(&mut self, area: Rect, symbols: [char; 6], style: Style) {
        let [top_left, top_right, bottom_left, bottom_right, across, down] = symbols;
        let (right, bottom) = (area.x + area.width - 1, area.y + area.height - 1);
        for x in area.x..=right {
            self.set(x, area.y, across, style);
            self.set(x, bottom, across, style);
        }
        for y in area.y..=bottom {
            self.set(area.x, y, down, style);
            self.set(right, y, down, style);
        }
        self.set(area.x, area.y, top_left, style);
        self.set(right, area.y, top_right, style);
        self.set(area.x, bottom, bottom_left, style);
        self.set(right, bottom, bottom_right, style);
    }

    /// What to send to the terminal to get from the previous screen to this one.
    pub fn changes(&self, before: Option<&Canvas>) -> String {
        let before = before.filter(|before| before.area == self.area);
        let mut out = String::new();
        if before.is_none() {
            out += "\x1b[0m\x1b[2J";
        }

        let mut style = None;
        let mut cursor = None;
        for (i, cell) in self.cells.iter().enumerate() {
            if before.is_some_and(|before| before.cells[i] == *cell) {
                continue;
            }
            let (x, y) = (i % self.area.width, i / self.area.width);
            if cursor != Some((x, y)) {
                out += &format!("\x1b[{};{}H", y + 1, x + 1);
            }
            if style != Some(cell.style) {
                out += &style_code(cell.style);
                style = Some(cell.style);
            }
            out.push(cell.symbol);
            cursor = Some((x + 1, y));
        }
        out
    }
}

fn style_code(style: Style) -> String {
    let mut code = "\x1b[0".to_string();
    if style.bold {
        code += ";1";
    }
    if let Some((r, g, b)) = style.text {
        code += &format!(";38;2;{r};{g};{b}");
    }
    if let Some((r, g, b)) = style.fill {
        code += &format!(";48;2;{r};{g};{b}");
    }
    code + "m"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_changes_are_sent() {
        let mut before = Canvas::new(10, 2);
        before.text(before.area, 0, "same", PLAIN);
        let mut after = Canvas::new(10, 2);
        after.text(after.area, 0, "same", PLAIN);
        assert_eq!(after.changes(Some(&before)), "");

        after.set(3, 1, 'x', PLAIN);
        assert_eq!(after.changes(Some(&before)), "\x1b[2;4H\x1b[0mx");
    }

    #[test]
    fn long_text_is_shortened() {
        let mut canvas = Canvas::new(4, 1);
        canvas.text(canvas.area, 0, "dragon", PLAIN);
        let symbols: String = canvas.cells.iter().map(|cell| cell.symbol).collect();
        assert_eq!(symbols, "dra…");
    }
}
