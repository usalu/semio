//! 🖨️ Stepwise text encoders of one paint: PDF operators and SVG elements, one bounded piece per index.

use crate::paint::{CardClipPaint, CardPaint, CardShape};
use semio_s_artifact_layout_card::drawing::{apply, compose};
use semio_s_artifact_layout_card::*;

/// 🔤️ Standard padded base64.
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let word = chunk.iter().chain([0, 0].iter()).take(3).fold(0u32, |word, byte| word << 8 | u32::from(*byte));
        (0..4).for_each(|place| out.push(if place <= chunk.len() { ALPHABET[(word >> (18 - 6 * place) & 63) as usize] as char } else { '=' }));
    }
    out
}

pub(crate) fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

pub(crate) fn segments_json(segments: &[CardSegment]) -> String {
    let pair = |point: CardPoint| format!("[{},{}]", point[0], point[1]);
    let step = |segment: &CardSegment| match *segment {
        CardSegment::Move { to } => format!("{{\"kind\":\"move\",\"to\":{}}}", pair(to)),
        CardSegment::Line { to } => format!("{{\"kind\":\"line\",\"to\":{}}}", pair(to)),
        CardSegment::Quad { ctrl, to } => format!("{{\"kind\":\"quad\",\"ctrl\":{},\"to\":{}}}", pair(ctrl), pair(to)),
        CardSegment::Cubic { ctrl1, ctrl2, to } => format!("{{\"kind\":\"cubic\",\"ctrl1\":{},\"ctrl2\":{},\"to\":{}}}", pair(ctrl1), pair(ctrl2), pair(to)),
        CardSegment::Close => "{\"kind\":\"close\"}".into(),
    };
    format!("[{}]", segments.iter().map(step).collect::<Vec<_>>().join(","))
}

/// 📕️ A path walker that writes PDF operators, raising quadratics to cubics.
fn pdf_segment(segments: &[CardSegment], index: usize, point: impl Fn(CardPoint) -> CardPoint) -> String {
    let at = |value: CardPoint| {
        let [x, y] = point(value);
        format!("{x} {y}")
    };
    match segments[index] {
        CardSegment::Move { to } => format!("{} m\n", at(to)),
        CardSegment::Line { to } => format!("{} l\n", at(to)),
        CardSegment::Cubic { ctrl1, ctrl2, to } => format!("{} {} {} c\n", at(ctrl1), at(ctrl2), at(to)),
        CardSegment::Quad { ctrl, to } => {
            let from = segments[..index].iter().rev().find_map(|segment| segment.points().last()).unwrap_or(to);
            let toward = |end: CardPoint| [end[0] + (ctrl[0] - end[0]) * 2.0 / 3.0, end[1] + (ctrl[1] - end[1]) * 2.0 / 3.0];
            format!("{} {} {} c\n", at(toward(from)), at(toward(to)), at(to))
        }
        CardSegment::Close => "h\n".into(),
    }
}

/// ✂️ PDF piece `index` of the clips on a page of `height`, or how far `index` lies past them.
pub fn pdf_clip_piece(clips: &[CardClipPaint], mut index: usize, height: f64) -> Result<String, usize> {
    for clip in clips {
        if index < clip.segments.len() {
            return Ok(pdf_segment(&clip.segments, index, |point| [point[0], height - point[1]]));
        }
        index -= clip.segments.len();
        if index == 0 {
            return Ok(if clip.even_odd { "W* n\n" } else { "W n\n" }.into());
        }
        index -= 1;
    }
    Err(index)
}

/// 📕️ Piece `index` of the content stream of a path `paint` on a page of `height`; `None` past the end or for an image.
/// `state` names the graphics state holding the alphas.
pub fn pdf_piece(paint: &CardPaint, height: f64, state: &str, index: usize) -> Option<String> {
    let CardShape::Path(path) = &paint.shape else { return None };
    if index == 0 {
        return Some("q\n".into());
    }
    let index = match pdf_clip_piece(&paint.clips, index - 1, height) {
        Ok(piece) => return Some(piece),
        Err(rest) => rest,
    };
    if index == 0 {
        let matrix = compose(&[1.0, 0.0, 0.0, -1.0, 0.0, height], &paint.map).map(|value| value.to_string()).join(" ");
        let mut setup = format!("{matrix} cm /{state} gs\n");
        if let Some([r, g, b, _]) = path.fill {
            setup.push_str(&format!("{r} {g} {b} rg\n"));
        }
        if let Some(stroke) = &path.stroke {
            let [r, g, b, _] = stroke.color;
            let join = match stroke.join { CardJoin::Miter => 0, CardJoin::Round => 1, CardJoin::Bevel => 2 };
            let dash = stroke.dash.iter().map(f64::to_string).collect::<Vec<_>>().join(" ");
            setup.push_str(&format!("{r} {g} {b} RG {} w {} J {join} j {} M [{dash}] {} d\n", stroke.width, stroke.cap as u8, stroke.miter_limit, stroke.dash_offset));
        }
        return Some(setup);
    }
    if index <= path.segments.len() {
        return Some(pdf_segment(&path.segments, index - 1, |point| point));
    }
    let star = if path.rule == CardRule::EvenOdd { "*" } else { "" };
    (index == path.segments.len() + 1).then(|| match (path.fill.is_some_and(|color| color[3] > 0.0), path.stroke.as_ref().is_some_and(|stroke| stroke.color[3] > 0.0)) {
        (true, true) => format!("B{star}\nQ\n"),
        (true, false) => format!("f{star}\nQ\n"),
        (false, true) => "S\nQ\n".into(),
        (false, false) => "n\nQ\n".into(),
    })
}

