//! 🛤️ Outlines in local units: path data, the basic shapes, elliptical arcs as cubics and tight bounds.
//! @see https://www.w3.org/TR/SVG11/paths.html and https://www.w3.org/TR/SVG11/implnote.html#ArcImplementationNotes

use semio_s_artifact_layout_card::{CardPoint, CardSegment};
use std::f64::consts::{FRAC_PI_2, TAU};

const KAPPA: f64 = 0.552_284_749_830_793_4;
const LIMIT: f64 = 1e9;

/// 🔢️ Keeps a coordinate finite and bounded.
pub fn bounded(value: f64) -> f64 {
    if value.is_finite() { value.clamp(-LIMIT, LIMIT) } else { 0.0 }
}

/// ✂️ A cursor over numbers separated by white space or commas.
pub struct Numbers<'a> {
    text: &'a [u8],
    pub at: usize,
}

impl<'a> Numbers<'a> {
    /// 📥️ Starts at the front of `text`.
    pub fn new(text: &'a str) -> Self {
        Self { text: text.as_bytes(), at: 0 }
    }

    /// 👀️ The next byte after any separators.
    pub fn peek(&mut self) -> Option<u8> {
        while self.text.get(self.at).is_some_and(|byte| byte.is_ascii_whitespace() || *byte == b',') {
            self.at += 1;
        }
        self.text.get(self.at).copied()
    }

    /// 🔢️ The next number.
    pub fn number(&mut self) -> Option<f64> {
        self.peek()?;
        let start = self.at;
        let digit = |at: usize| self.text.get(at).is_some_and(u8::is_ascii_digit);
        let mut at = start;
        at += usize::from(matches!(self.text[at], b'+' | b'-'));
        let mut digits = 0;
        while digit(at) {
            (at, digits) = (at + 1, digits + 1);
        }
        if self.text.get(at) == Some(&b'.') {
            at += 1;
            while digit(at) {
                (at, digits) = (at + 1, digits + 1);
            }
        }
        if digits == 0 {
            return None;
        }
        if matches!(self.text.get(at), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(self.text.get(at + 1), Some(b'+' | b'-')));
            if digit(at + 1 + sign) {
                at += 1 + sign;
                while digit(at) {
                    at += 1;
                }
            }
        }
        self.at = at;
        std::str::from_utf8(&self.text[start..at]).ok()?.parse().ok().map(bounded)
    }

    fn flag(&mut self) -> Option<bool> {
        let flag = match self.peek()? {
            b'0' => false,
            b'1' => true,
            _ => return None,
        };
        self.at += 1;
        Some(flag)
    }

    fn pair(&mut self) -> Option<CardPoint> {
        Some([self.number()?, self.number()?])
    }
}

/// 📜️ Every number of a list, up to the first thing that is not one.
pub fn numbers(text: &str) -> Vec<f64> {
    let mut reader = Numbers::new(text);
    std::iter::from_fn(|| reader.number()).collect()
}

