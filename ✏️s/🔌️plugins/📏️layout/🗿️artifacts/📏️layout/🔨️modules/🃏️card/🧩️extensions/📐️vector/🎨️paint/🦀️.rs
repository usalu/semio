//! 🎨️ Colours, lengths, transforms, the cascade and the inherited paint state.
//! @see https://www.w3.org/TR/SVG11/styling.html and https://www.w3.org/TR/css-color-3/

use crate::path::{bounded, Numbers};
use crate::xml::Element;
use semio_s_artifact_layout_card::drawing::{compose, IDENTITY};
use semio_s_artifact_layout_card::{CardAffine, CardCap, CardColor, CardJoin, CardRule};

const NAMED: &str = "aliceblue f0f8ff antiquewhite faebd7 aqua 00ffff aquamarine 7fffd4 azure f0ffff beige f5f5dc bisque ffe4c4 black 000000 blanchedalmond ffebcd blue 0000ff blueviolet 8a2be2 brown a52a2a burlywood deb887 cadetblue 5f9ea0 chartreuse 7fff00 chocolate d2691e coral ff7f50 cornflowerblue 6495ed cornsilk fff8dc crimson dc143c cyan 00ffff darkblue 00008b darkcyan 008b8b darkgoldenrod b8860b darkgray a9a9a9 darkgreen 006400 darkgrey a9a9a9 darkkhaki bdb76b darkmagenta 8b008b darkolivegreen 556b2f darkorange ff8c00 darkorchid 9932cc darkred 8b0000 darksalmon e9967a darkseagreen 8fbc8f darkslateblue 483d8b darkslategray 2f4f4f darkslategrey 2f4f4f darkturquoise 00ced1 darkviolet 9400d3 deeppink ff1493 deepskyblue 00bfff dimgray 696969 dimgrey 696969 dodgerblue 1e90ff firebrick b22222 floralwhite fffaf0 forestgreen 228b22 fuchsia ff00ff gainsboro dcdcdc ghostwhite f8f8ff gold ffd700 goldenrod daa520 gray 808080 green 008000 greenyellow adff2f grey 808080 honeydew f0fff0 hotpink ff69b4 indianred cd5c5c indigo 4b0082 ivory fffff0 khaki f0e68c lavender e6e6fa lavenderblush fff0f5 lawngreen 7cfc00 lemonchiffon fffacd lightblue add8e6 lightcoral f08080 lightcyan e0ffff lightgoldenrodyellow fafad2 lightgray d3d3d3 lightgreen 90ee90 lightgrey d3d3d3 lightpink ffb6c1 lightsalmon ffa07a lightseagreen 20b2aa lightskyblue 87cefa lightslategray 778899 lightslategrey 778899 lightsteelblue b0c4de lightyellow ffffe0 lime 00ff00 limegreen 32cd32 linen faf0e6 magenta ff00ff maroon 800000 mediumaquamarine 66cdaa mediumblue 0000cd mediumorchid ba55d3 mediumpurple 9370db mediumseagreen 3cb371 mediumslateblue 7b68ee mediumspringgreen 00fa9a mediumturquoise 48d1cc mediumvioletred c71585 midnightblue 191970 mintcream f5fffa mistyrose ffe4e1 moccasin ffe4b5 navajowhite ffdead navy 000080 oldlace fdf5e6 olive 808000 olivedrab 6b8e23 orange ffa500 orangered ff4500 orchid da70d6 palegoldenrod eee8aa palegreen 98fb98 paleturquoise afeeee palevioletred db7093 papayawhip ffefd5 peachpuff ffdab9 peru cd853f pink ffc0cb plum dda0dd powderblue b0e0e6 purple 800080 rebeccapurple 663399 red ff0000 rosybrown bc8f8f royalblue 4169e1 saddlebrown 8b4513 salmon fa8072 sandybrown f4a460 seagreen 2e8b57 seashell fff5ee sienna a0522d silver c0c0c0 skyblue 87ceeb slateblue 6a5acd slategray 708090 slategrey 708090 snow fffafa springgreen 00ff7f steelblue 4682b4 tan d2b48c teal 008080 thistle d8bfd8 tomato ff6347 turquoise 40e0d0 violet ee82ee wheat f5deb3 white ffffff whitesmoke f5f5f5 yellow ffff00 yellowgreen 9acd32";

