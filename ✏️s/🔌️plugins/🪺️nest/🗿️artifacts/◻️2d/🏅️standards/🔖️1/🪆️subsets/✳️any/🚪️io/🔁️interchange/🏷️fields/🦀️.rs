//! 🏷️ Part and stock attributes as named text fields, shared by the CSV columns and the SVG `data-` attributes,
//! and the path-data form of contours.

use super::error::{InterchangeError, Refusal};
use super::geometry::{arc, arc_parameters, cubic, distance, ellipse_cubics, line, number, parse_number, Chain};
use crate::schema::snapshot::{Nest2dContour, Nest2dListOrientation, Nest2dMargin, Nest2dOrientation, Nest2dPart, Nest2dPoint, Nest2dSegment, Nest2dStepOrientation, Nest2dStock};
use std::f64::consts::PI;

/// 📋️ The part columns, in export order, without the geometry.
pub const PART_FIELDS: [&str; 14] = ["id", "label", "quantity", "priority", "value", "orientation", "mirrorable", "grain_degrees", "material", "thickness", "spacing", "allowed_stock", "group", "minimum_grade"];

/// 🧭️ `fixed`, `free`, `step:90` or `list:0;90`.
pub fn orientation_text(orientation: &Nest2dOrientation) -> String {
    match orientation {
        Nest2dOrientation::Fixed => "fixed".into(),
        Nest2dOrientation::Free => "free".into(),
        Nest2dOrientation::Step(step) => format!("step:{}", number(step.degrees)),
        Nest2dOrientation::List(list) => format!("list:{}", list.degrees.iter().map(|d| number(*d)).collect::<Vec<_>>().join(";")),
    }
}

fn parse_orientation(text: &str) -> Result<Nest2dOrientation, InterchangeError> {
    let text = text.trim().to_lowercase();
    Ok(match text.split_once(':') {
        Some(("step", degrees)) => Nest2dOrientation::Step(Nest2dStepOrientation { degrees: parse_number(degrees)? }),
        Some(("list", degrees)) => Nest2dOrientation::List(Nest2dListOrientation { degrees: degrees.split(';').map(parse_number).collect::<Result<_, _>>()? }),
        _ if text == "fixed" => Nest2dOrientation::Fixed,
        _ if text == "free" => Nest2dOrientation::Free,
        _ => return Err(InterchangeError::new(Refusal::InvalidValue, format!("orientation {text}"))),
    })
}

/// 📤️ The value of one part field; empty when unset.
pub fn part_field(part: &Nest2dPart, field: &str) -> String {
    let optional = |v: Option<f64>| v.map(number).unwrap_or_default();
    match field {
        "id" => part.id.clone(),
        "label" => part.label.clone().unwrap_or_default(),
        "quantity" => part.quantity.to_string(),
        "priority" => part.priority.to_string(),
        "value" => number(part.value),
        "orientation" => orientation_text(&part.orientation),
        "mirrorable" => part.mirrorable.to_string(),
        "grain_degrees" => optional(part.grain_degrees),
        "material" => part.material.clone().unwrap_or_default(),
        "thickness" => optional(part.thickness),
        "spacing" => optional(part.spacing),
        "allowed_stock" => part.allowed_stock_ids.join(";"),
        "group" => part.group.clone().unwrap_or_default(),
        "minimum_grade" => part.minimum_grade.map(|g| g.to_string()).unwrap_or_default(),
        _ => String::new(),
    }
}

/// 🔢️ A whole number from text.
pub fn parse_integer<T: std::str::FromStr>(text: &str, field: &str) -> Result<T, InterchangeError> {
    text.trim().parse().map_err(|_| InterchangeError::new(Refusal::InvalidValue, format!("{field} {}", text.trim())))
}

