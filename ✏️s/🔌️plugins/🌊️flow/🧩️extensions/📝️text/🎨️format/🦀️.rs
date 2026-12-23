//! 🎨️ Numbers as readers of a locale write them, and templates with named places.
//! @see https://cldr.unicode.org/ (separators of the offered locales)

use super::work::{boolean_or, integer_or, number_value, output, refuse, scalar_string, text_input, text_or, text_value, Tick, Work, TEXT_LIMIT};
use flow_extension_sdk::authoring::{atom_of, read_number};
use neural_engine::{Atom, Dictionary, EvalError, Value, SCHEMA_KEY};
use std::collections::BTreeMap;

const DECIMALS_LIMIT: i64 = 20;
const DEPTH_LIMIT: usize = 8;

/// 🌍️ Separators of one locale.
#[derive(Clone, Copy)]
pub struct Locale {
    decimal: char,
    group: Option<char>,
    /// 🔢️ Digits an integer part needs beyond one group before it is grouped.
    minimum_grouping: usize,
}

/// 🌍️ The offered locales; the empty name writes a point and never groups unless asked, then with a comma.
pub fn locale(name: &str) -> Result<Locale, EvalError> {
    let (decimal, group, minimum_grouping) = match name {
        "" | "en" => ('.', ',', 1),
        "de" | "pt-BR" | "nl" => (',', '.', 1),
        "de-CH" => ('.', '\'', 1),
        "de-AT" => (',', '\u{a0}', 1),
        "fr" => (',', '\u{202f}', 1),
        "es" | "it" => (',', '.', 2),
        "pl" => (',', '\u{a0}', 2),
        _ => return Err(refuse(format!("locale {name} is not one of en, de, de-CH, de-AT, fr, es, it, pt-BR, nl, pl"))),
    };
    Ok(Locale { decimal, group: Some(group), minimum_grouping })
}

fn rounded(number: f64, decimals: usize) -> (String, String) {
    let written = number.abs().to_string();
    let (integer, fraction) = written.split_once('.').unwrap_or((&written, ""));
    let mut digits: Vec<u8> = integer.bytes().chain(fraction.bytes().chain(std::iter::repeat(b'0')).take(decimals)).collect();
    let mut length = integer.len();
    if fraction.as_bytes().get(decimals).is_some_and(|&next| next >= b'5') {
        let mut at = digits.len();
        loop {
            if at == 0 {
                digits.insert(0, b'1');
                length += 1;
                break;
            }
            at -= 1;
            if digits[at] == b'9' {
                digits[at] = b'0';
            } else {
                digits[at] += 1;
                break;
            }
        }
    }
    let text: String = digits.into_iter().map(char::from).collect();
    (text[..length].to_owned(), text[length..].to_owned())
}

/// 🔢️ Writes a number; `decimals` rounds half away from zero, `None` keeps the shortest exact form.
pub fn format_number(number: f64, decimals: Option<usize>, grouping: bool, locale: Locale) -> String {
    let decimals = decimals.unwrap_or_else(|| number.abs().to_string().split_once('.').map_or(0, |(_, fraction)| fraction.len()));
    let (integer, fraction) = rounded(number, decimals);
    let mut result = String::new();
    if number < 0.0 && integer.bytes().chain(fraction.bytes()).any(|digit| digit != b'0') {
        result.push('-');
    }
    let grouped = grouping && integer.len() >= 3 + locale.minimum_grouping;
    for (index, digit) in integer.chars().enumerate() {
        if grouped && index > 0 && (integer.len() - index) % 3 == 0 {
            result.extend(locale.group);
        }
        result.push(digit);
    }
    if !fraction.is_empty() {
        result.push(locale.decimal);
        result.push_str(&fraction);
    }
    result
}

