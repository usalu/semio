//! 📰️ A small, bounded XML reader that advances one markup token at a time and never loads anything external.
//! @see https://www.w3.org/TR/xml/

use std::collections::BTreeMap;

/// 🔢️ Most elements one document keeps.
pub const MAXIMUM_ELEMENTS: usize = 20_000;
/// 🪜️ Deepest nesting one document keeps.
pub const MAXIMUM_DEPTH: usize = 64;
const MAXIMUM_ENTITY_BYTES: usize = 1 << 20;

/// 🌿️ One child in document order.
#[derive(Debug)]
pub enum Child {
    Element(usize),
    Text(String),
}

/// 🏷️ One element; the SVG prefix is already stripped from `name`.
#[derive(Debug, Default)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Child>,
}

impl Element {
    /// 🔎️ The value of the attribute `name`.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// 🌲️ The read document; element 0 is the root.
#[derive(Debug, Default)]
pub struct Document {
    pub elements: Vec<Element>,
    pub truncated: bool,
    pub external: bool,
    pub stylesheet_link: bool,
}

/// 🚶️ The reading position between two tokens.
pub struct Reader {
    text: String,
    at: usize,
    open: Vec<(String, Option<usize>)>,
    entities: BTreeMap<String, String>,
    expanded: usize,
    closed: bool,
    pub document: Document,
}

impl Reader {
    /// 📥️ Starts before the first token.
    pub fn new(text: String) -> Self {
        let at = if text.starts_with('\u{feff}') { 3 } else { 0 };
        Self { text, at, open: Vec::new(), entities: BTreeMap::new(), expanded: 0, closed: false, document: Document::default() }
    }

    /// 👣️ Reads one token; `Ok(true)` once the root is closed, `Err` with the byte where the text stops being XML.
    pub fn step(&mut self) -> Result<bool, usize> {
        if self.closed {
            return Ok(true);
        }
        let rest = &self.text[self.at..];
        if rest.is_empty() {
            return Err(self.at);
        }
        if !rest.starts_with('<') {
            let length = rest.find('<').unwrap_or(rest.len());
            let raw = rest[..length].to_owned();
            if self.open.is_empty() && !raw.trim().is_empty() {
                return Err(self.at);
            }
            let text = self.decode(&raw);
            self.push_text(text);
            self.at += length;
        } else if rest.starts_with("<!--") {
            self.skip("-->")?;
        } else if rest.starts_with("<![CDATA[") {
            let length = rest.find("]]>").ok_or(self.at)?;
            let text = rest[9..length].to_owned();
            self.push_text(text);
            self.at += length + 3;
        } else if rest.starts_with("<?") {
            self.document.stylesheet_link |= rest.starts_with("<?xml-stylesheet");
            self.skip("?>")?;
        } else if rest.starts_with("<!") {
            self.declaration()?;
        } else if rest.starts_with("</") {
            let length = rest.find('>').ok_or(self.at)?;
            let name = rest[2..length].trim();
            if self.open.last().is_none_or(|(open, _)| open != name) {
                return Err(self.at);
            }
            self.open.pop();
            self.at += length + 1;
            self.closed = self.open.is_empty();
        } else {
            self.element()?;
        }
        Ok(self.closed)
    }

    fn skip(&mut self, end: &str) -> Result<(), usize> {
        self.at += self.text[self.at..].find(end).ok_or(self.at)? + end.len();
        Ok(())
    }

    fn declaration(&mut self) -> Result<(), usize> {
        let (mut depth, mut quote, start) = (0usize, None, self.at);
        for (offset, byte) in (start..).zip(self.text.as_bytes()[start..].iter().copied()) {
            match (quote, byte) {
                (Some(open), _) if byte == open => quote = None,
                (Some(_), _) => {}
                (None, b'"' | b'\'') => quote = Some(byte),
                (None, b'[') => depth += 1,
                (None, b']') => depth = depth.saturating_sub(1),
                (None, b'>') if depth == 0 => {
                    let body = self.text[start..offset].to_owned();
                    self.entity_declarations(&body);
                    self.at = offset + 1;
                    return Ok(());
                }
                _ => {}
            }
        }
        Err(start)
    }

