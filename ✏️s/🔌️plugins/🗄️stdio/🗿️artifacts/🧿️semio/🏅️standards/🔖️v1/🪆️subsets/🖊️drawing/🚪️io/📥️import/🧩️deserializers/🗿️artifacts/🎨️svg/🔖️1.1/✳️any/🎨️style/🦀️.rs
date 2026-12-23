//! 🎨️ The SVG cascade: presentation attributes, simple style sheet selectors, inline declarations, CSS colours and lengths.
//! @see <https://www.w3.org/TR/SVG11/styling.html>

use semio_s_artifact_stdio_semio_base::schema::geometry::SemioRgba;
use semio_s_artifact_stdio_semio_drawing::io::refusal::Notice;
use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
use std::collections::BTreeMap;

use super::loss::{note, SvgLossCode};

/// 📚️ `name:rrggbb` of every CSS named colour.
pub const NAMED_COLOURS: &str = "aliceblue:f0f8ff antiquewhite:faebd7 aqua:00ffff aquamarine:7fffd4 azure:f0ffff beige:f5f5dc bisque:ffe4c4 black:000000 blanchedalmond:ffebcd blue:0000ff blueviolet:8a2be2 brown:a52a2a burlywood:deb887 cadetblue:5f9ea0 chartreuse:7fff00 chocolate:d2691e coral:ff7f50 cornflowerblue:6495ed cornsilk:fff8dc crimson:dc143c cyan:00ffff darkblue:00008b darkcyan:008b8b darkgoldenrod:b8860b darkgray:a9a9a9 darkgreen:006400 darkgrey:a9a9a9 darkkhaki:bdb76b darkmagenta:8b008b darkolivegreen:556b2f darkorange:ff8c00 darkorchid:9932cc darkred:8b0000 darksalmon:e9967a darkseagreen:8fbc8f darkslateblue:483d8b darkslategray:2f4f4f darkslategrey:2f4f4f darkturquoise:00ced1 darkviolet:9400d3 deeppink:ff1493 deepskyblue:00bfff dimgray:696969 dimgrey:696969 dodgerblue:1e90ff firebrick:b22222 floralwhite:fffaf0 forestgreen:228b22 fuchsia:ff00ff gainsboro:dcdcdc ghostwhite:f8f8ff gold:ffd700 goldenrod:daa520 gray:808080 green:008000 greenyellow:adff2f grey:808080 honeydew:f0fff0 hotpink:ff69b4 indianred:cd5c5c indigo:4b0082 ivory:fffff0 khaki:f0e68c lavender:e6e6fa lavenderblush:fff0f5 lawngreen:7cfc00 lemonchiffon:fffacd lightblue:add8e6 lightcoral:f08080 lightcyan:e0ffff lightgoldenrodyellow:fafad2 lightgray:d3d3d3 lightgreen:90ee90 lightgrey:d3d3d3 lightpink:ffb6c1 lightsalmon:ffa07a lightseagreen:20b2aa lightskyblue:87cefa lightslategray:778899 lightslategrey:778899 lightsteelblue:b0c4de lightyellow:ffffe0 lime:00ff00 limegreen:32cd32 linen:faf0e6 magenta:ff00ff maroon:800000 mediumaquamarine:66cdaa mediumblue:0000cd mediumorchid:ba55d3 mediumpurple:9370db mediumseagreen:3cb371 mediumslateblue:7b68ee mediumspringgreen:00fa9a mediumturquoise:48d1cc mediumvioletred:c71585 midnightblue:191970 mintcream:f5fffa mistyrose:ffe4e1 moccasin:ffe4b5 navajowhite:ffdead navy:000080 oldlace:fdf5e6 olive:808000 olivedrab:6b8e23 orange:ffa500 orangered:ff4500 orchid:da70d6 palegoldenrod:eee8aa palegreen:98fb98 paleturquoise:afeeee palevioletred:db7093 papayawhip:ffefd5 peachpuff:ffdab9 peru:cd853f pink:ffc0cb plum:dda0dd powderblue:b0e0e6 purple:800080 rebeccapurple:663399 red:ff0000 rosybrown:bc8f8f royalblue:4169e1 saddlebrown:8b4513 salmon:fa8072 sandybrown:f4a460 seagreen:2e8b57 seashell:fff5ee sienna:a0522d silver:c0c0c0 skyblue:87ceeb slateblue:6a5acd slategray:708090 slategrey:708090 snow:fffafa springgreen:00ff7f steelblue:4682b4 tan:d2b48c teal:008080 thistle:d8bfd8 tomato:ff6347 turquoise:40e0d0 violet:ee82ee wheat:f5deb3 white:ffffff whitesmoke:f5f5f5 yellow:ffff00 yellowgreen:9acd32";

