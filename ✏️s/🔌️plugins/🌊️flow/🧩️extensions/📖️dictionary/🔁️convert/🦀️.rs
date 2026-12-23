//! 🔁️ Operators that turn dictionaries into JSON and CSV text and back.
//! @see https://www.rfc-editor.org/rfc/rfc8259 and https://www.rfc-editor.org/rfc/rfc4180

use super::model::{insert_new, refuse, Entries, Inputs, Node, Pace, MAX_DEPTH};
use super::table::column_names;
use neural_engine::{EvalError, SCHEMA_KEY};
use semio_framework_pack_json::{self as json, JsonError, JsonMemberPolicy, Value as Json};
use std::future::Future;
use std::pin::Pin;

const CHUNK_BYTES: usize = 8192;

fn quoted(text: &str) -> String {
    json::to_string(&Json::from(text.to_string()))
}

/// 🔢️ Writes a number; a whole decimal is written without a fraction.
pub fn number_text(node: &Node) -> String {
    match node {
        Node::Int(value) => value.to_string(),
        Node::Float(value) if value.fract() == 0.0 && value.abs() <= 9_007_199_254_740_992.0 => (*value as i64).to_string(),
        Node::Float(value) => json::to_string(&Json::from(*value)),
        _ => String::new(),
    }
}

/// 🧾️ Writes a value as JSON, compact or indented by two spaces.
pub async fn json_text(root: &Node, indented: bool, pace: &mut Pace) -> String {
    enum Part<'a> {
        Value(&'a Node, usize),
        Text(String),
    }
    let mut text = String::new();
    let mut parts = vec![Part::Value(root, 0)];
    let line = |depth: usize| if indented { format!("\n{}", "  ".repeat(depth)) } else { String::new() };
    while let Some(part) = parts.pop() {
        pace.tick().await;
        let (node, depth) = match part {
            Part::Value(node, depth) => (node, depth),
            Part::Text(part) => {
                text.push_str(&part);
                continue;
            }
        };
        let (open, close, members): (char, char, Vec<(Option<String>, Option<&Node>)>) = match node {
            Node::Null => {
                text.push_str("null");
                continue;
            }
            Node::Bool(value) => {
                text.push_str(if *value { "true" } else { "false" });
                continue;
            }
            Node::Int(_) | Node::Float(_) => {
                text.push_str(&number_text(node));
                continue;
            }
            Node::Text(value) => {
                text.push_str(&quoted(value));
                continue;
            }
            Node::List(items) => ('[', ']', items.iter().map(|item| (None, Some(item))).collect()),
            Node::Map(schema, entries) => {
                let marker = (!schema.is_empty() && schema != "dictionary").then(|| (Some(format!("{}:{}{}", quoted(SCHEMA_KEY), if indented { " " } else { "" }, quoted(schema))), None));
                let members = entries.iter().map(|(key, value)| (Some(format!("{}:{}", quoted(key), if indented { " " } else { "" })), Some(value)));
                ('{', '}', marker.into_iter().chain(members).collect())
            }
        };
        text.push(open);
        if members.is_empty() {
            text.push(close);
            continue;
        }
        parts.push(Part::Text(format!("{}{close}", line(depth))));
        let count = members.len();
        for (index, (name, value)) in members.into_iter().enumerate().rev() {
            pace.tick().await;
            if index + 1 < count {
                parts.push(Part::Text(",".into()));
            }
            if let Some(value) = value {
                parts.push(Part::Value(value, depth + 1));
            }
            parts.push(Part::Text(format!("{}{}", line(depth + 1), name.unwrap_or_default())));
        }
    }
    text
}

/// 📤️ A dictionary as JSON text.
pub async fn to_json(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let indented = input.boolean("indented")?;
    Ok(Node::Text(json_text(&Node::Map(schema, entries), indented, pace).await))
}