/// ✏️ Reads path data up to the first error, at most `limit` segments; the flag reports a cut.
pub fn parse(data: &str, limit: usize) -> (Vec<CardSegment>, bool) {
    let mut reader = Numbers::new(data);
    let mut out = Vec::new();
    let (mut at, mut start, mut command) = ([0.0; 2], [0.0; 2], 0u8);
    let (mut cubic, mut quad): (Option<CardPoint>, Option<CardPoint>) = (None, None);
    while let Some(next) = reader.peek() {
        if next.is_ascii_alphabetic() {
            command = next;
            reader.at += 1;
        } else if matches!(command, 0 | b'Z' | b'z') {
            break;
        }
        if out.len() >= limit {
            return (out, true);
        }
        if out.is_empty() && !matches!(command, b'M' | b'm') {
            break;
        }
        let relative = command.is_ascii_lowercase();
        let from = at;
        let place = |point: CardPoint| if relative { [bounded(point[0] + from[0]), bounded(point[1] + from[1])] } else { point };
        let reflect = |previous: Option<CardPoint>| previous.map_or(from, |previous| [bounded(2.0 * from[0] - previous[0]), bounded(2.0 * from[1] - previous[1])]);
        let (mut next_cubic, mut next_quad) = (None, None);
        if !matches!(command, b'M' | b'm' | b'Z' | b'z') && matches!(out.last(), Some(CardSegment::Close)) {
            out.push(CardSegment::Move { to: at });
        }
        let step = match command.to_ascii_uppercase() {
            b'M' => reader.pair().map(|to| {
                at = place(to);
                start = at;
                command = if relative { b'l' } else { b'L' };
                out.push(CardSegment::Move { to: at });
            }),
            b'L' => reader.pair().map(|to| {
                at = place(to);
                out.push(CardSegment::Line { to: at });
            }),
            b'H' => reader.number().map(|x| {
                at[0] = if relative { bounded(at[0] + x) } else { x };
                out.push(CardSegment::Line { to: at });
            }),
            b'V' => reader.number().map(|y| {
                at[1] = if relative { bounded(at[1] + y) } else { y };
                out.push(CardSegment::Line { to: at });
            }),
            b'C' => reader.pair().zip(reader.pair()).zip(reader.pair()).map(|((first, second), to)| {
                let (ctrl1, ctrl2) = (place(first), place(second));
                at = place(to);
                next_cubic = Some(ctrl2);
                out.push(CardSegment::Cubic { ctrl1, ctrl2, to: at });
            }),
            b'S' => reader.pair().zip(reader.pair()).map(|(second, to)| {
                let (ctrl1, ctrl2) = (reflect(cubic), place(second));
                at = place(to);
                next_cubic = Some(ctrl2);
                out.push(CardSegment::Cubic { ctrl1, ctrl2, to: at });
            }),
            b'Q' => reader.pair().zip(reader.pair()).map(|(first, to)| {
                let ctrl = place(first);
                at = place(to);
                next_quad = Some(ctrl);
                out.push(CardSegment::Quad { ctrl, to: at });
            }),
            b'T' => reader.pair().map(|to| {
                let ctrl = reflect(quad);
                at = place(to);
                next_quad = Some(ctrl);
                out.push(CardSegment::Quad { ctrl, to: at });
            }),
            b'A' => (|| {
                let radii = reader.pair()?;
                let turn = reader.number()?;
                let (large, sweep) = (reader.flag()?, reader.flag()?);
                let to = place(reader.pair()?);
                arc(&mut out, at, radii, turn, large, sweep, to);
                at = to;
                Some(())
            })(),
            b'Z' => {
                out.push(CardSegment::Close);
                at = start;
                Some(())
            }
            _ => None,
        };
        if step.is_none() {
            break;
        }
        (cubic, quad) = (next_cubic, next_quad);
    }
    (out, false)
}