/// 🌈️ Reads a CSS colour: named, hexadecimal, `rgb()`, `hsl()` or `transparent`.
pub fn color(text: &str) -> Option<CardColor> {
    let text = text.trim().to_ascii_lowercase();
    if let Some(digits) = text.strip_prefix('#') {
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) || !matches!(digits.len(), 3 | 4 | 6 | 8) {
            return None;
        }
        let wide: String = if digits.len() < 6 { digits.chars().flat_map(|digit| [digit, digit]).collect() } else { digits.into() };
        let channel = |at: usize| wide.get(at..at + 2).and_then(|pair| u8::from_str_radix(pair, 16).ok()).map_or(1.0, |value| f32::from(value) / 255.0);
        return Some([channel(0), channel(2), channel(4), channel(6)]);
    }
    if text == "transparent" {
        return Some([0.0; 4]);
    }
    if let Some((name, body)) = text.strip_suffix(')').and_then(|text| text.split_once('(')) {
        let parts: Vec<&str> = body.split([',', '/', ' ']).map(str::trim).filter(|part| !part.is_empty()).collect();
        if parts.len() < 3 {
            return None;
        }
        let value = |index: usize, whole: f64| -> Option<f32> {
            let part = parts[index];
            let value = match part.strip_suffix('%') {
                Some(percent) => percent.parse::<f64>().ok()? / 100.0,
                None => part.parse::<f64>().ok()? / whole,
            };
            value.is_finite().then(|| value.clamp(0.0, 1.0) as f32)
        };
        let alpha = if parts.len() > 3 { value(3, 1.0)? } else { 1.0 };
        return match name {
            "rgb" | "rgba" => Some([value(0, 255.0)?, value(1, 255.0)?, value(2, 255.0)?, alpha]),
            "hsl" | "hsla" => {
                let hue = parts[0].trim_end_matches("deg").parse::<f64>().ok().filter(|hue| hue.is_finite())?.rem_euclid(360.0) as f32 / 30.0;
                let (saturation, light) = (value(1, 100.0)?, value(2, 100.0)?);
                let channel = |offset: f32| {
                    let k = (offset + hue) % 12.0;
                    light - saturation * light.min(1.0 - light) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
                };
                Some([channel(0.0), channel(8.0), channel(4.0), alpha])
            }
            _ => None,
        };
    }
    let mut words = NAMED.split(' ');
    while let (Some(name), Some(hex)) = (words.next(), words.next()) {
        if name == text {
            return color(&format!("#{hex}"));
        }
    }
    None
}

/// 📏️ Reads a length in user units; `percent_of` resolves `%`, `em` is the font size.
pub fn length(text: &str, percent_of: f64, em: f64) -> Option<f64> {
    let text = text.trim();
    let mut reader = Numbers::new(text);
    let value = reader.number()?;
    let factor = match text[reader.at..].trim() {
        "" | "px" => 1.0,
        "%" => percent_of / 100.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "mm" => 96.0 / 25.4,
        "cm" => 96.0 / 2.54,
        "q" | "Q" => 96.0 / 101.6,
        "in" => 96.0,
        "em" => em,
        "rem" => 16.0,
        "ex" => em / 2.0,
        _ => return None,
    };
    Some(bounded(value * factor))
}

