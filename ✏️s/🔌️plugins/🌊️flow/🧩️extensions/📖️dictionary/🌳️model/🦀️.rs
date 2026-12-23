//! 🌳️ Plain working model of dictionary values: the wire import and export, cooperative pacing, channel readers and dotted paths.

use neural_engine::{Atom, Dictionary, EvalError, Value, SCHEMA_KEY};
use semio_framework_value::{DslValue, Number};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 🪜️ Deepest nesting a result may have.
pub const MAX_DEPTH: usize = 60;
/// 🍰️ Items processed between two yields.
pub const SLICE: usize = 256;

/// 🗂️ The entries of a dictionary, in the key order every dictionary has.
pub type Entries = BTreeMap<String, Node>;

/// 🌿️ One value with its wrapper removed: scalars, lists and dictionaries with their schema.
#[derive(Debug, Default)]
pub enum Node {
    #[default]
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    List(Vec<Node>),
    Map(String, Entries),
}

/// 🚫️ A refusal with a message for the person at the node.
pub fn refuse(message: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(message.into())
}

/// ⏸️ Yields once so a job can report progress and observe cancellation.
#[derive(Default)]
pub struct Pace {
    used: usize,
}

struct Yield(bool);

impl Future for Yield {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        Poll::Pending
    }
}

impl Pace {
    /// 👣️ Counts one item of work.
    pub async fn tick(&mut self) {
        self.used += 1;
        if self.used >= SLICE {
            self.used = 0;
            Yield(false).await;
        }
    }
}

/// 🔢️ Reads a canonical list index such as `0` or `12`, never `012` or `+1`.
pub fn index_of(text: &str) -> Option<usize> {
    let canonical = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) && (text == "0" || !text.starts_with('0'));
    if canonical { text.parse().ok() } else { None }
}

impl Node {
    /// ⚛️ Lifts a bare atom.
    pub fn atom(atom: &Atom) -> Self {
        match atom {
            Atom::Null => Self::Null,
            Atom::Boolean(value) => Self::Bool(*value),
            Atom::Integer(value) => Self::Int(*value),
            Atom::Decimal(value) => Self::Float(*value),
            Atom::String(value) => Self::Text(value.clone()),
        }
    }

    /// 🎁️ Turns a dictionary with a schema into the scalar or list it stands for, or keeps it a dictionary.
    pub fn classify(schema: String, mut entries: Entries) -> Self {
        let scalar = entries.len() == 1
            && match (schema.as_str(), entries.get("value")) {
                ("number", Some(Self::Int(_) | Self::Float(_))) | ("text", Some(Self::Text(_))) | ("boolean", Some(Self::Bool(_))) => true,
                _ => false,
            };
        if scalar {
            return entries.pop_first().map(|(_, value)| value).unwrap_or_default();
        }
        if schema == "list" && entries.keys().all(|key| index_of(key).is_some()) {
            let mut items: Vec<(usize, Self)> = entries.into_iter().filter_map(|(key, value)| Some((index_of(&key)?, value))).collect();
            items.sort_unstable_by_key(|(index, _)| *index);
            return Self::List(items.into_iter().map(|(_, value)| value).collect());
        }
        Self::Map(schema, entries)
    }

    /// 📚️ A plain dictionary.
    pub fn dictionary(entries: Entries) -> Self {
        Self::Map("dictionary".into(), entries)
    }

    /// 🔤️ A text.
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    /// 🧮️ A count.
    pub fn count(value: usize) -> Self {
        Self::Int(value as i64)
    }

    /// 👶️ The number of direct children.
    pub fn len(&self) -> usize {
        match self {
            Self::List(items) => items.len(),
            Self::Map(_, entries) => entries.len(),
            _ => 0,
        }
    }

    /// 🪞️ A deep copy that yields between children.
    pub fn copy<'a>(&'a self, pace: &'a mut Pace) -> Pin<Box<dyn Future<Output = Node> + Send + 'a>> {
        Box::pin(async move {
            pace.tick().await;
            match self {
                Self::Null => Self::Null,
                Self::Bool(value) => Self::Bool(*value),
                Self::Int(value) => Self::Int(*value),
                Self::Float(value) => Self::Float(*value),
                Self::Text(value) => Self::Text(value.clone()),
                Self::List(items) => {
                    let mut copied = Vec::with_capacity(items.len());
                    for item in items {
                        copied.push(item.copy(pace).await);
                    }
                    Self::List(copied)
                }
                Self::Map(schema, entries) => {
                    let mut copied = Entries::new();
                    for (key, value) in entries {
                        copied.insert(key.clone(), value.copy(pace).await);
                    }
                    Self::Map(schema.clone(), copied)
                }
            }
        })
    }

