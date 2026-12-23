//! ↩️ Break opportunities and greedy line filling over styled spans, measured by a caller.
//!
//! @see 📜️ <https://www.unicode.org/reports/tr14/> whose common classes the opportunities follow.

use crate::markdown::Span;

/// 🧩️ Unbreakable text of one style.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub code: bool,
}

/// 🔤️ The text between two break opportunities.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Word {
    pub pieces: Vec<Piece>,
    pub space: bool,
    pub hard: bool,
}

/// ✂️ Cuts spans at every place a line may end.
pub fn words(spans: &[Span]) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    let mut word = Word::default();
    let mut before = [' ', ' '];
    let finish = |word: &mut Word, words: &mut Vec<Word>| {
        if !word.pieces.is_empty() {
            words.push(std::mem::take(word));
        }
    };
    for span in spans {
        for c in span.text.chars() {
            if c == '\n' {
                finish(&mut word, &mut words);
                if let Some(last) = words.last_mut() {
                    last.hard = true;
                }
            } else if c.is_whitespace() && !matches!(c, '\u{a0}' | '\u{2007}' | '\u{202f}') {
                finish(&mut word, &mut words);
                if let Some(last) = words.last_mut() {
                    last.space = true;
                }
            } else if c == '\u{200b}' || c == '\u{ad}' {
                finish(&mut word, &mut words);
            } else if !c.is_control() {
                if breaks_between(before, c) {
                    finish(&mut word, &mut words);
                }
                match word.pieces.last_mut() {
                    Some(last) if (last.bold, last.italic, last.code) == (span.bold, span.italic, span.code) => last.text.push(c),
                    _ => word.pieces.push(Piece { text: c.into(), bold: span.bold, italic: span.italic, code: span.code }),
                }
            }
            before = [before[1], c];
        }
    }
    finish(&mut word, &mut words);
    words
}

fn breaks_between([first, left]: [char; 2], right: char) -> bool {
    if left.is_whitespace() || joins(right) {
        return false;
    }
    let hyphen = matches!(left, '-' | '\u{2010}') && first.is_alphanumeric() && right.is_alphabetic();
    let dash = matches!(left, '–' | '—') && right.is_alphanumeric();
    let ideograph = (wide(left) || wide(right)) && !opens(left) && !closes(right) && !matches!(left, '\u{a0}' | '\u{2060}') && !matches!(right, '\u{a0}' | '\u{2060}');
    hyphen || dash || ideograph
}

fn wide(c: char) -> bool {
    matches!(u32::from(c), 0x2e80..=0x4dbf | 0x4e00..=0xa4cf | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xff00..=0xff60 | 0xffe0..=0xffe6 | 0x20000..=0x3ffff)
}

fn opens(c: char) -> bool {
    "([{（［｛「『【〈《〔“‘".contains(c)
}

fn closes(c: char) -> bool {
    ")]}.,:;!?、。，．・：；？！）］｝」』】〉》〕”’…ー々ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮヵヶ".contains(c)
}

fn joins(c: char) -> bool {
    matches!(u32::from(c), 0x300..=0x36f | 0x1ab0..=0x1aff | 0x1dc0..=0x1dff | 0x200d | 0x20d0..=0x20ff | 0x3099..=0x309a | 0xfe00..=0xfe0f | 0x1f3fb..=0x1f3ff | 0xe0020..=0xe007f)
}

/// 📍️ Byte offsets after each whole character cluster.
fn clusters(text: &str) -> Vec<usize> {
    let regional = |c: char| matches!(u32::from(c), 0x1f1e6..=0x1f1ff);
    let mut ends: Vec<usize> = Vec::new();
    let mut previous = None;
    let mut paired = false;
    for (at, c) in text.char_indices() {
        let pair = previous.is_some_and(regional) && regional(c) && !paired;
        if previous.is_some() && !joins(c) && previous != Some('\u{200d}') && !pair {
            ends.push(at);
        }
        paired = pair;
        previous = Some(c);
    }
    if !text.is_empty() {
        ends.push(text.len());
    }
    ends
}