/// 🔀️ Reads a `transform` list; an unreadable entry ends it.
pub fn transform(text: &str) -> CardAffine {
    let mut out = IDENTITY;
    let mut rest = text;
    while let Some((name, tail)) = rest.split_once('(') {
        let Some((body, tail)) = tail.split_once(')') else { break };
        let values = crate::path::numbers(body);
        let name = name.trim_matches([' ', ',', '\t', '\n', '\r']);
        let turn = |degrees: f64| {
            let (sin, cos) = degrees.to_radians().sin_cos();
            [cos, sin, -sin, cos, 0.0, 0.0]
        };
        let next = match (name, values.as_slice()) {
            ("matrix", &[a, b, c, d, e, f]) => [a, b, c, d, e, f],
            ("translate", &[x]) => [1.0, 0.0, 0.0, 1.0, x, 0.0],
            ("translate", &[x, y]) => [1.0, 0.0, 0.0, 1.0, x, y],
            ("scale", &[s]) => [s, 0.0, 0.0, s, 0.0, 0.0],
            ("scale", &[x, y]) => [x, 0.0, 0.0, y, 0.0, 0.0],
            ("rotate", &[degrees]) => turn(degrees),
            ("rotate", &[degrees, x, y]) => compose(&compose(&[1.0, 0.0, 0.0, 1.0, x, y], &turn(degrees)), &[1.0, 0.0, 0.0, 1.0, -x, -y]),
            ("skewX", &[degrees]) => [1.0, 0.0, degrees.to_radians().tan(), 1.0, 0.0, 0.0],
            ("skewY", &[degrees]) => [1.0, degrees.to_radians().tan(), 0.0, 1.0, 0.0, 0.0],
            _ => break,
        };
        out = compose(&out, &next);
        rest = tail;
    }
    out
}

/// 🖼️ Maps the box `view` into a viewport of `size` as `preserveAspectRatio` says.
pub fn fit_view(view: [f64; 4], size: [f64; 2], preserve: &str) -> CardAffine {
    let mut scale = [size[0] / view[2], size[1] / view[3]];
    let mut words = preserve.split_whitespace().skip_while(|word| *word == "defer");
    let align = words.next().unwrap_or("xMidYMid");
    if align != "none" {
        let slice = words.next() == Some("slice");
        let both = if slice { scale[0].max(scale[1]) } else { scale[0].min(scale[1]) };
        scale = [both, both];
    }
    let place = |axis: usize, name: &str| {
        let spare = size[axis] - view[2 + axis] * scale[axis];
        let part = if name.contains(if axis == 0 { "xMin" } else { "YMin" }) { 0.0 } else if name.contains(if axis == 0 { "xMax" } else { "YMax" }) { 1.0 } else { 0.5 };
        spare * part - view[axis] * scale[axis]
    };
    [scale[0], 0.0, 0.0, scale[1], place(0, align), place(1, align)]
}

/// 🖌️ What `fill` or `stroke` names.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    None,
    Color(CardColor),
    Current,
    Reference(String, Option<CardColor>),
}

/// 🔗️ The fragment of `url(#…)`; `Err` for a reference that leaves the document.
pub fn reference(text: &str) -> Option<Result<(&str, &str), ()>> {
    let body = text.trim().strip_prefix("url(")?;
    let (inner, rest) = body.split_once(')')?;
    let inner = inner.trim().trim_matches(['"', '\'']);
    Some(inner.strip_prefix('#').map(|id| (id, rest.trim())).ok_or(()))
}

/// 🧬️ Everything an element inherits.
#[derive(Clone, Debug)]
pub struct Style {
    pub fill: Paint,
    pub stroke: Paint,
    pub color: CardColor,
    pub fill_opacity: f32,
    pub stroke_opacity: f32,
    pub fade: f32,
    pub rule: CardRule,
    pub clip_rule: CardRule,
    pub width: String,
    pub cap: CardCap,
    pub join: CardJoin,
    pub miter: f64,
    pub dash: String,
    pub dash_offset: String,
    pub visible: bool,
    pub font_size: f64,
    pub font_family: String,
    pub font_plain: bool,
    pub anchor: f64,
    pub baseline: String,
    pub stroke_first: bool,
    pub preserve_space: bool,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            fill: Paint::Color([0.0, 0.0, 0.0, 1.0]),
            stroke: Paint::None,
            color: [0.0, 0.0, 0.0, 1.0],
            fill_opacity: 1.0,
            stroke_opacity: 1.0,
            fade: 1.0,
            rule: CardRule::NonZero,
            clip_rule: CardRule::NonZero,
            width: "1".into(),
            cap: CardCap::Butt,
            join: CardJoin::Miter,
            miter: 4.0,
            dash: String::new(),
            dash_offset: String::new(),
            visible: true,
            font_size: 16.0,
            font_family: "sans-serif".into(),
            font_plain: true,
            anchor: 0.0,
            baseline: String::new(),
            stroke_first: false,
            preserve_space: false,
        }
    }
}