fn members(text: &str) -> Option<Vec<&str>> {
    let closing = match text.as_bytes().first()? {
        b'[' => b']',
        b'{' => b'}',
        _ => return None,
    };
    let (mut depth, mut inside, mut escaped, mut start) = (0_usize, false, false, 1);
    let mut members = Vec::new();
    for (index, byte) in text.bytes().enumerate() {
        if inside {
            (inside, escaped) = (escaped || byte != b'"', !escaped && byte == b'\\');
            continue;
        }
        match byte {
            b'"' => inside = true,
            b'[' | b'{' => depth += 1,
            b']' | b'}' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    if byte != closing || index + 1 != text.len() {
                        return None;
                    }
                    let last = trimmed(&text[start..index]);
                    if !last.is_empty() {
                        members.push(last);
                    } else if !members.is_empty() {
                        return None;
                    }
                    return Some(members);
                }
            }
            b',' if depth == 1 => {
                members.push(trimmed(&text[start..index]));
                start = index + 1;
            }
            _ => {}
        }
    }
    None
}

fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\r', '\n'])
}

fn lifted(value: Json) -> Node {
    match value {
        Json::Null => Node::Null,
        Json::Bool(value) => Node::Bool(value),
        Json::Number(number) => number.as_i64().map_or_else(|| Node::Float(number.as_f64()), Node::Int),
        Json::String(value) => Node::Text(value),
        Json::Array(items) => Node::List(items.into_iter().map(lifted).collect()),
        Json::Object(object) => object_node(object.into_entries().into_iter().map(|(key, value)| (key, lifted(value))).collect()),
    }
}

fn object_node(mut entries: Entries) -> Node {
    match entries.get(SCHEMA_KEY) {
        Some(Node::Text(schema)) => {
            let schema = schema.clone();
            entries.remove(SCHEMA_KEY);
            Node::classify(schema, entries)
        }
        _ => Node::dictionary(entries),
    }
}

fn split_key(member: &str) -> Option<(String, &str)> {
    let mut escaped = false;
    let end = member.bytes().enumerate().skip(1).find(|&(_, byte)| {
        let closes = byte == b'"' && !escaped;
        escaped = byte == b'\\' && !escaped;
        closes
    })?.0;
    let Ok(Json::String(key)) = json::parse(&member[..=end], JsonMemberPolicy::Reject) else { return None };
    Some((key, trimmed(trimmed(&member[end + 1..]).strip_prefix(':')?)))
}

fn parse_chunked<'a>(text: &'a str, depth: usize, pace: &'a mut Pace) -> Pin<Box<dyn Future<Output = Option<Node>> + Send + 'a>> {
    Box::pin(async move {
        pace.tick().await;
        if depth > MAX_DEPTH {
            return None;
        }
        if text.len() <= CHUNK_BYTES || !text.starts_with(['[', '{']) {
            for _ in 0..text.len() / 64 {
                pace.tick().await;
            }
            return json::parse(text, JsonMemberPolicy::Reject).ok().map(lifted);
        }
        let parts = members(text)?;
        if text.starts_with('[') {
            let mut items = Vec::with_capacity(parts.len());
            for part in parts {
                items.push(parse_chunked(part, depth + 1, pace).await?);
            }
            Some(Node::List(items))
        } else {
            let mut entries = Entries::new();
            for part in parts {
                let (key, value) = split_key(part)?;
                let value = parse_chunked(value, depth + 1, pace).await?;
                if entries.insert(key, value).is_some() {
                    return None;
                }
            }
            Some(object_node(entries))
        }
    })
}

fn positioned(text: &str, error: &JsonError) -> EvalError {
    let offset = match error {
        JsonError::UnexpectedByte { offset, .. } | JsonError::ControlCharacterInString { offset, .. } | JsonError::DuplicateMember { offset, .. } => *offset,
        JsonError::InvalidNumber(offset) | JsonError::InvalidEscape(offset) | JsonError::InvalidUnicodeEscape(offset) | JsonError::UnpairedSurrogate(offset) | JsonError::TrailingData(offset) => *offset,
        _ => text.len(),
    };
    let before = String::from_utf8_lossy(&text.as_bytes()[..offset.min(text.len())]);
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |last| last.chars().count()) + 1;
    refuse(format!("invalid JSON at line {line}, column {column}: {error}"))
}

