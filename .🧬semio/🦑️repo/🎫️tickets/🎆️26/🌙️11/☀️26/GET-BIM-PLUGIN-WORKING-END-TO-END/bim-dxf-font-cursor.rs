
/// 🧵️ A scalar cursor that visits a text one character or one glyph stroke per turn.
///
/// The caller must pass the same text on every turn. It owns no text or heap allocation,
/// so it can be dropped on cancellation while the caller retains the decoded section.
#[derive(Clone, Copy, Debug)]
pub struct StrokeCursor {
    phase: u8,
    scan: usize,
    line_start: usize,
    line_end: usize,
    at_byte: usize,
    rows: usize,
    row: usize,
    stroke: usize,
    width: f64,
    at: f64,
    rise: f64,
    stretch: f64,
    start: f64,
}

impl StrokeCursor {
    /// 🌱️ Starts a traversal without scanning the text.
    pub fn new() -> Self {
        Self { phase: 0, scan: 0, line_start: 0, line_end: 0, at_byte: 0, rows: 1, row: 0, stroke: 0, width: 0.0, at: 0.0, rise: 0.0, stretch: 1.0, start: 0.0 }
    }

    /// 👣️ Processes one character or emits one stroke; returns true once all lines are complete.
    pub fn step(&mut self, text: &Text, visit: &mut dyn FnMut(&[P])) -> bool {
        if self.phase == 3 { return true; }
        if self.phase == 0 {
            if let Some(ch) = text.text[self.scan..].chars().next() {
                self.scan += ch.len_utf8();
                self.rows += usize::from(ch == '\n');
            } else {
                let last = -(self.rows as f64 - 1.0) * LINE_DISTANCE;
                self.rise = match text.anchor / 4 { 0 => 0.0, 1 => DESCENT - last, 2 => -(1.0 + last) / 2.0, _ => -1.0 };
                self.phase = 1;
                self.scan = 0;
            }
            return false;
        }
        if self.phase == 1 {
            match text.text[self.scan..].chars().next() {
                Some(ch) if ch != '\n' => {
                    self.scan += ch.len_utf8();
                    if ch != '\r' { self.width += pen(glyph(ch)); }
                }
                _ => {
                    self.line_end = self.scan;
                    self.at_byte = self.line_start;
                    self.at = 0.0;
                    self.stretch = if text.fit > 0.0 && self.width > 0.0 { f64::from(text.fit) / self.width } else { 1.0 };
                    self.start = -f64::from(text.anchor % 4).min(2.0) / 2.0 * self.width * self.stretch;
                    self.phase = 2;
                }
            }
            return false;
        }
        if self.at_byte == self.line_end {
            if self.line_end == text.text.len() {
                self.phase = 3;
                return true;
            }
            self.row += 1;
            self.line_start = self.line_end + 1;
            self.scan = self.line_start;
            self.width = 0.0;
            self.phase = 1;
            return false;
        }
        let ch = text.text[self.at_byte..].chars().next().expect("cursor on character boundary");
        if ch == '\r' {
            self.at_byte += ch.len_utf8();
            return false;
        }
        let glyph = glyph(ch);
        if let Some(stroke) = glyph.strokes.get(self.stroke) {
            let [a, b, c, d, e, f] = text.matrix;
            let points: Vec<P> = stroke.iter().map(|p| {
                let x = self.start + self.stretch * (self.at + (p[0] + 1.0) * UNIT);
                let y = self.rise - self.row as f64 * LINE_DISTANCE + p[1] * UNIT;
                [a * x + c * y + e, b * x + d * y + f]
            }).collect();
            visit(&points);
            self.stroke += 1;
        }
        if self.stroke == glyph.strokes.len() {
            self.at += pen(glyph);
            self.at_byte += ch.len_utf8();
            self.stroke = 0;
        }
        false
    }
}

impl Default for StrokeCursor {
    fn default() -> Self { Self::new() }
}