    /// 📤️ Writes the node in its wire form.
    pub fn export<'a>(self, pace: &'a mut Pace, depth: usize) -> Pin<Box<dyn Future<Output = Result<DslValue, EvalError>> + Send + 'a>> {
        Box::pin(async move {
            pace.tick().await;
            if depth > MAX_DEPTH {
                return Err(refuse(format!("the result is nested deeper than {MAX_DEPTH} levels")));
            }
            let scalar = |schema: &str, value: DslValue| DslValue::Object(vec![(SCHEMA_KEY.to_string(), DslValue::String(schema.into())), ("value".to_string(), value)]);
            Ok(match self {
                Self::Null => DslValue::Null,
                Self::Bool(value) => scalar("boolean", DslValue::Bool(value)),
                Self::Int(value) => scalar("number", DslValue::Number(Number::Int(value))),
                Self::Float(value) if value.is_finite() => scalar("number", DslValue::Number(Number::Float(value))),
                Self::Float(_) => return Err(refuse("the result is not a finite number")),
                Self::Text(value) => scalar("text", DslValue::String(value)),
                Self::List(items) => {
                    let mut fields = vec![(SCHEMA_KEY.to_string(), DslValue::String("list".into()))];
                    for (index, item) in items.into_iter().enumerate() {
                        fields.push((index.to_string(), item.export(pace, depth + 1).await?));
                    }
                    DslValue::Object(fields)
                }
                Self::Map(schema, entries) => {
                    let mut fields = Vec::with_capacity(entries.len() + 1);
                    if !schema.is_empty() {
                        fields.push((SCHEMA_KEY.to_string(), DslValue::String(schema)));
                    }
                    for (key, value) in entries {
                        fields.push((key, value.export(pace, depth + 1).await?));
                    }
                    DslValue::Object(fields)
                }
            })
        })
    }
}

/// ⚖️ Whether two values are the same; an integer equals the decimal of the same amount.
pub async fn equal(left: &Node, right: &Node, pace: &mut Pace) -> bool {
    let mut pairs = vec![(left, right)];
    while let Some(pair) = pairs.pop() {
        pace.tick().await;
        match pair {
            (Node::Null, Node::Null) => {}
            (Node::Bool(a), Node::Bool(b)) if a == b => {}
            (Node::Text(a), Node::Text(b)) if a == b => {}
            (Node::Int(a), Node::Int(b)) if a == b => {}
            (Node::Float(a), Node::Float(b)) if a == b => {}
            (Node::Int(a), Node::Float(b)) | (Node::Float(b), Node::Int(a)) if *a as f64 == *b && *b as i64 == *a => {}
            (Node::List(a), Node::List(b)) if a.len() == b.len() => pairs.extend(a.iter().zip(b)),
            (Node::Map(schema_a, a), Node::Map(schema_b, b)) if schema_a == schema_b && a.len() == b.len() => {
                for ((key_a, value_a), (key_b, value_b)) in a.iter().zip(b) {
                    if key_a != key_b {
                        return false;
                    }
                    pairs.push((value_a, value_b));
                }
            }
            _ => return false,
        }
    }
    true
}

/// 📥️ One dictionary being imported: the rank of each step from the root and what was read so far.
struct Frame {
    rank: usize,
    next: usize,
    entries: Entries,
}

/// 🚚️ Copies the input dictionary of an operator into the working model, a slice at a time.
pub struct Import {
    frames: Vec<Frame>,
    pub items: usize,
}

impl Default for Import {
    fn default() -> Self {
        Self { frames: vec![Frame { rank: 0, next: 0, entries: Entries::new() }], items: 0 }
    }
}

fn schema_of(dictionary: &Dictionary) -> String {
    dictionary.schema().unwrap_or("").to_string()
}

