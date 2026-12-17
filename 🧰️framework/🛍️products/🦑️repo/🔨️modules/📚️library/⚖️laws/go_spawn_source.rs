//! 🐹️ Shared UTF-16 source spans for Go process observations.

use super::{ensure_open, utf16::{blank, skip_string, NEWLINE}, Cancelled};

pub(super) struct Source {
    pub(super) masked: Vec<u16>,
    pub(super) code: Vec<u16>,
    lines: Vec<usize>,
}

fn skip_rune(text: &[u16], start: usize) -> usize {
    let tail = &text[start + 1..];
    if tail.first() == Some(&u16::from(b'\\')) {
        tail.get(..tail.len().min(11)).and_then(|parts| parts.iter().skip(2).position(|part| *part == u16::from(b'\'')).map(|end| start + end + 4)).unwrap_or(start + 1)
    } else if tail.get(1) == Some(&u16::from(b'\'')) && tail[0] != u16::from(b'\'') {
        start + 3
    } else {
        start + 1
    }
}

impl Source {
    pub(super) fn new(text: &str, cancelled: &dyn Fn() -> bool) -> Result<Self, Cancelled> {
        let original: Vec<_> = text.encode_utf16().collect();
        let mut masked = original.clone();
        let mut code = original.clone();
        let mut at = 0;
        while let Some(&part) = original.get(at) {
            ensure_open(cancelled)?;
            let next = original.get(at + 1).copied();
            if part == u16::from(b'/') && next == Some(u16::from(b'/')) {
                let end = original[at..].iter().position(|part| *part == NEWLINE).map_or(original.len(), |width| at + width);
                blank(&mut masked[at..end]);
                blank(&mut code[at..end]);
                at = end;
            } else if part == u16::from(b'/') && next == Some(u16::from(b'*')) {
                let close = [u16::from(b'*'), u16::from(b'/')];
                let end = original[at + 2..].windows(2).position(|parts| parts == close).map_or(original.len(), |width| at + 4 + width);
                blank(&mut masked[at..end]);
                blank(&mut code[at..end]);
                at = end;
            } else if part == u16::from(b'\'') {
                at = skip_rune(&original, at);
            } else if part == u16::from(b'"') || part == u16::from(b'\x60') {
                let end = if part == u16::from(b'\x60') { original[at + 1..].iter().position(|next| *next == part).map_or(original.len(), |width| at + width + 2) } else { skip_string(&original, at) };
                if end > at + 1 {
                    blank(&mut code[at + 1..end - 1]);
                }
                at = end;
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