const INHERITED: &[&str] = &["fill", "fill-opacity", "fill-rule", "stroke", "stroke-width", "stroke-opacity", "stroke-linecap", "stroke-linejoin", "stroke-miterlimit", "stroke-dasharray", "stroke-dashoffset", "color", "visibility", "clip-rule", "font-family", "font-size", "font-style", "font-weight", "text-anchor", "letter-spacing", "word-spacing", "text-decoration", "marker", "marker-start", "marker-mid", "marker-end", "paint-order"];
const OWN: &[&str] = &["opacity", "display", "clip-path", "mask", "filter", "mix-blend-mode", "vector-effect", "stop-color", "stop-opacity", "transform-origin"];

/// 🧬️ The properties an element states itself and those it passes on to its children.
#[derive(Clone, Default)]
pub struct Computed {
    pub inherited: BTreeMap<String, String>,
    pub own: BTreeMap<String, String>,
}

impl Computed {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.own.get(name).or_else(|| self.inherited.get(name)).map(String::as_str)
    }
}

/// 📏️ One style sheet rule with a compound selector of a type, ids and classes.
pub struct Rule {
    tag: Option<String>,
    ids: Vec<String>,
    classes: Vec<String>,
    weight: usize,
    declarations: Vec<(String, String, bool)>,
}