/// 🌐️ One SVG path data step.
pub fn svg_step(segment: &CardSegment) -> String {
    match *segment {
        CardSegment::Move { to } => format!("M{} {}", to[0], to[1]),
        CardSegment::Line { to } => format!("L{} {}", to[0], to[1]),
        CardSegment::Quad { ctrl, to } => format!("Q{} {} {} {}", ctrl[0], ctrl[1], to[0], to[1]),
        CardSegment::Cubic { ctrl1, ctrl2, to } => format!("C{} {} {} {} {} {}", ctrl1[0], ctrl1[1], ctrl2[0], ctrl2[1], to[0], to[1]),
        CardSegment::Close => "Z".into(),
    }
}

fn svg_paint(slot: &str, color: CardColor) -> String {
    let [r, g, b, a] = color.map(|value| f64::from(value.clamp(0.0, 1.0)));
    format!(" {slot}=\"rgb({}%,{}%,{}%)\" {slot}-opacity=\"{a}\"", r * 100.0, g * 100.0, b * 100.0)
}

/// ✂️ SVG piece `index` of the clip wrappers, or how far `index` lies past them; `id` makes the clip names unique.
/// Every clip opens one `<g>` that the caller closes.
pub fn svg_clip_piece(clips: &[CardClipPaint], id: &str, mut index: usize) -> Result<String, usize> {
    for (at, clip) in clips.iter().enumerate() {
        if index == 0 {
            let rule = if clip.even_odd { "evenodd" } else { "nonzero" };
            return Ok(format!("<clipPath id=\"{id}-{at}\"><path clip-rule=\"{rule}\" d=\""));
        }
        index -= 1;
        if index < clip.segments.len() {
            return Ok(svg_step(&clip.segments[index]));
        }
        index -= clip.segments.len();
        if index == 0 {
            return Ok(format!("\"/></clipPath><g clip-path=\"url(#{id}-{at})\">"));
        }
        index -= 1;
    }
    Err(index)
}

/// 🌐️ Piece `index` of the SVG elements of a path `paint`; `None` past the end or for an image.
pub fn svg_piece(paint: &CardPaint, id: &str, index: usize) -> Option<String> {
    let path = match &paint.shape {
        CardShape::Path(path) => path,
        CardShape::Open(alpha) => return (index == 0).then(|| format!("<g opacity=\"{alpha}\">")),
        CardShape::Close => return (index == 0).then(|| "</g>".into()),
        CardShape::Image(_) => return None,
    };
    let index = match svg_clip_piece(&paint.clips, id, index) {
        Ok(piece) => return Some(piece),
        Err(rest) => rest,
    };
    if index == 0 {
        return Some(format!("<path transform=\"matrix({})\" d=\"", paint.map.map(|value| value.to_string()).join(" ")));
    }
    if index <= path.segments.len() {
        return Some(svg_step(&path.segments[index - 1]));
    }
    (index == path.segments.len() + 1).then(|| {
        let rule = if path.rule == CardRule::EvenOdd { "evenodd" } else { "nonzero" };
        let fill = path.fill.map_or_else(|| " fill=\"none\"".into(), |color| svg_paint("fill", color));
        let stroke = path.stroke.as_ref().map_or_else(|| " stroke=\"none\"".into(), |stroke| {
            let cap = ["butt", "round", "square"][stroke.cap as usize];
            let join = ["miter", "round", "bevel"][stroke.join as usize];
            let dash = stroke.dash.iter().map(f64::to_string).collect::<Vec<_>>().join(" ");
            let dash = if dash.is_empty() { dash } else { format!(" stroke-dasharray=\"{dash}\" stroke-dashoffset=\"{}\"", stroke.dash_offset) };
            format!("{} stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{}\"{dash}", svg_paint("stroke", stroke.color), stroke.width, stroke.miter_limit)
        });
        format!("\" fill-rule=\"{rule}\"{fill}{stroke}/>{}", "</g>".repeat(paint.clips.len()))
    })
}

/// 📦️ The device-space bounds of a path paint, stroke reach included.
pub fn bounds(paint: &CardPaint) -> [f64; 4] {
    let mut bounds = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    let mut add = |point: CardPoint, pad: f64| bounds = [bounds[0].min(point[0] - pad), bounds[1].min(point[1] - pad), bounds[2].max(point[0] + pad), bounds[3].max(point[1] + pad)];
    match &paint.shape {
        CardShape::Path(path) => {
            let pad = path.stroke.as_ref().map_or(0.0, |stroke| stroke.width * 0.5 * stroke.miter_limit.max(1.5) * paint.map[..4].iter().fold(0.0f64, |sum, value| sum + value.abs()));
            path.segments.iter().flat_map(CardSegment::points).for_each(|point| add(apply(&paint.map, point), pad));
        }
        CardShape::Image(image) => crate::paint::image_outline(&paint.map, image).iter().flat_map(CardSegment::points).for_each(|point| add(point, 0.0)),
        CardShape::Open(_) | CardShape::Close => add([0.0, 0.0], 0.0),
    }
    bounds
}