impl Import {
    /// 🪜️ Reads up to [`SLICE`] entries; answers the channels once all of `root` is read.
    pub fn step(&mut self, root: &Dictionary) -> Option<Entries> {
        let mut chain = vec![root];
        for frame in self.frames.iter().skip(1) {
            let parent = chain[chain.len() - 1];
            chain.push(parent.entry_at_rank(frame.rank).and_then(|(_, value)| value.as_dictionary()).expect("an import frame points into the unchanged input"));
        }
        for _ in 0..SLICE {
            let current = chain[chain.len() - 1];
            let frame = self.frames.last_mut().expect("the root frame stays until the end");
            if let Some((key, value)) = current.entry_at_rank(frame.next) {
                let rank = frame.next;
                frame.next += 1;
                self.items += 1;
                match value {
                    Value::Dictionary(child) => {
                        chain.push(child);
                        self.frames.push(Frame { rank, next: 0, entries: Entries::new() });
                    }
                    Value::Atom(atom) if key != SCHEMA_KEY || current.schema().is_none() => {
                        frame.entries.insert(key.clone(), Node::atom(atom));
                    }
                    Value::Atom(_) => {}
                }
                continue;
            }
            let frame = self.frames.pop().expect("the current frame exists");
            chain.pop();
            let Some(parent) = self.frames.last_mut() else { return Some(frame.entries) };
            let holder = chain[chain.len() - 1];
            let key = holder.entry_at_rank(frame.rank).map(|(key, _)| key.clone()).expect("an import frame points into the unchanged input");
            parent.entries.insert(key, Node::classify(schema_of(current), frame.entries));
        }
        None
    }
}

/// 📨️ The channels of one evaluation, taken out as the operator reads them.
pub struct Inputs(pub Entries);

impl Inputs {
    /// 🎣️ Takes any value.
    pub fn value(&mut self, name: &str) -> Result<Node, EvalError> {
        self.0.remove(name).ok_or_else(|| EvalError::MissingInput(name.into()))
    }

    /// 📚️ Takes a dictionary and its schema.
    pub fn dictionary(&mut self, name: &str) -> Result<(String, Entries), EvalError> {
        match self.value(name)? {
            Node::Map(schema, entries) => Ok((schema, entries)),
            _ => Err(refuse(format!("{name} expects a dictionary"))),
        }
    }

    /// 📃️ Takes a list.
    pub fn list(&mut self, name: &str) -> Result<Vec<Node>, EvalError> {
        match self.value(name)? {
            Node::List(items) => Ok(items),
            Node::Null => Ok(Vec::new()),
            _ => Err(refuse(format!("{name} expects a list"))),
        }
    }

    /// 🧾️ Takes a list whose items are all dictionaries.
    pub fn rows(&mut self, name: &str) -> Result<Vec<(String, Entries)>, EvalError> {
        self.list(name)?
            .into_iter()
            .enumerate()
            .map(|(index, row)| match row {
                Node::Map(schema, entries) => Ok((schema, entries)),
                _ => Err(refuse(format!("item {index} of {name} is not a dictionary"))),
            })
            .collect()
    }

    /// 🔤️ Takes a text.
    pub fn text(&mut self, name: &str) -> Result<String, EvalError> {
        match self.value(name)? {
            Node::Text(text) => Ok(text),
            _ => Err(refuse(format!("{name} expects a text"))),
        }
    }

    /// ☑️ Takes a boolean.
    pub fn boolean(&mut self, name: &str) -> Result<bool, EvalError> {
        match self.value(name)? {
            Node::Bool(value) => Ok(value),
            _ => Err(refuse(format!("{name} expects a boolean"))),
        }
    }

    /// 🏷️ Takes key names, as a list of texts or as one comma-separated text.
    pub fn names(&mut self, name: &str) -> Result<Vec<String>, EvalError> {
        match self.value(name)? {
            Node::Text(text) => Ok(text.split(',').map(str::trim).filter(|part| !part.is_empty()).map(str::to_string).collect()),
            Node::List(items) => items.into_iter().map(|item| if let Node::Text(text) = item { Ok(text) } else { Err(refuse(format!("{name} expects texts"))) }).collect(),
            Node::Null => Ok(Vec::new()),
            _ => Err(refuse(format!("{name} expects a list of texts"))),
        }
    }

    /// 🎚️ Takes one of the given words.
    pub fn choice<'a>(&mut self, name: &str, choices: &[&'a str]) -> Result<&'a str, EvalError> {
        let chosen = self.text(name)?;
        choices.iter().find(|choice| **choice == chosen).copied().ok_or_else(|| refuse(format!("{name} must be one of {}", choices.join(", "))))
    }
}