/// 🔍️ Reads a number written for a locale; group separators have to stand before every third digit.
pub fn parse_number(text: &str, name: &str) -> Result<f64, EvalError> {
    let locale = locale(name)?;
    let refusal = || refuse(format!("{:?} is not a number", text.chars().take(40).collect::<String>()));
    let trimmed = text.trim();
    let (negative, body) = match trimmed.strip_prefix(['-', '−']) {
        Some(body) => (true, body),
        None => (false, trimmed.strip_prefix('+').unwrap_or(trimmed)),
    };
    let (mantissa, exponent) = match body.find(['e', 'E']) {
        Some(at) => (&body[..at], Some(&body[at + 1..])),
        None => (body, None),
    };
    let (integer, fraction) = match mantissa.split_once(locale.decimal) {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (mantissa, None),
    };
    let digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let groups: Vec<&str> = match locale.group.filter(|_| !name.is_empty()) {
        Some(group) => integer.split(group).collect(),
        None => vec![integer],
    };
    let grouped = groups.len() == 1 || (groups[0].len() <= 3 && !groups[0].is_empty() && groups[1..].iter().all(|group| group.len() == 3));
    if !grouped || !groups.iter().all(|group| digits(group)) || !fraction.is_none_or(digits) || (integer.is_empty() && fraction.is_none_or(str::is_empty)) {
        return Err(refusal());
    }
    let mut plain = String::from(if negative { "-" } else { "" });
    plain.extend(groups);
    if let Some(fraction) = fraction {
        plain.push('.');
        plain.push_str(fraction);
    }
    if let Some(exponent) = exponent {
        let power = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        if power.is_empty() || !digits(power) {
            return Err(refusal());
        }
        plain.push('e');
        plain.push_str(exponent);
    }
    plain.parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(refusal)
}

fn decimals_input(decimals: i64) -> Result<Option<usize>, EvalError> {
    match decimals {
        -1 => Ok(None),
        0..=DECIMALS_LIMIT => Ok(Some(decimals as usize)),
        _ => Err(refuse("decimals expects -1 or a number from 0 to 20")),
    }
}

/// 🔢️ Writes a number for a locale.
pub fn from_number(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let number = read_number(input, "number")?;
    let decimals = decimals_input(integer_or(input, "decimals", -1)?)?;
    let grouping = boolean_or(input, "grouping", false)?;
    let locale = locale(&text_or(input, "locale", "")?)?;
    Work::new(&tick, 1, async move { Ok(output("text", text_value(format_number(number, decimals, grouping, locale)))) })
}

/// 🔟️ Reads a number from a text.
pub fn parse_number_operator(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let name = text_or(input, "locale", "")?;
    Work::new(&tick.clone(), text.len(), async move {
        tick.advance(text.len()).await;
        Ok(output("number", number_value(parse_number(&text, &name)?)))
    })
}

#[derive(Clone)]
enum Scalar {
    Number(f64),
    Written(String),
}

fn flatten(value: &Value, path: &str, depth: usize, values: &mut BTreeMap<String, Scalar>) {
    if let Some(atom) = atom_of(value) {
        let scalar = match atom {
            Atom::Decimal(number) => Some(Scalar::Number(*number)),
            Atom::Integer(number) => Some(Scalar::Number(*number as f64)),
            _ => scalar_string(value).map(Scalar::Written),
        };
        if let Some(scalar) = scalar {
            values.insert(path.to_owned(), scalar);
        }
    } else if let Value::Dictionary(dictionary) = value {
        if depth < DEPTH_LIMIT {
            for (key, entry) in dictionary.iter().filter(|(key, _)| key.as_str() != SCHEMA_KEY) {
                flatten(entry, &if path.is_empty() { key.clone() } else { format!("{path}.{key}") }, depth + 1, values);
            }
        }
    }
}

struct Spec {
    fill: char,
    align: Option<char>,
    sign: bool,
    width: usize,
    grouping: bool,
    precision: Option<usize>,
    percent: bool,
}

fn spec(text: &str) -> Option<Spec> {
    let mut spec = Spec { fill: ' ', align: None, sign: false, width: 0, grouping: false, precision: None, percent: false };
    let characters: Vec<char> = text.chars().collect();
    let mut at = 0;
    let is_align = |character: Option<&char>| character.is_some_and(|character| matches!(character, '<' | '>' | '^'));
    if is_align(characters.get(1)) {
        (spec.fill, spec.align, at) = (characters[0], Some(characters[1]), 2);
    } else if is_align(characters.first()) {
        (spec.align, at) = (Some(characters[0]), 1);
    }
    let take = |expected: char, at: &mut usize| {
        let found = characters.get(*at) == Some(&expected);
        *at += usize::from(found);
        found
    };
    spec.sign = take('+', &mut at);
    if take('0', &mut at) && spec.align.is_none() {
        (spec.fill, spec.align) = ('0', Some('='));
    }
    let number = |at: &mut usize| {
        let digits: String = characters[*at..].iter().take_while(|character| character.is_ascii_digit()).collect();
        *at += digits.len();
        digits
    };
    let width = number(&mut at);
    if !width.is_empty() {
        spec.width = width.parse().ok().filter(|&width| width <= 1000)?;
    }
    spec.grouping = take(',', &mut at);
    if take('.', &mut at) {
        spec.precision = Some(number(&mut at).parse().ok().filter(|&precision| precision <= DECIMALS_LIMIT as usize)?);
    }
    spec.percent = take('%', &mut at);
    (at == characters.len()).then_some(spec)
}