impl Style {
    /// ✍️ Applies one declared property; unknown names and bad values keep what was inherited.
    pub fn apply(&mut self, name: &str, value: &str, parent: &Style) {
        let value = value.trim();
        if value == "inherit" {
            return;
        }
        let opacity = || match value.strip_suffix('%') {
            Some(percent) => percent.trim().parse::<f32>().ok().map(|value| (value / 100.0).clamp(0.0, 1.0)),
            None => value.parse::<f32>().ok().map(|value| value.clamp(0.0, 1.0)),
        };
        let paint = || match reference(value) {
            Some(Ok((id, fallback))) => Some(Paint::Reference(id.into(), color(fallback))),
            Some(Err(())) => Some(Paint::Reference(String::new(), None)),
            None => match value {
                "none" | "context-fill" | "context-stroke" => Some(Paint::None),
                "currentColor" | "currentcolor" => Some(Paint::Current),
                _ => color(value).map(Paint::Color),
            },
        };
        let rule = || match value {
            "evenodd" => Some(CardRule::EvenOdd),
            "nonzero" => Some(CardRule::NonZero),
            _ => None,
        };
        match name {
            "fill" => self.fill = paint().unwrap_or_else(|| self.fill.clone()),
            "stroke" => self.stroke = paint().unwrap_or_else(|| self.stroke.clone()),
            "color" => self.color = color(value).unwrap_or(self.color),
            "fill-opacity" => self.fill_opacity = opacity().unwrap_or(self.fill_opacity),
            "stroke-opacity" => self.stroke_opacity = opacity().unwrap_or(self.stroke_opacity),
            "fill-rule" => self.rule = rule().unwrap_or(self.rule),
            "clip-rule" => self.clip_rule = rule().unwrap_or(self.clip_rule),
            "stroke-width" => self.width = value.into(),
            "stroke-linecap" => self.cap = match value { "round" => CardCap::Round, "square" => CardCap::Square, "butt" => CardCap::Butt, _ => self.cap },
            "stroke-linejoin" => self.join = match value { "round" => CardJoin::Round, "bevel" => CardJoin::Bevel, "miter" | "miter-clip" | "arcs" => CardJoin::Miter, _ => self.join },
            "stroke-miterlimit" => self.miter = value.parse::<f64>().ok().filter(|miter| miter.is_finite()).map_or(self.miter, |miter| miter.clamp(1.0, 1e6)),
            "stroke-dasharray" => self.dash = value.into(),
            "stroke-dashoffset" => self.dash_offset = value.into(),
            "visibility" => self.visible = !matches!(value, "hidden" | "collapse"),
            "font-size" => {
                let keyword = [("xx-small", 9.0), ("x-small", 10.0), ("small", 13.0), ("medium", 16.0), ("large", 18.0), ("x-large", 24.0), ("xx-large", 32.0)];
                let size = keyword.iter().find(|(word, _)| *word == value).map(|(_, size)| *size);
                self.font_size = size.or_else(|| length(value, parent.font_size, parent.font_size)).filter(|size| *size >= 0.0).unwrap_or(self.font_size);
            }
            "font-family" => self.font_family = value.split(',').next().unwrap_or_default().trim().trim_matches(['"', '\'']).into(),
            "font-weight" | "font-style" => self.font_plain = matches!(value, "normal" | "400"),
            "text-anchor" => self.anchor = match value { "middle" => 0.5, "end" => 1.0, "start" => 0.0, _ => self.anchor },
            "dominant-baseline" | "alignment-baseline" => self.baseline = value.into(),
            "paint-order" => self.stroke_first = value.split_whitespace().find(|word| matches!(*word, "fill" | "stroke")) == Some("stroke"),
            "xml:space" => self.preserve_space = value == "preserve",
            _ => {}
        }
    }
}

/// 🎯️ One simple selector: an optional type, classes and an id.
#[derive(Debug, Default)]
struct Selector {
    name: Option<String>,
    id: Option<String>,
    classes: Vec<String>,
}

/// 📚️ The rules of every `style` element whose selectors are simple.
#[derive(Debug, Default)]
pub struct Stylesheet {
    rules: Vec<(u32, Selector, Vec<(String, String)>)>,
    pub skipped: bool,
    pub external: bool,
}

