//! 🐍️ Python process call spans shared by the process-spawn laws.

use super::{ensure_open, utf16::{blank, quote, skip_string, NEWLINE}, Cancelled};

pub(super) struct Source {
    pub(super) masked: Vec<u16>,
    pub(super) code: Vec<u16>,
    lines: Vec<usize>,
}

impl Source {
    pub(super) fn new(text: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, Cancelled> {
        let original: Vec<_> = text.encode_utf16().collect();
        let mut masked = original.clone();
        let mut code = original.clone();
        let mut at = 0;
        while let Some(&part) = original.get(at) {
            ensure_open(cancelled)?;
            if part == u16::from(b'#') {
                let end = original[at..].iter().position(|part| *part == NEWLINE).map_or(original.len(), |width| at + width);
                blank(&mut masked[at..end]);
                blank(&mut code[at..end]);
                at = end;
            } else if quote(part) {
                let triple = [part; 3];
                if original[at..].starts_with(&triple) {
                    let end = original[at + 3..].windows(3).position(|row| row == triple).map_or(original.len(), |width| at + 6 + width);
                    blank(&mut masked[at..end]);
                    blank(&mut code[at..end]);
                    at = end;
                } else {
                    let end = skip_string(&original, at);
                    if end > at + 1 {
                        blank(&mut code[at + 1..end - 1]);
                    }
                    at = end;
                }
            } else {
                at += 1;
            }
        }
        let lines = original.iter().enumerate().filter_map(|(offset, part)| (*part == NEWLINE).then_some(offset)).collect();
        Ok(Self { masked, code, lines })
    }

    pub(super) fn line(&self, offset: usize) -> usize {
        self.lines.partition_point(|line| *line < offset) + 1
    }
}