/// 📥️ Parses JSON text; an object becomes a dictionary and an array a list.
pub async fn from_json(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let text = input.text("json")?;
    if let Some(node) = parse_chunked(trimmed(&text), 1, pace).await {
        return Ok(node);
    }
    json::parse(&text, JsonMemberPolicy::Reject).map(lifted).map_err(|error| positioned(&text, &error))
}

struct Dialect {
    separator: char,
    quote: char,
    decimal_comma: bool,
}

fn single(text: &str, name: &str) -> Result<char, EvalError> {
    let mut characters = text.chars();
    match (characters.next(), characters.next(), text) {
        (_, _, "\\t") => Ok('\t'),
        (Some(character), None, _) if character != '\n' && character != '\r' => Ok(character),
        _ => Err(refuse(format!("{name} expects one character"))),
    }
}

impl Dialect {
    fn read(input: &mut Inputs) -> Result<Self, EvalError> {
        let separator = single(&input.text("separator")?, "separator")?;
        let quote = single(&input.text("quote")?, "quote")?;
        if separator == quote {
            return Err(refuse("separator and quote must differ"));
        }
        let decimal_comma = input.boolean("decimalComma")?;
        if decimal_comma && separator == ',' {
            return Err(refuse("with a decimal comma the separator cannot be a comma"));
        }
        Ok(Self { separator, quote, decimal_comma })
    }

    fn cell(&self, node: &Node) -> Option<String> {
        let text = match node {
            Node::Null => String::new(),
            Node::Bool(value) => value.to_string(),
            Node::Int(_) | Node::Float(_) => {
                let text = number_text(node);
                if self.decimal_comma { text.replace('.', ",") } else { text }
            }
            Node::Text(value) => value.clone(),
            Node::List(_) | Node::Map(..) => return None,
        };
        Some(self.field(&text, matches!(node, Node::Text(value) if value.is_empty())))
    }

    fn field(&self, text: &str, force: bool) -> String {
        if force || text.contains([self.separator, self.quote, '\n', '\r']) {
            format!("{0}{1}{0}", self.quote, text.replace(self.quote, &format!("{0}{0}", self.quote)))
        } else {
            text.to_string()
        }
    }

    fn typed(&self, text: String) -> Node {
        match text.as_str() {
            "" => return Node::Null,
            "true" => return Node::Bool(true),
            "false" => return Node::Bool(false),
            _ => {}
        }
        let decimal = if self.decimal_comma { ',' } else { '.' };
        let unsigned = text.strip_prefix('-').unwrap_or(&text);
        let (mantissa, exponent) = unsigned.split_once(['e', 'E']).map_or((unsigned, None), |(mantissa, exponent)| (mantissa, Some(exponent)));
        let (whole, fraction) = mantissa.split_once(decimal).map_or((mantissa, None), |(whole, fraction)| (whole, Some(fraction)));
        let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        let numeric = digits(whole) && (whole == "0" || !whole.starts_with('0')) && fraction.is_none_or(digits) && exponent.is_none_or(|exponent| digits(exponent.strip_prefix(['+', '-']).unwrap_or(exponent)));
        if numeric {
            if let (None, None, Ok(integer)) = (fraction, exponent, text.parse::<i64>()) {
                return Node::Int(integer);
            }
            if let Some(number) = text.replace(decimal, ".").parse::<f64>().ok().filter(|number| number.is_finite()) {
                return Node::Float(number);
            }
        }
        Node::Text(text)
    }
}