/// 🌙️ Appends the elliptical arc from `from` to `to` as cubics of at most a quarter turn each.
pub fn arc(out: &mut Vec<CardSegment>, from: CardPoint, radii: CardPoint, degrees: f64, large: bool, sweep: bool, to: CardPoint) {
    if from == to {
        return;
    }
    let [mut rx, mut ry] = radii.map(f64::abs);
    if rx < 1e-9 || ry < 1e-9 {
        out.push(CardSegment::Line { to });
        return;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half = [(from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0];
    let x = cos * half[0] + sin * half[1];
    let y = cos * half[1] - sin * half[0];
    let stretch = (x / rx).powi(2) + (y / ry).powi(2);
    if stretch > 1.0 {
        (rx, ry) = (rx * stretch.sqrt(), ry * stretch.sqrt());
    }
    let below = (rx * y).powi(2) + (ry * x).powi(2);
    let root = if below > 0.0 { (((rx * ry).powi(2) - below) / below).max(0.0).sqrt() } else { 0.0 };
    let sign = if large == sweep { -root } else { root };
    let centre = [sign * rx * y / ry, -sign * ry * x / rx];
    let middle = [cos * centre[0] - sin * centre[1] + (from[0] + to[0]) / 2.0, sin * centre[0] + cos * centre[1] + (from[1] + to[1]) / 2.0];
    let first = ((y - centre[1]) / ry).atan2((x - centre[0]) / rx);
    let mut delta = ((-y - centre[1]) / ry).atan2((-x - centre[0]) / rx) - first;
    if !sweep && delta > 0.0 {
        delta -= TAU;
    } else if sweep && delta < 0.0 {
        delta += TAU;
    }
    let pieces = (delta.abs() / FRAC_PI_2 - 1e-9).ceil().max(1.0) as usize;
    let step = delta / pieces as f64;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let on = |angle: f64| {
        let (s, c) = angle.sin_cos();
        (
            [middle[0] + rx * cos * c - ry * sin * s, middle[1] + rx * sin * c + ry * cos * s],
            [-rx * cos * s - ry * sin * c, -rx * sin * s + ry * cos * c],
        )
    };
    for piece in 0..pieces {
        let (start, pull) = on(first + step * piece as f64);
        let (end, push) = on(first + step * (piece + 1) as f64);
        out.push(CardSegment::Cubic {
            ctrl1: [start[0] + handle * pull[0], start[1] + handle * pull[1]],
            ctrl2: [end[0] - handle * push[0], end[1] - handle * push[1]],
            to: if piece + 1 == pieces { to } else { end },
        });
    }
}

/// ⬭️ A closed ellipse of four cubics, starting at the rightmost point and turning clockwise on screen.
pub fn ellipse([x, y]: CardPoint, [rx, ry]: CardPoint) -> Vec<CardSegment> {
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    vec![
        CardSegment::Move { to: [x + rx, y] },
        CardSegment::Cubic { ctrl1: [x + rx, y + ky], ctrl2: [x + kx, y + ry], to: [x, y + ry] },
        CardSegment::Cubic { ctrl1: [x - kx, y + ry], ctrl2: [x - rx, y + ky], to: [x - rx, y] },
        CardSegment::Cubic { ctrl1: [x - rx, y - ky], ctrl2: [x - kx, y - ry], to: [x, y - ry] },
        CardSegment::Cubic { ctrl1: [x + kx, y - ry], ctrl2: [x + rx, y - ky], to: [x + rx, y] },
        CardSegment::Close,
    ]
}

/// ▢️ A rectangle with elliptical corners of radii `rx`, `ry`.
pub fn rounded([x, y]: CardPoint, [width, height]: CardPoint, [rx, ry]: CardPoint) -> Vec<CardSegment> {
    if rx <= 0.0 || ry <= 0.0 {
        return semio_s_artifact_layout_card::drawing::rectangle(x, y, width, height);
    }
    let (rx, ry) = (rx.min(width / 2.0), ry.min(height / 2.0));
    let (px, py) = (rx * (1.0 - KAPPA), ry * (1.0 - KAPPA));
    let (right, bottom) = (x + width, y + height);
    vec![
        CardSegment::Move { to: [x + rx, y] },
        CardSegment::Line { to: [right - rx, y] },
        CardSegment::Cubic { ctrl1: [right - px, y], ctrl2: [right, y + py], to: [right, y + ry] },
        CardSegment::Line { to: [right, bottom - ry] },
        CardSegment::Cubic { ctrl1: [right, bottom - py], ctrl2: [right - px, bottom], to: [right - rx, bottom] },
        CardSegment::Line { to: [x + rx, bottom] },
        CardSegment::Cubic { ctrl1: [x + px, bottom], ctrl2: [x, bottom - py], to: [x, bottom - ry] },
        CardSegment::Line { to: [x, y + ry] },
        CardSegment::Cubic { ctrl1: [x, y + py], ctrl2: [x + px, y], to: [x + rx, y] },
        CardSegment::Close,
    ]
}

/// 📦️ `[left, top, right, bottom]` of nothing yet.
pub const EMPTY: [f64; 4] = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];

/// ➕️ Grows `bounds` to hold `point`.
pub fn include(bounds: &mut [f64; 4], point: CardPoint) {
    *bounds = [bounds[0].min(point[0]), bounds[1].min(point[1]), bounds[2].max(point[0]), bounds[3].max(point[1])];
}

/// 📏️ Grows `bounds` to hold the outline tightly, curve extrema included.
pub fn extend(bounds: &mut [f64; 4], segments: &[CardSegment], map: impl Fn(CardPoint) -> CardPoint) {
    let mut at = [0.0; 2];
    for segment in segments {
        match segment.map(&map) {
            CardSegment::Move { to } | CardSegment::Line { to } => {
                include(bounds, to);
                at = to;
            }
            CardSegment::Quad { ctrl, to } => {
                let third = |end: CardPoint| [end[0] + 2.0 / 3.0 * (ctrl[0] - end[0]), end[1] + 2.0 / 3.0 * (ctrl[1] - end[1])];
                cubic_bounds(bounds, [at, third(at), third(to), to]);
                at = to;
            }
            CardSegment::Cubic { ctrl1, ctrl2, to } => {
                cubic_bounds(bounds, [at, ctrl1, ctrl2, to]);
                at = to;
            }
            CardSegment::Close => {}
        }
    }
}

fn cubic_bounds(bounds: &mut [f64; 4], [p0, p1, p2, p3]: [CardPoint; 4]) {
    include(bounds, p3);
    include(bounds, p0);
    for axis in 0..2 {
        let a = -p0[axis] + 3.0 * p1[axis] - 3.0 * p2[axis] + p3[axis];
        let b = 2.0 * (p0[axis] - 2.0 * p1[axis] + p2[axis]);
        let c = p1[axis] - p0[axis];
        let root = (b * b - 4.0 * a * c).max(0.0).sqrt();
        let roots = if a.abs() > 1e-12 { [(-b + root) / (2.0 * a), (-b - root) / (2.0 * a)] } else { [-c / b, -1.0] };
        for t in roots.into_iter().filter(|t| *t > 0.0 && *t < 1.0) {
            let u = 1.0 - t;
            include(bounds, std::array::from_fn(|k| u * u * u * p0[k] + 3.0 * u * u * t * p1[k] + 3.0 * u * t * t * p2[k] + t * t * t * p3[k]));
        }
    }
}

/// 🔃️ The same outline with every contour run backwards when its net area is negative, so unions never cancel.
pub fn oriented(segments: Vec<CardSegment>) -> Vec<CardSegment> {
    let mut contours: Vec<(CardPoint, Vec<CardSegment>, bool)> = Vec::new();
    for segment in &segments {
        match *segment {
            CardSegment::Move { to } => contours.push((to, Vec::new(), false)),
            CardSegment::Close => contours.last_mut().into_iter().for_each(|contour| contour.2 = true),
            other => contours.last_mut().into_iter().for_each(|contour| contour.1.push(other)),
        }
    }
    let end = |segment: &CardSegment| segment.points().last().unwrap_or_default();
    let area: f64 = contours.iter().map(|(start, steps, _)| {
        let mut at = *start;
        let mut sum = 0.0;
        for to in steps.iter().flat_map(CardSegment::points).chain([*start]) {
            sum += at[0] * to[1] - to[0] * at[1];
            at = to;
        }
        sum
    }).sum();
    if area >= 0.0 {
        return segments;
    }
    let mut out = Vec::with_capacity(segments.len());
    for (start, steps, closed) in contours {
        let ends: Vec<CardPoint> = std::iter::once(start).chain(steps.iter().map(end)).collect();
        out.push(CardSegment::Move { to: ends[steps.len()] });
        for (index, step) in steps.iter().enumerate().rev() {
            let to = ends[index];
            out.push(match *step {
                CardSegment::Quad { ctrl, .. } => CardSegment::Quad { ctrl, to },
                CardSegment::Cubic { ctrl1, ctrl2, .. } => CardSegment::Cubic { ctrl1: ctrl2, ctrl2: ctrl1, to },
                _ => CardSegment::Line { to },
            });
        }
        if closed {
            out.push(CardSegment::Close);
        }
    }
    out
}