fn placed(value: &Scalar, spec: &Spec, locale: Locale, name: &str) -> Result<String, EvalError> {
    let mut sign = String::new();
    let mut body;
    match value {
        Scalar::Number(number) => {
            let number = if spec.percent { number * 100.0 } else { *number };
            if !number.is_finite() {
                return Err(refuse(format!("{name} is not a finite number")));
            }
            body = format_number(number, spec.precision, spec.grouping, locale);
            if let Some(rest) = body.strip_prefix('-') {
                (sign, body) = ("-".to_owned(), rest.to_owned());
            } else if spec.sign {
                sign.push('+');
            }
            if spec.percent {
                body.push('%');
            }
        }
        Scalar::Written(text) => {
            if spec.precision.is_some() || spec.grouping || spec.percent || spec.sign {
                return Err(refuse(format!("{name} is not a number")));
            }
            body = text.clone();
        }
    }
    let align = spec.align.unwrap_or(if matches!(value, Scalar::Number(_)) { '>' } else { '<' });
    let missing = spec.width.saturating_sub(sign.chars().count() + semio_ui_tui_core::text::clusters(&body).count());
    let filled = |count: usize| std::iter::repeat_n(spec.fill, count).collect::<String>();
    Ok(match align {
        '<' => sign + &body + &filled(missing),
        '^' => filled(missing / 2) + &sign + &body + &filled(missing - missing / 2),
        '=' => sign + &filled(missing) + &body,
        _ => filled(missing) + &sign + &body,
    })
}

/// 🧩️ Fills the places `{name}`, `{name:spec}`, `{}` of a template; `{{` and `}}` write braces.
pub fn format(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let template = text_input(input, "template")?;
    let locale = locale(&text_or(input, "locale", "")?)?;
    let mut values = BTreeMap::new();
    if let Some(value) = input.get("values").filter(|value| !value.is_null()) {
        if atom_of(value).is_some() {
            flatten(value, "value", 0, &mut values);
        } else {
            flatten(value, "", 0, &mut values);
        }
    }
    let weight = template.len() + values.len();
    Work::new(&tick.clone(), weight, async move {
        let mut result = String::new();
        let mut rest = template.as_str();
        let mut positional = 0usize;
        while let Some(at) = rest.find(['{', '}']) {
            result.push_str(&rest[..at]);
            let brace = &rest[at..at + 1];
            let position = template.len() - rest.len() + at;
            let column = || template[..position].chars().count() + 1;
            if rest[at + 1..].starts_with(brace) {
                result.push_str(brace);
                rest = &rest[at + 2..];
            } else {
                let close = rest[at + 1..].find(['{', '}']).map(|close| at + 1 + close).filter(|&close| brace == "{" && rest[close..].starts_with('}')).ok_or_else(|| refuse(format!("template: unmatched {brace} at character {}", column())))?;
                let field = &rest[at + 1..close];
                let (key, written) = field.split_once(':').unwrap_or((field, ""));
                let key = if key.is_empty() {
                    positional += 1;
                    let index = (positional - 1).to_string();
                    if !values.contains_key(&index) && positional == 1 && values.contains_key("value") { "value".to_owned() } else { index }
                } else {
                    key.to_owned()
                };
                let value = values.get(&key).ok_or_else(|| refuse(format!("template: no value named {key}")))?;
                let spec = spec(written).ok_or_else(|| refuse(format!("template: unknown format {written:?} at character {}", column())))?;
                result.push_str(&placed(value, &spec, locale, &key)?);
                rest = &rest[close + 1..];
            }
            if result.len() > TEXT_LIMIT {
                return Err(refuse("the result is longer than 4 MiB"));
            }
            tick.advance(at + 1).await;
        }
        result.push_str(rest);
        Ok(output("text", text_value(result)))
    })
}