/// 📤️ Rows as CSV text with one line per row, ending in a line feed.
pub async fn to_csv(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let rows = input.rows("rows")?;
    let dialect = Dialect::read(&mut input)?;
    let header = input.boolean("header")?;
    let mut columns = input.names("columns")?;
    if columns.is_empty() {
        columns = column_names(&rows, pace).await.into_iter().collect();
    }
    let mut text = String::new();
    let separator = dialect.separator.to_string();
    if header && !columns.is_empty() {
        text.push_str(&columns.iter().map(|name| dialect.field(name, false)).collect::<Vec<_>>().join(&separator));
        text.push('\n');
    }
    for (index, (_, row)) in rows.iter().enumerate() {
        for (position, name) in columns.iter().enumerate() {
            pace.tick().await;
            if position > 0 {
                text.push(dialect.separator);
            }
            if let Some(value) = row.get(name) {
                text.push_str(&dialect.cell(value).ok_or_else(|| refuse(format!("row {index} holds a list or dictionary in \"{name}\"")))?);
            }
        }
        text.push('\n');
    }
    Ok(Node::Text(text))
}

struct Field {
    text: String,
    quoted: bool,
}

async fn records(text: &str, dialect: &Dialect, pace: &mut Pace) -> Result<Vec<(usize, Vec<Field>)>, EvalError> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = Field { text: String::new(), quoted: false };
    let (mut inside, mut line, mut started) = (false, 1_usize, 1_usize);
    let mut characters = text.strip_prefix('\u{feff}').unwrap_or(text).chars().peekable();
    while let Some(character) = characters.next() {
        pace.tick().await;
        if character == '\n' {
            line += 1;
        }
        if inside {
            if character != dialect.quote {
                field.text.push(character);
            } else if characters.next_if_eq(&dialect.quote).is_some() {
                field.text.push(character);
            } else {
                inside = false;
                if characters.peek().is_some_and(|next| !matches!(*next, '\n' | '\r') && *next != dialect.separator) {
                    return Err(refuse(format!("line {line}: text follows a closing quote")));
                }
            }
        } else if character == dialect.quote && field.text.is_empty() && !field.quoted {
            (inside, field.quoted) = (true, true);
        } else if character == dialect.separator {
            record.push(std::mem::replace(&mut field, Field { text: String::new(), quoted: false }));
        } else if character == '\n' || character == '\r' && characters.peek() == Some(&'\n') {
            if character == '\r' {
                continue;
            }
            record.push(std::mem::replace(&mut field, Field { text: String::new(), quoted: false }));
            records.push((started, std::mem::take(&mut record)));
            started = line;
        } else {
            field.text.push(character);
        }
    }
    if inside {
        return Err(refuse(format!("line {started}: a quote is never closed")));
    }
    if !record.is_empty() || !field.text.is_empty() || field.quoted {
        record.push(field);
        records.push((started, record));
    }
    Ok(records)
}

/// 📥️ CSV text as rows; unquoted numbers and booleans keep their type when asked.
pub async fn from_csv(mut input: Inputs, pace: &mut Pace) -> Result<(Node, Node), EvalError> {
    let text = input.text("csv")?;
    let dialect = Dialect::read(&mut input)?;
    let header = input.boolean("header")?;
    let types = input.boolean("types")?;
    let mut records = records(&text, &dialect, pace).await?.into_iter().peekable();
    let mut columns: Vec<String> = Vec::new();
    if header {
        if let Some((_, names)) = records.next() {
            let mut seen = Entries::new();
            for field in names {
                insert_new(&mut seen, field.text.clone(), Node::Null)?;
                columns.push(field.text);
            }
        }
    } else if let Some((_, first)) = records.peek() {
        columns = (1..=first.len()).map(|number| format!("column{number}")).collect();
    }
    let mut rows = Vec::new();
    for (line, fields) in records {
        if fields.len() != columns.len() {
            return Err(refuse(format!("line {line} has {} fields instead of {}", fields.len(), columns.len())));
        }
        let mut row = Entries::new();
        for (name, field) in columns.iter().zip(fields) {
            pace.tick().await;
            let value = if field.quoted || !types && !field.text.is_empty() { Node::Text(field.text) } else if types { dialect.typed(field.text) } else { Node::Null };
            row.insert(name.clone(), value);
        }
        rows.push(Node::dictionary(row));
    }
    Ok((Node::List(rows), Node::List(columns.into_iter().map(Node::Text).collect())))
}