/// 🔒️ Refuses the key that holds the schema of a dictionary.
pub fn free_key(key: String) -> Result<String, EvalError> {
    if key == SCHEMA_KEY { Err(refuse(format!("{SCHEMA_KEY} is reserved"))) } else { Ok(key) }
}

/// ➕️ Adds a new entry and refuses a second use of the same key.
pub fn insert_new(entries: &mut Entries, key: String, value: Node) -> Result<(), EvalError> {
    let key = free_key(key)?;
    if entries.contains_key(&key) {
        return Err(refuse(format!("the key \"{key}\" appears twice")));
    }
    entries.insert(key, value);
    Ok(())
}

/// 🧭️ Splits a dotted path. `\.` is a dot inside a key, `\\` a backslash, `\0` the empty key; the empty path is the root.
pub fn parse_path(path: &str) -> Result<Vec<String>, EvalError> {
    let mut segments = Vec::new();
    if path.is_empty() {
        return Ok(segments);
    }
    let (mut segment, mut empty_key) = (String::new(), false);
    let mut characters = path.chars();
    loop {
        let next = characters.next();
        match next {
            None | Some('.') => {
                if segment.is_empty() && !empty_key || empty_key && !segment.is_empty() {
                    return Err(refuse(format!("the path \"{path}\" has an empty segment")));
                }
                segments.push(std::mem::take(&mut segment));
                empty_key = false;
                if next.is_none() {
                    return Ok(segments);
                }
            }
            Some('\\') => match characters.next() {
                Some(escaped @ ('.' | '\\')) => segment.push(escaped),
                Some('0') => empty_key = true,
                _ => return Err(refuse(format!("the path \"{path}\" has an unknown escape"))),
            },
            Some(character) => segment.push(character),
        }
    }
}

/// 🖊️ Writes one path segment with its escapes.
pub fn escape_segment(segment: &str) -> String {
    if segment.is_empty() { "\\0".into() } else { segment.replace('\\', "\\\\").replace('.', "\\.") }
}

/// ➰️ Appends a segment to a written path.
pub fn join_path(path: &str, segment: &str) -> String {
    if path.is_empty() { escape_segment(segment) } else { format!("{path}.{}", escape_segment(segment)) }
}

/// 🔎️ Borrows the value at a path.
pub fn at<'a>(root: &'a Node, segments: &[String]) -> Option<&'a Node> {
    segments.iter().try_fold(root, |node, segment| match node {
        Node::Map(_, entries) => entries.get(segment),
        Node::List(items) => items.get(index_of(segment)?),
        _ => None,
    })
}

/// ✏️ Writes `value` at a path and creates what is missing on the way: a list before the segment `0`, otherwise a dictionary.
pub fn put(node: &mut Node, segments: &[String], value: Node) -> Result<(), EvalError> {
    let Some((segment, rest)) = segments.split_first() else {
        *node = value;
        return Ok(());
    };
    if matches!(node, Node::Null) {
        *node = if segment == "0" { Node::List(Vec::new()) } else { Node::dictionary(Entries::new()) };
    }
    match node {
        Node::Map(_, entries) => put(entries.entry(free_key(segment.clone())?).or_default(), rest, value),
        Node::List(items) => {
            let index = index_of(segment).filter(|index| *index <= items.len()).ok_or_else(|| refuse(format!("\"{segment}\" is not an index of a list with {} items", items.len())))?;
            if index == items.len() {
                items.push(Node::Null);
            }
            put(&mut items[index], rest, value)
        }
        _ => Err(refuse(format!("cannot write \"{segment}\" inside a value that is neither a dictionary nor a list"))),
    }
}

/// ✂️ Removes and returns the value at a path; a list closes the gap.
pub fn take(node: &mut Node, segments: &[String]) -> Option<Node> {
    let (segment, rest) = segments.split_first()?;
    match node {
        Node::Map(_, entries) if rest.is_empty() => entries.remove(segment),
        Node::Map(_, entries) => take(entries.get_mut(segment)?, rest),
        Node::List(items) => {
            let index = index_of(segment).filter(|index| *index < items.len())?;
            if rest.is_empty() { Some(items.remove(index)) } else { take(&mut items[index], rest) }
        }
        _ => None,
    }
}
