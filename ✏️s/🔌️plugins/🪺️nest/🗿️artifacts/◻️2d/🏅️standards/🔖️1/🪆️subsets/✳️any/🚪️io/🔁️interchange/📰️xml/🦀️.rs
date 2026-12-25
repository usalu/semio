//! 📰️ A strict, streaming-free XML reader for SVG input; document type declarations with entities are refused.

use super::error::{InterchangeError, Refusal};

/// 🌳️ One element with its attributes and child elements; text content is not needed by the importer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<Element>,
    pub line: usize,
}

impl Element {
    /// 🔎️ The attribute value.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }
}

/// 🧼️ Escapes text for an attribute or element body.
pub fn escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '&' => "&amp;".to_string(),
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '"' => "&quot;".to_string(),
            '\n' => "&#10;".to_string(),
            '\r' => "&#13;".to_string(),
            '\t' => "&#9;".to_string(),
            c => c.to_string(),
        })
        .collect()
}

fn unescape(text: &str, line: usize) -> Result<String, InterchangeError> {
    let bad = |what: &str| InterchangeError::new(Refusal::Malformed, what.to_string()).at(line);
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let end = rest[at..].find(';').ok_or_else(|| bad("&"))?;
        let name = &rest[at + 1..at + end];
        out.push(match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = if let Some(hex) = name.strip_prefix("#x") { u32::from_str_radix(hex, 16).ok() } else { name.strip_prefix('#').and_then(|d| d.parse().ok()) };
                code.and_then(char::from_u32).ok_or_else(|| bad(name))?
            }
        });
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// 🛬️ Parses a whole document into its root element.
pub fn parse(text: &str) -> Result<Element, InterchangeError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;
    let mut at = 0;
    let mut line = 1;
    let bad = |what: &str, line: usize| InterchangeError::new(Refusal::Malformed, what.to_string()).at(line);
    while at < text.len() {
        let rest = &text[at..];
        let taken;
        if !rest.starts_with('<') {
            taken = rest.find('<').unwrap_or(rest.len());
            if stack.is_empty() && !rest[..taken].trim().is_empty() {
                return Err(bad("text outside the root element", line));
            }
        } else if let Some(body) = rest.strip_prefix("<!--") {
            taken = body.find("-->").ok_or_else(|| bad("unterminated comment", line))? + 7;
        } else if let Some(body) = rest.strip_prefix("<![CDATA[") {
            taken = body.find("]]>").ok_or_else(|| bad("unterminated CDATA", line))? + 12;
        } else if rest.starts_with("<?") {
            taken = rest.find("?>").ok_or_else(|| bad("unterminated processing instruction", line))? + 2;
        } else if rest.starts_with("<!") {
            let end = rest.find('>').ok_or_else(|| bad("unterminated declaration", line))?;
            if rest[..end].contains('[') {
                return Err(InterchangeError::new(Refusal::UnsupportedElement, "DOCTYPE internal subset").at(line));
            }
            taken = end + 1;
        } else if let Some(body) = rest.strip_prefix("</") {
            let end = body.find('>').ok_or_else(|| bad("unterminated end tag", line))?;
            let name = body[..end].trim();
            let element = stack.pop().filter(|e| e.name == name).ok_or_else(|| bad(name, line))?;
            match stack.last_mut() {
                Some(parent) => parent.children.push(element),
                None => root = Some(element),
            }
            taken = end + 3;
        } else {
            let mut quote = None;
            let end = rest
                .char_indices()
                .find(|&(_, c)| {
                    match quote {
                        Some(q) if q == c => quote = None,
                        Some(_) => {}
                        None if c == '"' || c == '\'' => quote = Some(c),
                        None => return c == '>',
                    }
                    false
                })
                .ok_or_else(|| bad("unterminated tag", line))?
                .0;
            let mut body = &rest[1..end];
            let empty = body.ends_with('/');
            if empty {
                body = &body[..body.len() - 1];
            }
            let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
            let mut element = Element { name: body[..name_end].to_string(), line, ..Element::default() };
            if element.name.is_empty() || element.name.contains('<') {
                return Err(bad("tag name", line));
            }
            let mut attributes = body[name_end..].trim_start();
            while !attributes.is_empty() {
                let equals = attributes.find('=').ok_or_else(|| bad(attributes, line))?;
                let name = attributes[..equals].trim().to_string();
                let after = attributes[equals + 1..].trim_start();
                let q = after.chars().next().filter(|c| *c == '"' || *c == '\'').ok_or_else(|| bad(&name, line))?;
                let close = after[1..].find(q).ok_or_else(|| bad(&name, line))? + 1;
                if name.is_empty() || element.attribute(&name).is_some() {
                    return Err(bad("repeated or empty attribute", line));
                }
                element.attributes.push((name, unescape(&after[1..close], line)?));
                attributes = after[close + 1..].trim_start();
            }
            if stack.len() >= 256 {
                return Err(bad("nesting too deep", line));
            }
            if root.is_some() {
                return Err(bad("second root element", line));
            }
            if empty {
                match stack.last_mut() {
                    Some(parent) => parent.children.push(element),
                    None => root = Some(element),
                }
            } else {
                stack.push(element);
            }
            taken = end + 1;
        }
        line += text[at..at + taken].matches('\n').count();
        at += taken;
    }
    if !stack.is_empty() {
        return Err(bad("unclosed element", line));
    }
    root.ok_or_else(|| InterchangeError::new(Refusal::Empty, "no element"))
}