    fn entity_declarations(&mut self, body: &str) {
        for part in body.split("<!ENTITY").skip(1).take(256) {
            let mut words = part.trim_start().splitn(2, char::is_whitespace);
            let (Some(name), Some(value)) = (words.next(), words.next()) else { continue };
            let value = value.trim_start();
            match value.chars().next() {
                Some(quote @ ('"' | '\'')) => {
                    if let Some(end) = value[1..].find(quote) {
                        self.entities.insert(name.to_owned(), value[1..=end].to_owned());
                    }
                }
                _ => self.document.external = true,
            }
        }
        self.document.external |= body.contains(" SYSTEM ") && body.contains('[');
    }

    fn element(&mut self) -> Result<(), usize> {
        let start = self.at;
        let bytes = self.text.as_bytes();
        let mut at = start + 1;
        let name_end = |mut at: usize| {
            while at < bytes.len() && !matches!(bytes[at], b' ' | b'\t' | b'\r' | b'\n' | b'/' | b'>' | b'=' | b'<') {
                at += 1;
            }
            at
        };
        let space = |mut at: usize| {
            while at < bytes.len() && bytes[at].is_ascii_whitespace() {
                at += 1;
            }
            at
        };
        let end = name_end(at);
        if end == at {
            return Err(start);
        }
        let name = self.text[at..end].to_owned();
        at = end;
        let mut raw: Vec<(String, String)> = Vec::new();
        let empty = loop {
            at = space(at);
            match bytes.get(at) {
                Some(b'>') => break false,
                Some(b'/') if bytes.get(at + 1) == Some(&b'>') => {
                    at += 1;
                    break true;
                }
                Some(_) => {}
                None => return Err(start),
            }
            let end = name_end(at);
            let key = self.text[at..end].to_owned();
            at = space(end);
            if key.is_empty() || bytes.get(at) != Some(&b'=') {
                return Err(start);
            }
            at = space(at + 1);
            let quote = *bytes.get(at).filter(|byte| matches!(byte, b'"' | b'\'')).ok_or(start)?;
            let length = self.text[at + 1..].find(quote as char).ok_or(start)?;
            if raw.len() < 256 {
                raw.push((key, self.text[at + 1..at + 1 + length].replace(['\t', '\r', '\n'], " ")));
            }
            at += length + 2;
        };
        self.at = at + 1;
        let attributes = raw.into_iter().map(|(key, value)| (key, self.decode(&value))).collect();
        self.open_element(name, attributes, empty);
        Ok(())
    }

    fn open_element(&mut self, name: String, attributes: Vec<(String, String)>, empty: bool) {
        let parent = self.open.last().map(|(_, index)| *index);
        let keep = parent.is_none_or(|parent| parent.is_some()) && self.open.len() < MAXIMUM_DEPTH && self.document.elements.len() < MAXIMUM_ELEMENTS;
        self.document.truncated |= !keep && parent.is_some_and(|parent| parent.is_some());
        let index = keep.then(|| {
            let local = name.strip_prefix("svg:").unwrap_or(&name).to_owned();
            self.document.elements.push(Element { name: local, attributes, children: Vec::new() });
            self.document.elements.len() - 1
        });
        if let (Some(index), Some(Some(parent))) = (index, parent) {
            self.document.elements[parent].children.push(Child::Element(index));
        }
        if empty {
            self.closed = self.open.is_empty();
        } else {
            self.open.push((name, index));
        }
    }

    fn push_text(&mut self, text: String) {
        let Some((_, Some(parent))) = self.open.last() else { return };
        let element = &mut self.document.elements[*parent];
        if matches!(element.name.as_str(), "text" | "tspan" | "textPath" | "a" | "style") && !text.is_empty() {
            element.children.push(Child::Text(text));
        }
    }

    fn decode(&mut self, raw: &str) -> String {
        let mut out = String::with_capacity(raw.len());
        let mut rest = raw;
        while let Some(at) = rest.find('&') {
            out.push_str(&rest[..at]);
            rest = &rest[at..];
            let Some(end) = rest.bytes().take(64).position(|byte| byte == b';') else {
                out.push('&');
                rest = &rest[1..];
                continue;
            };
            let name = &rest[1..end];
            let character = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => name.strip_prefix('#').and_then(|code| match code.strip_prefix('x') {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => code.parse().ok(),
                }).and_then(char::from_u32),
            };
            match (character, self.entities.get(name)) {
                (Some(character), _) => out.push(character),
                (None, Some(value)) if self.expanded + value.len() <= MAXIMUM_ENTITY_BYTES => {
                    self.expanded += value.len();
                    out.push_str(value);
                }
                _ => out.push_str(&rest[..=end]),
            }
            rest = &rest[end + 1..];
        }
        out.push_str(rest);
        out
    }
}