/// 🧩️ `key:value` pairs of a declaration block with their `!important` mark.
pub fn declarations(text: &str) -> Vec<(String, String, bool)> {
    let mut parts = vec![String::new()];
    let (mut quote, mut depth) = (None, 0usize);
    for ch in text.chars() {
        match quote {
            Some(mark) => {
                if ch == mark {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                ';' if depth == 0 => {
                    parts.push(String::new());
                    continue;
                }
                _ => {}
            },
        }
        if let Some(part) = parts.last_mut() {
            part.push(ch);
        }
    }
    parts
        .iter()
        .filter_map(|part| {
            let (key, value) = part.split_once(':')?;
            let (mut value, mut important) = (value.trim(), false);
            if let Some((head, tail)) = value.rsplit_once('!') {
                if tail.trim().eq_ignore_ascii_case("important") {
                    value = head.trim_end();
                    important = true;
                }
            }
            let key = key.trim().to_ascii_lowercase();
            (!key.is_empty() && !value.is_empty()).then(|| (key, value.to_owned(), important))
        })
        .collect()
}

fn selector(source: &str) -> Option<(Option<String>, Vec<String>, Vec<String>)> {
    let (mut tag, mut ids, mut classes) = (None, Vec::new(), Vec::new());
    let mut rest = source;
    let mut first = true;
    while !rest.is_empty() {
        let mark = rest.chars().next()?;
        let body = if matches!(mark, '.' | '#' | '*') { &rest[1..] } else { rest };
        let end = body.find(|ch: char| !(ch.is_alphanumeric() || ch == '_' || ch == '-')).unwrap_or(body.len());
        let (name, after) = body.split_at(end);
        match mark {
            '*' if first => {
                rest = body;
                first = false;
                continue;
            }
            '.' if !name.is_empty() => classes.push(name.to_owned()),
            '#' if !name.is_empty() => ids.push(name.to_owned()),
            _ if first && !name.is_empty() && mark.is_alphabetic() => tag = Some(name.to_owned()),
            _ => return None,
        }
        rest = after;
        first = false;
    }
    (!source.is_empty()).then_some((tag, ids, classes))
}

/// 📜️ The rules of one style sheet in document order; unsupported selectors and at-rules are reported.
pub fn style_sheet(css: &str, rules: &mut Vec<Rule>, notices: &mut Vec<Notice>) {
    let mut text = String::new();
    let mut rest = css;
    while let Some(open) = rest.find("/*") {
        text.push_str(&rest[..open]);
        rest = rest[open + 2..].find("*/").map_or("", |close| &rest[open + 2 + close + 2..]);
    }
    text.push_str(rest);
    let text = text.replace("<!--", "").replace("-->", "");
    let mut rest = text.trim_start();
    while let Some(open) = rest.find(['{', ';']) {
        let head = rest[..open].trim();
        if rest.as_bytes()[open] == b';' {
            note(notices, SvgLossCode::StyleRule, head);
            rest = rest[open + 1..].trim_start();
            continue;
        }
        let mut depth = 0usize;
        let close = rest[open..].char_indices().find(|(_, ch)| {
            match ch {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        let end = close.map_or(rest.len(), |(at, _)| open + at);
        if head.starts_with('@') {
            note(notices, SvgLossCode::StyleRule, head);
        } else {
            let body = declarations(&rest[open + 1..end]);
            for source in head.split(',').map(str::trim) {
                match selector(source) {
                    Some((tag, ids, classes)) => {
                        let weight = ids.len() * 1_000_000 + classes.len() * 1_000 + usize::from(tag.is_some());
                        rules.push(Rule { tag, ids, classes, weight, declarations: body.clone() });
                    }
                    None => note(notices, SvgLossCode::StyleRule, source),
                }
            }
        }
        rest = rest.get(end + 1..).unwrap_or("").trim_start();
    }
}

pub fn attribute<'a>(attrs: &'a [XmlAttr], name: &str) -> Option<&'a str> {
    attrs.iter().find(|attr| attr.name == name).map(|attr| attr.value.as_str())
}

fn valid(name: &str, value: &str) -> bool {
    match name {
        "fill" | "stroke" => value == "none" || value.starts_with("url(") || value.eq_ignore_ascii_case("currentColor") || colour(value).is_some(),
        "stop-color" => value.eq_ignore_ascii_case("currentColor") || colour(value).is_some(),
        "color" => colour(value).is_some(),
        "fill-opacity" | "stroke-opacity" | "stop-opacity" | "opacity" => fraction(value).is_some(),
        "stroke-width" => length(value, 1.0, 16.0).is_some_and(|width| width >= 0.0),
        "stroke-linecap" => matches!(value, "butt" | "round" | "square"),
        "stroke-linejoin" => matches!(value, "miter" | "round" | "bevel"),
        "stroke-miterlimit" => value.parse::<f64>().is_ok_and(|limit| limit.is_finite() && limit >= 1.0),
        "stroke-dasharray" => value == "none" || value.split([',', ' ', '\t', '\n', '\r']).filter(|part| !part.is_empty()).all(|part| length(part, 1.0, 16.0).is_some_and(|dash| dash >= 0.0)),
        _ => true,
    }
}

/// 🌊️ Presentation attributes, then style sheet rules by specificity, then the `style` attribute, then `!important`.
pub fn cascade(tag: &str, attrs: &[XmlAttr], rules: &[Rule], parent: &Computed, notices: &mut Vec<Notice>) -> Computed {
    let mut stated: BTreeMap<String, (String, bool)> = BTreeMap::new();
    let mut state = |name: &str, value: &str, important: bool, notices: &mut Vec<Notice>| {
        let value = value.trim();
        if !INHERITED.contains(&name) && !OWN.contains(&name) || stated.get(name).is_some_and(|(_, held)| *held && !important) {
            return;
        }
        if matches!(value, "inherit" | "unset" | "initial") || valid(name, value) {
            stated.insert(name.to_owned(), (value.to_owned(), important));
        } else {
            note(notices, SvgLossCode::ValueIgnored, &format!("{name}: {value}"));
        }
    };
    for attr in attrs {
        state(&attr.name, &attr.value, false, notices);
    }
    let classes: Vec<&str> = attribute(attrs, "class").map(|value| value.split_ascii_whitespace().collect()).unwrap_or_default();
    let id = attribute(attrs, "id");
    let mut matching: Vec<&Rule> = rules.iter().filter(|rule| rule.tag.as_deref().is_none_or(|wanted| wanted == tag) && rule.ids.iter().all(|wanted| id == Some(wanted.as_str())) && rule.classes.iter().all(|wanted| classes.contains(&wanted.as_str()))).collect();
    matching.sort_by_key(|rule| rule.weight);
    for (name, value, important) in matching.iter().flat_map(|rule| &rule.declarations) {
        state(name, value, *important, notices);
    }
    for (name, value, important) in attribute(attrs, "style").map(declarations).unwrap_or_default() {
        state(&name, &value, important, notices);
    }
    let mut computed = Computed { inherited: parent.inherited.clone(), own: BTreeMap::new() };
    for (name, (value, _)) in stated {
        let inherited = INHERITED.contains(&name.as_str());
        match value.as_str() {
            "inherit" => {
                if let Some(value) = parent.own.get(&name).filter(|_| !inherited) {
                    computed.own.insert(name, value.clone());
                }
            }
            "initial" => {
                computed.inherited.remove(&name);
            }
            "unset" => {}
            _ if inherited => {
                computed.inherited.insert(name, value);
            }
            _ => {
                computed.own.insert(name, value);
            }
        }
    }
    computed
}

/// 🔢️ A number or percentage as a fraction limited to 0..1.
pub fn fraction(text: &str) -> Option<f64> {
    let text = text.trim();
    let value = match text.strip_suffix('%') {
        Some(percent) => percent.trim().parse::<f64>().ok()? / 100.0,
        None => text.parse::<f64>().ok()?,
    };
    value.is_finite().then(|| value.clamp(0.0, 1.0))
}

/// 📏️ A CSS length in user units; percentages refer to `whole`, font units to `font`.
pub fn length(text: &str, whole: f64, font: f64) -> Option<f64> {
    let text = text.trim();
    let unit_at = text.char_indices().rev().take_while(|(_, ch)| ch.is_ascii_alphabetic() || *ch == '%').last().map_or(text.len(), |(at, _)| at);
    let (number, unit) = text.split_at(unit_at);
    let factor = match unit.to_ascii_lowercase().as_str() {
        "" | "px" => 1.0,
        "pt" => 96.0 / 72.0,
        "pc" => 16.0,
        "in" => 96.0,
        "cm" => 96.0 / 2.54,
        "mm" => 96.0 / 25.4,
        "q" => 96.0 / 101.6,
        "em" => font,
        "ex" => font / 2.0,
        "rem" => 16.0,
        "%" => whole / 100.0,
        _ => return None,
    };
    let value = number.trim().parse::<f64>().ok()? * factor;
    value.is_finite().then_some(value)
}

fn rgb(r: f64, g: f64, b: f64, a: f64) -> SemioRgba {
    SemioRgba { r: r.clamp(0.0, 1.0) as f32, g: g.clamp(0.0, 1.0) as f32, b: b.clamp(0.0, 1.0) as f32, a: a.clamp(0.0, 1.0) as f32 }
}

fn hsl(hue: f64, saturation: f64, lightness: f64, alpha: f64) -> SemioRgba {
    let channel = |offset: f64| {
        let k = (offset + hue / 30.0).rem_euclid(12.0);
        lightness - saturation * lightness.min(1.0 - lightness) * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    rgb(channel(0.0), channel(8.0), channel(4.0), alpha)
}

/// 🎨️ A CSS colour: hex, `rgb()`, `rgba()`, `hsl()`, `hsla()`, a named colour or `transparent`.
pub fn colour(text: &str) -> Option<SemioRgba> {
    let text = text.trim().to_ascii_lowercase();
    if let Some(hex) = text.strip_prefix('#') {
        let digits: Vec<u32> = hex.chars().map(|digit| digit.to_digit(16)).collect::<Option<_>>()?;
        let bytes: Vec<u32> = match digits.len() {
            3 | 4 => digits.iter().map(|digit| digit * 17).collect(),
            6 | 8 => digits.chunks(2).map(|pair| pair[0] * 16 + pair[1]).collect(),
            _ => return None,
        };
        let part = |i: usize| f64::from(bytes.get(i).copied().unwrap_or(255)) / 255.0;
        return Some(rgb(part(0), part(1), part(2), part(3)));
    }
    if text == "transparent" {
        return Some(rgb(0.0, 0.0, 0.0, 0.0));
    }
    let Some((function, inner)) = text.strip_suffix(')').and_then(|body| body.split_once('(')) else {
        let named = NAMED_COLOURS.split(' ').find_map(|row| row.split_once(':').filter(|(name, _)| *name == text).map(|(_, hex)| hex))?;
        return colour(&format!("#{named}"));
    };
    let parts: Vec<&str> = inner.split([',', ' ', '/']).filter(|part| !part.is_empty()).collect();
    if parts.len() != 3 && parts.len() != 4 {
        return None;
    }
    let alpha = match parts.get(3) {
        Some(part) => fraction(part)?,
        None => 1.0,
    };
    match function.trim() {
        "rgb" | "rgba" => {
            let channel = |part: &str| if part.ends_with('%') { fraction(part) } else { part.parse::<f64>().ok().filter(|value| value.is_finite()).map(|value| value / 255.0) };
            Some(rgb(channel(parts[0])?, channel(parts[1])?, channel(parts[2])?, alpha))
        }
        "hsl" | "hsla" => {
            let hue = match parts[0].strip_suffix("turn") {
                Some(turns) => turns.parse::<f64>().ok()? * 360.0,
                None => parts[0].trim_end_matches("deg").parse::<f64>().ok()?,
            };
            hue.is_finite().then_some(())?;
            Some(hsl(hue, fraction(parts[1])?, fraction(parts[2])?, alpha))
        }
        _ => None,
    }
}
