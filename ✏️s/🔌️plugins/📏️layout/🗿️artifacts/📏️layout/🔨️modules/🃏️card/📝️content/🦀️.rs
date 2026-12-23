//! 📝️ The card's content: a flat record of fields, stored in the document as one canonical JSON object.
//!
//! Canonical means: keys in byte order, no whitespace, shortest round-trip numbers and minimal escapes, so equal content
//! has equal text and the text itself is the cache key.

use crate::descriptor::{CardDescriptor, CardField, CardFieldKind};
use crate::drawing::CardColor;
use std::collections::BTreeMap;

/// 🔤️ One field value. A color is the text `#rrggbbaa`.
#[derive(Clone, Debug, PartialEq)]
pub enum CardValue {
    Text(String),
    Number(f64),
    Flag(bool),
}

/// ⚠️ Why a record was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CardContentError {
    Syntax { at: usize },
    DuplicateKey { key: String },
    UnknownField { key: String },
    InvalidField { key: String },
}

impl std::fmt::Display for CardContentError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Syntax { at } => write!(formatter, "card content is not a flat JSON object at byte {at}"),
            Self::DuplicateKey { key } => write!(formatter, "card content names {key} twice"),
            Self::UnknownField { key } => write!(formatter, "card content names the unknown field {key}"),
            Self::InvalidField { key } => write!(formatter, "card content holds an invalid value for {key}"),
        }
    }
}

impl std::error::Error for CardContentError {}

/// 📝️ The authored fields; a field that is absent reads as its default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardContent {
    fields: BTreeMap<String, CardValue>,
}

impl CardContent {
    /// 📥️ Reads a flat JSON object; an empty text is an empty record.
    pub fn parse(text: &str) -> Result<Self, CardContentError> {
        if text.is_empty() {
            return Ok(Self::default());
        }
        let mut reader = Reader { text, at: 0 };
        let mut fields = BTreeMap::new();
        reader.expect(b'{')?;
        if !reader.take(b'}') {
            loop {
                let key = reader.string()?;
                reader.expect(b':')?;
                let value = reader.value()?;
                if fields.insert(key.clone(), value).is_some() {
                    return Err(CardContentError::DuplicateKey { key });
                }
                if reader.take(b'}') {
                    break;
                }
                reader.expect(b',')?;
            }
        }
        reader.space();
        if reader.at == text.len() { Ok(Self { fields }) } else { Err(reader.syntax()) }
    }

    /// 📤️ Writes the canonical text.
    pub fn canonical(&self) -> String {
        let mut out = String::from("{");
        for (index, (key, value)) in self.fields.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            write_string(&mut out, key);
            out.push(':');
            match value {
                CardValue::Text(text) => write_string(&mut out, text),
                CardValue::Number(number) => out.push_str(&format!("{}", if *number == 0.0 { 0.0 } else { *number })),
                CardValue::Flag(flag) => out.push_str(if *flag { "true" } else { "false" }),
            }
        }
        out.push('}');
        out
    }

    /// 🖊️ The same record with one field set.
    #[must_use]
    pub fn with(mut self, key: &str, value: CardValue) -> Self {
        self.fields.insert(key.into(), value);
        self
    }

    /// 🔎️ The authored value of `key`.
    pub fn get(&self, key: &str) -> Option<&CardValue> {
        self.fields.get(key)
    }

    /// 🗂️ The authored fields in key order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &CardValue)> {
        self.fields.iter().map(|(key, value)| (key.as_str(), value))
    }

    /// ✅️ Admits the record against a descriptor.
    pub fn validate(&self, descriptor: &CardDescriptor) -> Result<(), CardContentError> {
        for (key, value) in &self.fields {
            let field = descriptor.field(key).ok_or_else(|| CardContentError::UnknownField { key: key.clone() })?;
            if !admits(field, value) {
                return Err(CardContentError::InvalidField { key: key.clone() });
            }
        }
        Ok(())
    }

    fn resolved(&self, descriptor: &CardDescriptor, key: &str) -> Option<CardValue> {
        self.fields.get(key).cloned().or_else(|| descriptor.field(key).and_then(|field| default_of(field)))
    }

    /// 🔤️ The text of `key`, or its default.
    pub fn text(&self, descriptor: &CardDescriptor, key: &str) -> String {
        match self.resolved(descriptor, key) {
            Some(CardValue::Text(text)) => text,
            _ => String::new(),
        }
    }

    /// 🔢️ The number of `key`, or its default.
    pub fn number(&self, descriptor: &CardDescriptor, key: &str) -> f64 {
        match self.resolved(descriptor, key) {
            Some(CardValue::Number(number)) => number,
            _ => 0.0,
        }
    }

    /// 🚩️ The flag of `key`, or its default.
    pub fn flag(&self, descriptor: &CardDescriptor, key: &str) -> bool {
        matches!(self.resolved(descriptor, key), Some(CardValue::Flag(true)))
    }

    /// 🎨️ The color of `key`, or its default.
    pub fn color(&self, descriptor: &CardDescriptor, key: &str) -> CardColor {
        parse_color(&self.text(descriptor, key)).unwrap_or([0.0, 0.0, 0.0, 1.0])
    }
}