/// 📏️ What the caller knows about widths.
pub trait Measure {
    /// 📏️ The width of a piece.
    fn piece(&mut self, piece: &Piece) -> f64;
    /// ␠️ The width of one space after a piece.
    fn space(&mut self, piece: &Piece) -> f64;
}

fn width(word: &Word, measure: &mut dyn Measure) -> f64 {
    word.pieces.iter().map(|piece| measure.piece(piece)).sum()
}

/// 📃️ One filled line: its words and their advances including the space that follows.
#[derive(Debug, Default)]
pub struct Line {
    pub words: Vec<(Word, f64, f64)>,
    pub width: f64,
    pub last: bool,
}

/// 🧭️ Where filling stands within the words of one block.
#[derive(Debug, Default)]
pub struct Cursor {
    at: usize,
    rest: Option<Word>,
}

impl Cursor {
    /// ✅️ Whether every word has been placed.
    pub fn done(&self, words: &[Word]) -> bool {
        self.rest.is_none() && self.at >= words.len()
    }

    /// 📃️ Takes words greedily while they fit `available`; a word wider than a whole line is cut between clusters.
    pub fn line(&mut self, words: &[Word], available: f64, measure: &mut dyn Measure) -> Line {
        let mut line = Line::default();
        let mut pending = 0.0;
        while !self.done(words) {
            let word = self.rest.take().unwrap_or_else(|| {
                self.at += 1;
                words[self.at - 1].clone()
            });
            let mut advance = width(&word, measure);
            let mut word = word;
            if line.width + pending + advance > available + 1e-6 {
                if !line.words.is_empty() {
                    self.rest = Some(word);
                    break;
                }
                let (head, tail) = split(&word, available, measure);
                if let Some(tail) = tail {
                    self.rest = Some(tail);
                    word = head;
                    advance = width(&word, measure);
                }
            }
            let space = if word.space { word.pieces.last().map_or(0.0, |piece| measure.space(piece)) } else { 0.0 };
            line.width += pending + advance;
            pending = space;
            let stop = word.hard || self.rest.is_some();
            line.last = word.hard && self.rest.is_none();
            line.words.push((word, advance, space));
            if stop {
                break;
            }
        }
        line.last |= self.done(words);
        line
    }
}

fn split(word: &Word, available: f64, measure: &mut dyn Measure) -> (Word, Option<Word>) {
    let text: String = word.pieces.iter().map(|piece| piece.text.as_str()).collect();
    let ends = clusters(&text);
    if ends.len() < 2 {
        return (word.clone(), None);
    }
    let mut fits = 1;
    let mut over = ends.len();
    let mut probe = 2;
    while probe < over {
        if width(&cut(word, ends[probe - 1]).0, measure) <= available + 1e-6 {
            fits = probe;
            probe *= 2;
        } else {
            over = probe;
        }
    }
    while over - fits > 1 {
        let middle = (fits + over) / 2;
        if width(&cut(word, ends[middle - 1]).0, measure) <= available + 1e-6 {
            fits = middle;
        } else {
            over = middle;
        }
    }
    let (head, tail) = cut(word, ends[fits - 1]);
    (head, Some(tail))
}

fn cut(word: &Word, mut at: usize) -> (Word, Word) {
    let mut head = Word::default();
    let mut tail = Word { pieces: Vec::new(), space: word.space, hard: word.hard };
    for piece in &word.pieces {
        let split = at.min(piece.text.len());
        at -= split;
        for (part, target) in [(&piece.text[..split], &mut head.pieces), (&piece.text[split..], &mut tail.pieces)] {
            if !part.is_empty() {
                target.push(Piece { text: part.into(), ..*piece });
            }
        }
    }
    (head, tail)
}
