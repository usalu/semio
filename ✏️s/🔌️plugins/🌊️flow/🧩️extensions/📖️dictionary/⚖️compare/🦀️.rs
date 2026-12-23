//! ⚖️ Operators that compare two dictionaries and replay their difference.

use super::model::{at, equal, join_path, parse_path, put, refuse, take, Entries, Inputs, Node, Pace};
use neural_engine::EvalError;
use std::future::Future;
use std::pin::Pin;

/// 🟰️ Whether two dictionaries hold the same entries.
pub async fn is_equal(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (left_schema, left) = input.dictionary("left")?;
    let (right_schema, right) = input.dictionary("right")?;
    Ok(Node::Bool(equal(&Node::Map(left_schema, left), &Node::Map(right_schema, right), pace).await))
}

#[derive(Default)]
struct Difference {
    added: Vec<(String, Node)>,
    removed: Vec<(String, Node)>,
    changed: Vec<(String, Node, Node)>,
}

fn compare<'a>(path: String, before: &'a Node, after: &'a Node, difference: &'a mut Difference, pace: &'a mut Pace) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
    Box::pin(async move {
        pace.tick().await;
        match (before, after) {
            (Node::Map(before_schema, before_entries), Node::Map(after_schema, after_entries)) if before_schema == after_schema => {
                for (key, value) in before_entries {
                    match after_entries.get(key) {
                        Some(other) => compare(join_path(&path, key), value, other, difference, pace).await,
                        None => difference.removed.push((join_path(&path, key), value.copy(pace).await)),
                    }
                }
                for (key, value) in after_entries {
                    if !before_entries.contains_key(key) {
                        difference.added.push((join_path(&path, key), value.copy(pace).await));
                    }
                }
            }
            (Node::List(before_items), Node::List(after_items)) => {
                for (index, (value, other)) in before_items.iter().zip(after_items).enumerate() {
                    compare(join_path(&path, &index.to_string()), value, other, difference, pace).await;
                }
                for (index, value) in before_items.iter().enumerate().skip(after_items.len()) {
                    difference.removed.push((join_path(&path, &index.to_string()), value.copy(pace).await));
                }
                for (index, value) in after_items.iter().enumerate().skip(before_items.len()) {
                    difference.added.push((join_path(&path, &index.to_string()), value.copy(pace).await));
                }
            }
            _ => {
                if !equal(before, after, pace).await {
                    difference.changed.push((path, before.copy(pace).await, after.copy(pace).await));
                }
            }
        }
    })
}

/// 📋️ A difference with its added, removed and changed paths.
pub struct Differences {
    pub difference: Node,
    pub added: Node,
    pub removed: Node,
    pub changed: Node,
}

fn record(fields: Vec<(&str, Node)>) -> Node {
    Node::dictionary(fields.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

/// 🔬️ What turns `before` into `after`.
pub async fn difference(mut input: Inputs, pace: &mut Pace) -> Result<Differences, EvalError> {
    let (before_schema, before) = input.dictionary("before")?;
    let (after_schema, after) = input.dictionary("after")?;
    let mut found = Difference::default();
    compare(String::new(), &Node::Map(before_schema, before), &Node::Map(after_schema, after), &mut found, pace).await;
    let (mut lists, mut paths) = (Vec::new(), Vec::new());
    for entries in [found.added, found.removed] {
        let (mut list, mut names) = (Vec::new(), Vec::new());
        for (path, value) in entries {
            pace.tick().await;
            names.push(Node::text(path.clone()));
            list.push(record(vec![("path", Node::Text(path)), ("value", value)]));
        }
        lists.push(Node::List(list));
        paths.push(Node::List(names));
    }
    let (mut list, mut names) = (Vec::new(), Vec::new());
    for (path, before, after) in found.changed {
        pace.tick().await;
        names.push(Node::text(path.clone()));
        list.push(record(vec![("path", Node::Text(path)), ("before", before), ("after", after)]));
    }
    lists.push(Node::List(list));
    paths.push(Node::List(names));
    let mut lists = lists.into_iter();
    let mut paths = paths.into_iter();
    let difference = record(["added", "removed", "changed"].into_iter().map(|name| (name, lists.next().unwrap_or_default())).collect());
    Ok(Differences { difference, added: paths.next().unwrap_or_default(), removed: paths.next().unwrap_or_default(), changed: paths.next().unwrap_or_default() })
}

struct Change {
    segments: Vec<String>,
    path: String,
    fields: Entries,
}

impl Change {
    fn field(&mut self, name: &str) -> Result<Node, EvalError> {
        self.fields.remove(name).ok_or_else(|| refuse(format!("the change at \"{}\" lacks {name}", self.path)))
    }
}

fn changes(difference: &mut Entries, name: &str) -> Result<Vec<Change>, EvalError> {
    let items = match difference.remove(name) {
        Some(Node::List(items)) => items,
        None => Vec::new(),
        Some(_) => return Err(refuse(format!("the difference expects a list of {name} entries"))),
    };
    items
        .into_iter()
        .map(|item| {
            let Node::Map(_, mut fields) = item else { return Err(refuse(format!("a {name} entry is not a dictionary"))) };
            let Some(Node::Text(path)) = fields.remove("path") else { return Err(refuse(format!("a {name} entry has no path"))) };
            Ok(Change { segments: parse_path(&path)?, path, fields })
        })
        .collect()
}

fn mismatch(path: &str) -> EvalError {
    refuse(format!("the difference does not fit: the dictionary is not as expected at \"{path}\""))
}

/// ⏩️ Replays a difference: `apply(before, difference(before, after))` is `after`.
pub async fn apply_difference(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let (_, mut difference) = input.dictionary("difference")?;
    let mut root = Node::Map(schema, entries);
    for mut change in changes(&mut difference, "changed")? {
        pace.tick().await;
        let (before, after) = (change.field("before")?, change.field("after")?);
        match at(&root, &change.segments) {
            Some(current) if equal(current, &before, pace).await => put(&mut root, &change.segments, after)?,
            _ => return Err(mismatch(&change.path)),
        }
    }
    for mut change in changes(&mut difference, "removed")?.into_iter().rev() {
        pace.tick().await;
        let value = change.field("value")?;
        match take(&mut root, &change.segments) {
            Some(current) if equal(&current, &value, pace).await => {}
            _ => return Err(mismatch(&change.path)),
        }
    }
    for mut change in changes(&mut difference, "added")? {
        pace.tick().await;
        let value = change.field("value")?;
        if at(&root, &change.segments).is_some() {
            return Err(mismatch(&change.path));
        }
        put(&mut root, &change.segments, value)?;
    }
    Ok(root)
}