const LONGEST_CANONICAL_NUMBER: usize = 400;

#[derive(Clone, Copy, Debug, Default)]
enum ScanPhase {
    #[default]
    Open,
    First,
    Key { start: usize },
    Order { start: usize, held: usize, next: usize },
    Value,
    Text,
    Next,
}

/// 🪜️ A resumable, allocation-free test that a text is exactly what [`CardContent::canonical`] writes for it.
#[derive(Clone, Copy, Debug, Default)]
pub struct CanonicalScan {
    at: usize,
    key: Option<usize>,
    phase: ScanPhase,
}

impl CanonicalScan {
    /// 👣️ Reads on for about `budget` bytes; `None` asks for another turn with the same text.
    pub fn step(&mut self, text: &str, budget: usize) -> Option<bool> {
        let bytes = text.as_bytes();
        let mut spent = 0;
        while spent < budget.max(1) {
            let before = self.at;
            match self.phase {
                ScanPhase::Open => {
                    if bytes.first() != Some(&b'{') {
                        return Some(false);
                    }
                    self.at = 1;
                    self.phase = ScanPhase::First;
                }
                ScanPhase::First if bytes.get(self.at) == Some(&b'}') => return Some(self.at + 1 == bytes.len()),
                ScanPhase::First => {
                    if bytes.get(self.at) != Some(&b'"') {
                        return Some(false);
                    }
                    self.at += 1;
                    self.phase = ScanPhase::Key { start: self.at };
                }
                ScanPhase::Key { start } => match canonical_unit(text, self.at) {
                    Some((Some(_), next)) => self.at = next,
                    Some((None, next)) if bytes.get(next) == Some(&b':') => {
                        self.at = next + 1;
                        self.phase = match self.key {
                            Some(held) => ScanPhase::Order { start, held, next: start },
                            None => {
                                self.key = Some(start);
                                ScanPhase::Value
                            }
                        };
                    }
                    _ => return Some(false),
                },
                ScanPhase::Order { start, held, next } => {
                    let (Some((left, held_next)), Some((right, next_next))) = (canonical_unit(text, held), canonical_unit(text, next)) else { return Some(false) };
                    spent += next_next - next;
                    if left == right && left.is_some() {
                        self.phase = ScanPhase::Order { start, held: held_next, next: next_next };
                    } else if right > left {
                        self.key = Some(start);
                        self.phase = ScanPhase::Value;
                    } else {
                        return Some(false);
                    }
                }
                ScanPhase::Value if bytes.get(self.at) == Some(&b'"') => {
                    self.at += 1;
                    self.phase = ScanPhase::Text;
                }
                ScanPhase::Value => {
                    let length = bytes[self.at..].iter().take(LONGEST_CANONICAL_NUMBER + 1).take_while(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')).count();
                    if length > LONGEST_CANONICAL_NUMBER || !canonical_word(&text[self.at..self.at + length]) {
                        return Some(false);
                    }
                    self.at += length;
                    self.phase = ScanPhase::Next;
                }
                ScanPhase::Text => match canonical_unit(text, self.at) {
                    Some((character, next)) => {
                        self.at = next;
                        if character.is_none() {
                            self.phase = ScanPhase::Next;
                        }
                    }
                    None => return Some(false),
                },
                ScanPhase::Next => match bytes.get(self.at) {
                    Some(b',') if bytes.get(self.at + 1) == Some(&b'"') => {
                        self.at += 2;
                        self.phase = ScanPhase::Key { start: self.at };
                    }
                    Some(b'}') => return Some(self.at + 1 == bytes.len()),
                    _ => return Some(false),
                },
            }
            spent += self.at - before;
        }
        None
    }
}

fn canonical_unit(text: &str, at: usize) -> Option<(Option<char>, usize)> {
    let character = text.get(at..)?.chars().next()?;
    match character {
        '"' => Some((None, at + 1)),
        '\\' => {
            let escaped = match text.as_bytes().get(at + 1)? {
                b'"' => '"',
                b'\\' => '\\',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                b'b' => '\u{8}',
                b'f' => '\u{c}',
                b'u' => {
                    let digits = text.get(at + 2..at + 6).filter(|digits| digits.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)))?;
                    let control = char::from_u32(u32::from_str_radix(digits, 16).ok()?).filter(|control| (*control as u32) < 0x20 && !matches!(control, '\n' | '\r' | '\t' | '\u{8}' | '\u{c}'))?;
                    return Some((Some(control), at + 6));
                }
                _ => return None,
            };
            Some((Some(escaped), at + 2))
        }
        control if (control as u32) < 0x20 => None,
        other => Some((Some(other), at + other.len_utf8())),
    }
}