/// 📥️ Writes one non-empty field into a part.
pub fn set_part_field(part: &mut Nest2dPart, field: &str, text: &str) -> Result<(), InterchangeError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(());
    }
    match field {
        "id" => part.id = text.into(),
        "label" => part.label = Some(text.into()),
        "quantity" => part.quantity = parse_integer(text, field)?,
        "priority" => part.priority = parse_integer(text, field)?,
        "value" => part.value = parse_number(text)?,
        "orientation" => part.orientation = parse_orientation(text)?,
        "mirrorable" => {
            part.mirrorable = match text.to_lowercase().as_str() {
                "true" | "yes" | "ja" | "1" => true,
                "false" | "no" | "nein" | "0" => false,
                _ => return Err(InterchangeError::new(Refusal::InvalidValue, format!("{field} {text}"))),
            }
        }
        "grain_degrees" => part.grain_degrees = Some(parse_number(text)?),
        "material" => part.material = Some(text.into()),
        "thickness" => part.thickness = Some(parse_number(text)?),
        "spacing" => part.spacing = Some(parse_number(text)?),
        "allowed_stock" => part.allowed_stock_ids = text.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(),
        "group" => part.group = Some(text.into()),
        "minimum_grade" => part.minimum_grade = Some(parse_integer(text, field)?),
        _ => {}
    }
    Ok(())
}

fn point(p: Nest2dPoint) -> String {
    format!("{} {}", number(p[0]), number(p[1]))
}

/// ✒️ One contour as closed path data; arcs stay `A` commands.
pub fn path_data(contour: &Nest2dContour) -> String {
    let mut out = format!("M {}", point(contour.start));
    let mut from = contour.start;
    for segment in &contour.segments {
        match segment {
            Nest2dSegment::Line(s) => out.push_str(&format!(" L {}", point(s.to))),
            Nest2dSegment::Arc(s) => {
                let (_, radius, _, sweep) = arc_parameters(from, s.to, s.bulge);
                out.push_str(&format!(" A {r} {r} 0 {} {} {}", u8::from(sweep.abs() > PI), u8::from(sweep > 0.0), point(s.to), r = number(radius)));
            }
            Nest2dSegment::Cubic(s) => out.push_str(&format!(" C {} {} {}", point(s.control1), point(s.control2), point(s.to))),
        }
        from = segment.to();
    }
    out.push_str(" Z");
    out
}

/// ✒️ An outline and its holes as one path.
pub fn path_data_all<'a>(contours: impl IntoIterator<Item = &'a Nest2dContour>) -> String {
    contours.into_iter().map(path_data).collect::<Vec<_>>().join(" ")
}

/// 🥚️ The edges of an SVG elliptical arc: a bulge arc for circles, cubics for true ellipses.
pub fn svg_arc(from: Nest2dPoint, radii: [f64; 2], rotation: f64, large: bool, positive: bool, to: Nest2dPoint) -> Vec<Nest2dSegment> {
    let [mut rx, mut ry] = [radii[0].abs(), radii[1].abs()];
    if distance(from, to) < 1e-12 {
        return Vec::new();
    }
    if rx == 0.0 || ry == 0.0 {
        return vec![line(to)];
    }
    let (sin, cos) = rotation.to_radians().sin_cos();
    let half = [(from[0] - to[0]) / 2.0, (from[1] - to[1]) / 2.0];
    let p = [cos * half[0] + sin * half[1], -sin * half[0] + cos * half[1]];
    let lambda = (p[0] / rx).powi(2) + (p[1] / ry).powi(2);
    if lambda > 1.0 {
        rx *= lambda.sqrt();
        ry *= lambda.sqrt();
    }
    let denominator = (rx * p[1]).powi(2) + (ry * p[0]).powi(2);
    let radicand = (((rx * ry).powi(2) - denominator) / denominator).max(0.0);
    let root = if large != positive { radicand.sqrt() } else { -radicand.sqrt() };
    let c = [root * rx * p[1] / ry, -root * ry * p[0] / rx];
    let center = [cos * c[0] - sin * c[1] + (from[0] + to[0]) / 2.0, sin * c[0] + cos * c[1] + (from[1] + to[1]) / 2.0];
    let angle = |v: [f64; 2]| v[1].atan2(v[0]);
    let start = angle([(p[0] - c[0]) / rx, (p[1] - c[1]) / ry]);
    let mut sweep = angle([(-p[0] - c[0]) / rx, (-p[1] - c[1]) / ry]) - start;
    if positive && sweep <= 0.0 {
        sweep += 2.0 * PI;
    }
    if !positive && sweep >= 0.0 {
        sweep -= 2.0 * PI;
    }
    if (rx - ry).abs() <= 1e-9 * rx.max(ry) {
        return vec![arc(to, (sweep / 4.0).tan())];
    }
    let mut segments = ellipse_cubics(center, [rx * cos, rx * sin], [-ry * sin, ry * cos], start, sweep);
    if let Some(Nest2dSegment::Cubic(last)) = segments.last_mut() {
        last.to = to;
    }
    segments
}