const MAXIMUM_RULES: usize = 1000;

/// ✂️ Splits `name: value` declarations.
pub fn declarations(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.split(';').filter_map(|part| part.split_once(':')).map(|(name, value)| (name.trim(), value.trim()))
}

impl Stylesheet {
    /// 📥️ Adds the rules of one `style` element.
    pub fn add(&mut self, css: &str) {
        let mut plain = String::with_capacity(css.len());
        let mut rest = css;
        while let Some((before, after)) = rest.split_once("/*") {
            plain.push_str(before);
            rest = after.split_once("*/").map_or("", |(_, tail)| tail);
        }
        plain.push_str(rest);
        let mut rest = plain.as_str();
        while let Some((head, tail)) = rest.split_once('{') {
            let mut head = head.trim();
            while head.starts_with('@') && head.contains(';') {
                self.external |= head.starts_with("@import");
                head = head.split_once(';').map_or("", |(_, next)| next.trim());
            }
            if head.starts_with('@') {
                self.skipped = true;
                self.external |= head.starts_with("@font-face") && tail.contains("url(");
                let mut depth = 1;
                let end = tail.bytes().position(|byte| {
                    depth += i32::from(byte == b'{') - i32::from(byte == b'}');
                    depth == 0
                });
                rest = end.map_or("", |end| &tail[end + 1..]);
                continue;
            }
            let Some((body, next)) = tail.split_once('}') else { break };
            let values: Vec<(String, String)> = declarations(body).take(64).map(|(name, value)| (name.into(), value.into())).collect();
            for text in head.split(',') {
                match selector(text.trim()) {
                    Some(selector) if self.rules.len() < MAXIMUM_RULES => {
                        let weight = u32::from(selector.id.is_some()) * 10_000 + selector.classes.len() as u32 * 100 + u32::from(selector.name.is_some());
                        self.rules.push((weight, selector, values.clone()));
                    }
                    _ => self.skipped = true,
                }
            }
            rest = next;
        }
        self.external |= rest.trim().starts_with("@import");
        self.rules.sort_by_key(|rule| rule.0);
    }

    /// 🧮️ The properties of `element` by rising priority: attributes, rules by specificity, inline style, then `!important`.
    pub fn cascade<'a>(&'a self, element: &'a Element) -> Vec<(&'a str, &'a str)> {
        let classes = element.attribute("class").unwrap_or_default();
        let matched = self.rules.iter().filter(|(_, selector, _)| {
            selector.name.as_deref().is_none_or(|name| name == element.name)
                && selector.id.as_deref().is_none_or(|id| element.attribute("id") == Some(id))
                && selector.classes.iter().all(|class| classes.split_whitespace().any(|own| own == class))
        });
        let mut out: Vec<(&str, &str)> = element.attributes.iter().map(|(name, value)| (name.as_str(), value.as_str())).collect();
        let mut important = Vec::new();
        let declared = matched.flat_map(|(_, _, values)| values.iter().map(|(name, value)| (name.as_str(), value.as_str())));
        for (name, value) in declared.chain(element.attribute("style").into_iter().flat_map(declarations)) {
            match value.strip_suffix("important").and_then(|value| value.trim_end().strip_suffix('!')) {
                Some(value) => important.push((name, value.trim_end())),
                None => out.push((name, value)),
            }
        }
        out.extend(important);
        out
    }
}

fn selector(text: &str) -> Option<Selector> {
    if text.is_empty() || text.contains([' ', '>', '+', '~', '[', ':']) {
        return None;
    }
    let mut out = Selector::default();
    let mut start = 0;
    let ends = text.char_indices().skip(1).filter(|(_, character)| matches!(character, '.' | '#')).map(|(at, _)| at).chain([text.len()]);
    for end in ends {
        let part = &text[start..end];
        match part.as_bytes().first() {
            Some(b'.') => out.classes.push(part[1..].into()),
            Some(b'#') => out.id = Some(part[1..].into()),
            Some(b'*') => {}
            _ => out.name = Some(part.into()),
        }
        start = end;
    }
    Some(out)
}