struct Expect<'a>(&'a str);

impl std::fmt::Write for Expect<'_> {
    fn write_str(&mut self, part: &str) -> std::fmt::Result {
        self.0 = self.0.strip_prefix(part).ok_or(std::fmt::Error)?;
        Ok(())
    }
}

fn canonical_word(word: &str) -> bool {
    if matches!(word, "true" | "false") {
        return true;
    }
    let Some(number) = is_json_number(word).then(|| word.parse::<f64>().ok()).flatten().filter(|number| number.is_finite()) else { return false };
    let mut rest = Expect(word);
    std::fmt::Write::write_fmt(&mut rest, format_args!("{}", if number == 0.0 { 0.0 } else { number })).is_ok() && rest.0.is_empty()
}

/// 🏷️ The parsed default of a field.
pub fn default_of(field: &CardField) -> Option<CardValue> {
    let mut reader = Reader { text: field.default, at: 0 };
    let value = reader.value().ok()?;
    (reader.at == field.default.len()).then_some(value)
}

/// ✅️ Whether `field` can hold `value`.
pub fn admits(field: &CardField, value: &CardValue) -> bool {
    match (field.kind, value) {
        (CardFieldKind::Text { multiline, maximum_bytes }, CardValue::Text(text)) => text.len() <= maximum_bytes && (multiline || !text.contains('\n')),
        (CardFieldKind::Number { minimum, maximum, .. }, CardValue::Number(number)) => number.is_finite() && (minimum..=maximum).contains(number),
        (CardFieldKind::Flag, CardValue::Flag(_)) => true,
        (CardFieldKind::Color, CardValue::Text(text)) => parse_color(text).is_some(),
        (CardFieldKind::Choice { options }, CardValue::Text(text)) => options.iter().any(|option| option.value == text),
        _ => false,
    }
}