struct Scanner<'a> {
    text: &'a str,
    at: usize,
}

impl Scanner<'_> {
    fn skip(&mut self) {
        let bytes = self.text.as_bytes();
        while self.at < bytes.len() && (bytes[self.at].is_ascii_whitespace() || bytes[self.at] == b',') {
            self.at += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip();
        self.text.as_bytes().get(self.at).copied()
    }

    fn error(&self) -> InterchangeError {
        InterchangeError::new(Refusal::Malformed, format!("path data at {}", self.at))
    }

    fn number(&mut self) -> Result<f64, InterchangeError> {
        self.skip();
        let bytes = self.text.as_bytes();
        let start = self.at;
        let mut end = start;
        let (mut dot, mut exponent) = (false, false);
        while end < bytes.len() {
            match bytes[end] {
                b'0'..=b'9' => {}
                b'+' | b'-' if end == start || matches!(bytes[end - 1], b'e' | b'E') => {}
                b'.' if !dot && !exponent => dot = true,
                b'e' | b'E' if !exponent && end > start => exponent = true,
                _ => break,
            }
            end += 1;
        }
        self.at = end;
        parse_number(&self.text[start..end]).map_err(|_| self.error())
    }

    fn flag(&mut self) -> Result<bool, InterchangeError> {
        let value = self.peek().filter(|b| matches!(b, b'0' | b'1')).ok_or_else(|| self.error())?;
        self.at += 1;
        Ok(value == b'1')
    }
}

