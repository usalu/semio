//! 🔍️ Operators that read a dictionary: keys, values, entries, defaults, paths and search.

use super::model::{at, equal, join_path, parse_path, refuse, Entries, Inputs, Node, Pace};
use neural_engine::EvalError;

/// 🔑️ Keys as comma-separated text.
pub async fn keys(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (_, entries) = input.dictionary("dictionary")?;
    let mut joined = String::new();
    for (index, key) in entries.keys().enumerate() {
        pace.tick().await;
        if index > 0 {
            joined.push(',');
        }
        joined.push_str(key);
    }
    Ok(Node::Text(joined))
}

/// 💎️ Values in key order.
pub async fn values(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (_, entries) = input.dictionary("dictionary")?;
    let mut values = Vec::with_capacity(entries.len());
    for value in entries.into_values() {
        pace.tick().await;
        values.push(value);
    }
    Ok(Node::List(values))
}

/// 👫️ One `{key, value}` dictionary per entry.
pub async fn entries(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (_, entries) = input.dictionary("dictionary")?;
    let mut pairs = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        pace.tick().await;
        pairs.push(Node::dictionary(Entries::from([("key".to_string(), Node::Text(key)), ("value".to_string(), value)])));
    }
    Ok(Node::List(pairs))
}

/// 🛟️ The value of a key, or the default when the key is missing.
pub async fn get_or(mut input: Inputs, _: &mut Pace) -> Result<Node, EvalError> {
    let (_, mut entries) = input.dictionary("dictionary")?;
    let key = input.text("key")?;
    match entries.remove(&key) {
        Some(value) => Ok(value),
        None => input.value("default"),
    }
}

/// 🧭️ The value at a dotted path.
pub async fn get_path(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let path = input.text("path")?;
    let segments = parse_path(&path)?;
    let root = Node::Map(schema, entries);
    match at(&root, &segments) {
        Some(value) => Ok(value.copy(pace).await),
        None => Err(refuse(format!("there is nothing at the path \"{path}\""))),
    }
}

/// ❓️ Whether a dotted path leads to a value.
pub async fn has_path(mut input: Inputs, _: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let segments = parse_path(&input.text("path")?)?;
    Ok(Node::Bool(at(&Node::Map(schema, entries), &segments).is_some()))
}

/// 🕵️ Every path whose key or value matches, depth first in key order.
pub async fn find(mut input: Inputs, pace: &mut Pace) -> Result<(Node, Node), EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let query = input.value("query")?;
    let within = input.choice("within", &["values", "keys", "both"])?;
    let mode = input.choice("mode", &["equals", "contains"])?;
    let needle = match &query {
        Node::Text(text) => Some(text.as_str()),
        _ => None,
    };
    if within == "keys" && needle.is_none() {
        return Err(refuse("a key search expects a text"));
    }
    if mode == "contains" && needle.is_none() {
        return Err(refuse("contains expects a text"));
    }
    let root = Node::Map(schema, entries);
    let mut paths = Vec::new();
    let mut stack: Vec<(String, Option<&str>, &Node)> = vec![(String::new(), None, &root)];
    let indices: Vec<String> = (0..longest_list(&root, pace).await).map(|index| index.to_string()).collect();
    while let Some((path, key, node)) = stack.pop() {
        pace.tick().await;
        if !path.is_empty() {
            let key_matches = within != "values" && key.zip(needle).is_some_and(|(key, needle)| if mode == "equals" { key == needle } else { key.contains(needle) });
            let value_matches = within != "keys"
                && match (mode, node, needle) {
                    ("contains", Node::Text(text), Some(needle)) => text.contains(needle),
                    ("contains", _, _) => false,
                    _ => equal(node, &query, pace).await,
                };
            if key_matches || value_matches {
                paths.push(Node::text(path.clone()));
            }
        }
        match node {
            Node::Map(_, entries) => {
                for (key, value) in entries.iter().rev() {
                    stack.push((join_path(&path, key), Some(key), value));
                }
            }
            Node::List(items) => {
                for (index, value) in items.iter().enumerate().rev() {
                    stack.push((join_path(&path, &indices[index]), None, value));
                }
            }
            _ => {}
        }
    }
    let count = Node::count(paths.len());
    Ok((Node::List(paths), count))
}

async fn longest_list(root: &Node, pace: &mut Pace) -> usize {
    let mut longest = 0;
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        pace.tick().await;
        match node {
            Node::Map(_, entries) => stack.extend(entries.values()),
            Node::List(items) => {
                longest = longest.max(items.len());
                stack.extend(items);
            }
            _ => {}
        }
    }
    longest
}