/// 🎨️ Reads `#rrggbbaa`.
pub fn parse_color(text: &str) -> Option<CardColor> {
    let digits = text.strip_prefix('#').filter(|digits| digits.len() == 8 && digits.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
    let packed = u32::from_str_radix(digits, 16).ok()?;
    Some(packed.to_be_bytes().map(|channel| f32::from(channel) / 255.0))
}

/// 🎨️ Writes `#rrggbbaa`.
pub fn format_color(color: CardColor) -> String {
    let [r, g, b, a] = color.map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}

fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            control if (control as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", control as u32)),
            other => out.push(other),
        }
    }
    out.push('"');
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
}

impl Reader<'_> {
    fn syntax(&self) -> CardContentError {
        CardContentError::Syntax { at: self.at }
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }

    fn take(&mut self, byte: u8) -> bool {
        self.space();
        let found = self.peek() == Some(byte);
        self.at += usize::from(found);
        found
    }

    fn expect(&mut self, byte: u8) -> Result<(), CardContentError> {
        if self.take(byte) { Ok(()) } else { Err(self.syntax()) }
    }

    fn value(&mut self) -> Result<CardValue, CardContentError> {
        self.space();
        if self.peek() == Some(b'"') {
            return self.string().map(CardValue::Text);
        }
        let start = self.at;
        while self.peek().is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.')) {
            self.at += 1;
        }
        let word = &self.text[start..self.at];
        let value = match word {
            "true" => Some(CardValue::Flag(true)),
            "false" => Some(CardValue::Flag(false)),
            _ if is_json_number(word) => word.parse::<f64>().ok().filter(|number| number.is_finite()).map(CardValue::Number),
            _ => None,
        };
        value.ok_or(CardContentError::Syntax { at: start })
    }

    fn string(&mut self) -> Result<String, CardContentError> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let character = self.text[self.at..].chars().next().ok_or_else(|| self.syntax())?;
            self.at += character.len_utf8();
            match character {
                '"' => return Ok(out),
                '\\' => out.push(self.escape()?),
                control if (control as u32) < 0x20 => return Err(self.syntax()),
                other => out.push(other),
            }
        }
    }

    fn escape(&mut self) -> Result<char, CardContentError> {
        let byte = self.peek().ok_or_else(|| self.syntax())?;
        self.at += 1;
        Ok(match byte {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'u' => {
                let high = self.unit()?;
                if (0xd800..0xdc00).contains(&high) {
                    if !self.text[self.at..].starts_with("\\u") {
                        return Err(self.syntax());
                    }
                    self.at += 2;
                    let low = self.unit()?;
                    if !(0xdc00..0xe000).contains(&low) {
                        return Err(self.syntax());
                    }
                    char::from_u32(0x10000 + ((high - 0xd800) << 10) + (low - 0xdc00)).ok_or_else(|| self.syntax())?
                } else {
                    char::from_u32(high).ok_or_else(|| self.syntax())?
                }
            }
            _ => return Err(self.syntax()),
        })
    }

    fn unit(&mut self) -> Result<u32, CardContentError> {
        let digits = self.text.get(self.at..self.at + 4).filter(|digits| digits.bytes().all(|byte| byte.is_ascii_hexdigit())).ok_or_else(|| self.syntax())?;
        self.at += 4;
        u32::from_str_radix(digits, 16).map_err(|_| self.syntax())
    }
}

fn is_json_number(word: &str) -> bool {
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let word = word.strip_prefix('-').unwrap_or(word);
    let (mantissa, exponent) = word.split_once(['e', 'E']).map_or((word, None), |(mantissa, exponent)| (mantissa, Some(exponent)));
    let (whole, fraction) = mantissa.split_once('.').map_or((mantissa, None), |(whole, fraction)| (whole, Some(fraction)));
    digits(whole)
        && (whole == "0" || !whole.starts_with('0'))
        && fraction.is_none_or(digits)
        && exponent.is_none_or(|exponent| digits(exponent.strip_prefix(['+', '-']).unwrap_or(exponent)))
}