/// 🛬️ The subpaths of SVG path data, each with whether it was closed by `Z`.
pub fn parse_path(text: &str) -> Result<Vec<(Chain, bool)>, InterchangeError> {
    let mut scanner = Scanner { text, at: 0 };
    let mut paths: Vec<(Chain, bool)> = Vec::new();
    let mut open: Option<Chain> = None;
    let mut current = [0.0, 0.0];
    let mut origin = [0.0, 0.0];
    let mut command = 0u8;
    let mut cubic_control: Option<Nest2dPoint> = None;
    let mut quadratic_control: Option<Nest2dPoint> = None;
    while let Some(next) = scanner.peek() {
        if next.is_ascii_alphabetic() {
            command = next;
            scanner.at += 1;
        } else if command == 0 || command.eq_ignore_ascii_case(&b'z') {
            return Err(scanner.error());
        }
        let relative = command.is_ascii_lowercase();
        let upper = command.to_ascii_uppercase();
        if upper == b'Z' {
            if let Some(chain) = open.take() {
                paths.push((chain, true));
            }
            current = origin;
            (cubic_control, quadratic_control) = (None, None);
            continue;
        }
        let base = if relative { current } else { [0.0, 0.0] };
        let pair = |scanner: &mut Scanner<'_>| -> Result<Nest2dPoint, InterchangeError> { Ok([scanner.number()? + base[0], scanner.number()? + base[1]]) };
        if upper == b'M' {
            if let Some(chain) = open.take() {
                paths.push((chain, false));
            }
            current = pair(&mut scanner)?;
            origin = current;
            open = Some(Chain { start: current, segments: Vec::new() });
            command = if relative { b'l' } else { b'L' };
            (cubic_control, quadratic_control) = (None, None);
            continue;
        }
        if open.is_none() {
            if paths.is_empty() {
                return Err(scanner.error());
            }
            open = Some(Chain { start: current, segments: Vec::new() });
        }
        let (mut next_cubic, mut next_quadratic) = (None, None);
        let reflect = |control: Option<Nest2dPoint>| control.map_or(current, |c| [2.0 * current[0] - c[0], 2.0 * current[1] - c[1]]);
        let segments = match upper {
            b'L' => vec![line(pair(&mut scanner)?)],
            b'H' => vec![line([scanner.number()? + base[0], current[1]])],
            b'V' => vec![line([current[0], scanner.number()? + base[1]])],
            b'C' | b'S' => {
                let first = if upper == b'C' { pair(&mut scanner)? } else { reflect(cubic_control) };
                let second = pair(&mut scanner)?;
                next_cubic = Some(second);
                vec![cubic(first, second, pair(&mut scanner)?)]
            }
            b'Q' | b'T' => {
                let control = if upper == b'Q' { pair(&mut scanner)? } else { reflect(quadratic_control) };
                let to = pair(&mut scanner)?;
                next_quadratic = Some(control);
                let lift = |end: Nest2dPoint| [end[0] + 2.0 / 3.0 * (control[0] - end[0]), end[1] + 2.0 / 3.0 * (control[1] - end[1])];
                vec![cubic(lift(current), lift(to), to)]
            }
            b'A' => {
                let radii = [scanner.number()?, scanner.number()?];
                let rotation = scanner.number()?;
                let (large, positive) = (scanner.flag()?, scanner.flag()?);
                let to = pair(&mut scanner)?;
                let segments = svg_arc(current, radii, rotation, large, positive, to);
                current = to;
                segments
            }
            _ => return Err(scanner.error()),
        };
        if let Some(last) = segments.last() {
            current = last.to();
        }
        if let Some(chain) = open.as_mut() {
            chain.segments.extend(segments);
        }
        (cubic_control, quadratic_control) = (next_cubic, next_quadratic);
    }
    if let Some(chain) = open.take() {
        paths.push((chain, false));
    }
    paths.retain(|(chain, _)| !chain.segments.is_empty());
    Ok(paths)
}

/// 📤️ The `data-` attributes of a stock piece, without outline, holes and zones.
pub fn stock_fields(stock: &Nest2dStock) -> Vec<(&'static str, String)> {
    let optional = |v: Option<f64>| v.map(number).unwrap_or_default();
    let m = stock.margin;
    [
        ("id", stock.id.clone()),
        ("label", stock.label.clone().unwrap_or_default()),
        ("quantity", stock.quantity.to_string()),
        ("cost", number(stock.cost)),
        ("material", stock.material.clone().unwrap_or_default()),
        ("thickness", optional(stock.thickness)),
        ("grain_degrees", optional(stock.grain_degrees)),
        ("remnant", stock.remnant.to_string()),
        ("margin", format!("{} {} {} {}", number(m.left), number(m.right), number(m.top), number(m.bottom))),
    ]
    .into_iter()
    .filter(|(_, v)| !v.is_empty())
    .collect()
}

/// 📥️ Writes one non-empty field into a stock piece.
pub fn set_stock_field(stock: &mut Nest2dStock, field: &str, text: &str) -> Result<(), InterchangeError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(());
    }
    match field {
        "id" => stock.id = text.into(),
        "label" => stock.label = Some(text.into()),
        "quantity" => stock.quantity = parse_integer(text, field)?,
        "cost" => stock.cost = parse_number(text)?,
        "material" => stock.material = Some(text.into()),
        "thickness" => stock.thickness = Some(parse_number(text)?),
        "grain_degrees" => stock.grain_degrees = Some(parse_number(text)?),
        "remnant" => stock.remnant = text == "true",
        "margin" => {
            let sides = text.split_whitespace().map(parse_number).collect::<Result<Vec<_>, _>>()?;
            let [left, right, top, bottom] = sides[..] else { return Err(InterchangeError::new(Refusal::InvalidValue, format!("margin {text}"))) };
            stock.margin = Nest2dMargin { left, right, top, bottom };
        }
        _ => {}
    }
    Ok(())
}
