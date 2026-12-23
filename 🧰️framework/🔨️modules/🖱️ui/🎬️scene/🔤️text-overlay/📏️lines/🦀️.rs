//! 📏️ Engine line stops built from placed glyph clusters, and offsets carried across a changed value.
use super::{TextOverlayLine, TextOverlayStop};

/// 🧱️ One placed cluster: its byte range in the value, the line it sits on, the line's box in that box's local frame, and
/// the pen position `x` of its leading edge and `advance`. `frame` `[ox, oy, tx, ty]` maps local `(x, top)` into field space
/// as `(ox, oy) + x·t + top·n`; without one the stops stay straight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextOverlayCluster {
    pub start: usize,
    pub end: usize,
    pub line: (usize, usize),
    pub x: f64,
    pub advance: f64,
    pub top: f64,
    pub height: f64,
    pub frame: Option<[f64; 4]>,
}

struct Lines<'a> {
    value: &'a str,
    seen: (usize, u32),
    lines: Vec<TextOverlayLine>,
}

impl Lines<'_> {
    fn units(&mut self, byte: usize) -> u32 {
        if byte < self.seen.0 {
            self.seen = (0, 0);
        }
        self.seen.1 += self.value[self.seen.0..byte].encode_utf16().count() as u32;
        self.seen.0 = byte;
        self.seen.1
    }

    fn stop(&mut self, cluster: &TextOverlayCluster, byte: usize, x: f64, top: f64) {
        let offset = self.units(byte);
        let frame = cluster.frame.map(|[ox, oy, tx, ty]| [ox + x * tx - top * ty, oy + x * ty + top * tx, tx, ty]);
        let Some(line) = self.lines.last_mut() else { return };
        if line.stops.last().is_none_or(|last| last.offset < offset) {
            line.stops.push(TextOverlayStop { offset, x, frame });
        }
    }

    fn open(&mut self, cluster: &TextOverlayCluster, byte: usize, x: f64, top: f64) {
        self.lines.push(TextOverlayLine { top, height: cluster.height, stops: Vec::new() });
        self.stop(cluster, byte, x, top);
    }

    /// ↩️ One empty line at `x` for each break in `bytes`, stacked under `top`, each starting behind its break.
    fn empties(&mut self, like: &TextOverlayCluster, bytes: std::ops::Range<usize>, x: f64, top: f64) {
        let value = self.value;
        for (row, at) in value[bytes.clone()].match_indices('\n').map(|(at, _)| bytes.start + at + 1).enumerate() {
            self.open(like, at, x, top + like.height * (row + 1) as f64);
        }
    }
}

/// 🧵️ The stops of `value` laid out as `clusters` in value order; `home` places an empty value and every line no glyph
/// starts.
pub fn text_overlay_lines(value: &str, clusters: &[TextOverlayCluster], home: TextOverlayCluster) -> Vec<TextOverlayLine> {
    let mut lines = Lines { value, seen: (0, 0), lines: Vec::new() };
    let mut previous: Option<TextOverlayCluster> = None;
    for &cluster in clusters.iter().filter(|cluster| !value[cluster.start..cluster.end].starts_with('\n')) {
        match previous {
            None if value[..cluster.start].contains('\n') => {
                lines.open(&home, 0, home.x, home.top);
                let before = value[..cluster.start].rfind('\n').unwrap_or(0);
                lines.empties(&home, 0..before, home.x, home.top);
                lines.open(&cluster, cluster.start, cluster.x, cluster.top);
            }
            None => lines.open(&cluster, cluster.start, cluster.x, cluster.top),
            Some(last) if last.line != cluster.line => {
                let gap = &value[last.end..cluster.start];
                match gap.find('\n') {
                    Some(at) => {
                        lines.stop(&last, last.end + at, last.x + last.advance, last.top);
                        let before = last.end + gap.rfind('\n').unwrap_or(at);
                        lines.empties(&last, last.end..before, home.x, last.top);
                    }
                    None => lines.stop(&last, cluster.start, last.x + last.advance, last.top),
                }
                lines.open(&cluster, cluster.start, cluster.x, cluster.top);
            }
            Some(_) => lines.stop(&cluster, cluster.start, cluster.x, cluster.top),
        }
        previous = Some(cluster);
    }
    match previous {
        Some(last) => {
            let end = value[last.end..].find('\n').map_or(value.len(), |at| last.end + at);
            lines.stop(&last, end, last.x + last.advance, last.top);
            lines.empties(&last, last.end..value.len(), home.x, last.top);
        }
        None => {
            lines.open(&home, 0, home.x, home.top);
            lines.empties(&home, 0..value.len(), home.x, home.top);
        }
    }
    lines.lines
}

/// 🚚️ Where a UTF-16 offset of `before` lands in `after`: kept ahead of the change, shifted behind it, else the change's end.
pub fn text_overlay_carry(before: &str, after: &str, offset: u32) -> u32 {
    let (before, after): (Vec<u16>, Vec<u16>) = (before.encode_utf16().collect(), after.encode_utf16().collect());
    let prefix = before.iter().zip(&after).take_while(|(a, b)| a == b).count();
    let suffix = before[prefix..].iter().rev().zip(after[prefix..].iter().rev()).take_while(|(a, b)| a == b).count();
    let at = (offset as usize).min(before.len());
    let carried = if at <= prefix { at } else if at >= before.len() - suffix { at + after.len() - before.len() } else { after.len() - suffix };
    carried as u32
}
