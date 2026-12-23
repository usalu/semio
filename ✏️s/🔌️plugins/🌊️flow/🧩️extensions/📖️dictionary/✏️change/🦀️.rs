//! ✏️ Operators that return a changed copy of a dictionary.

use super::model::{free_key, insert_new, parse_path, put, refuse, take, Entries, Inputs, Node, Pace};
use neural_engine::EvalError;
use std::cmp::Ordering;

fn ports(input: &mut Inputs) -> Result<Vec<(String, Entries)>, EvalError> {
    let slots = match input.0.remove("items") {
        Some(Node::Map(_, slots)) => slots,
        _ => Entries::new(),
    };
    let mut slots: Vec<(usize, Node)> = slots.into_iter().filter_map(|(key, value)| Some((key.parse().ok()?, value))).collect();
    slots.sort_unstable_by_key(|(port, _)| *port);
    slots
        .into_iter()
        .map(|(port, value)| match value {
            Node::Map(schema, entries) => Ok((schema, entries)),
            _ => Err(refuse(format!("port {port} expects a dictionary"))),
        })
        .collect()
}

/// 🔀️ Merges the connected dictionaries; later keys win.
pub async fn merge(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let mut merged = Entries::new();
    for (_, entries) in ports(&mut input)? {
        for (key, value) in entries {
            pace.tick().await;
            merged.insert(key, value);
        }
    }
    Ok(Node::dictionary(merged))
}

/// 🫧️ Merges dictionaries inside dictionaries too; lists and other values are replaced.
pub async fn merge_deep(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let mut merged = Entries::new();
    for (_, entries) in ports(&mut input)? {
        let mut stack = vec![(Vec::<String>::new(), entries)];
        while let Some((path, entries)) = stack.pop() {
            for (key, value) in entries {
                pace.tick().await;
                let mut target = &mut merged;
                for segment in &path {
                    let Some(Node::Map(_, inner)) = target.get_mut(segment) else { unreachable!("a merge path leads through dictionaries") };
                    target = inner;
                }
                match (target.get(&key), value) {
                    (Some(Node::Map(..)), Node::Map(_, child)) => {
                        let mut deeper = path.clone();
                        deeper.push(key);
                        stack.push((deeper, child));
                    }
                    (_, value) => {
                        target.insert(key, value);
                    }
                }
            }
        }
    }
    Ok(Node::dictionary(merged))
}

/// 🧭️ Writes a value at a dotted path.
pub async fn set_path(mut input: Inputs, _: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let segments = parse_path(&input.text("path")?)?;
    let value = input.value("value")?;
    if segments.is_empty() && !matches!(value, Node::Map(..)) {
        return Err(refuse("the root can only be replaced by a dictionary"));
    }
    let mut root = Node::Map(schema, entries);
    put(&mut root, &segments, value)?;
    Ok(root)
}

/// ✂️ Removes what a dotted path leads to.
pub async fn remove_path(mut input: Inputs, _: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let segments = parse_path(&input.text("path")?)?;
    if segments.is_empty() {
        return Err(refuse("the root cannot be removed"));
    }
    let mut root = Node::Map(schema, entries);
    take(&mut root, &segments);
    Ok(root)
}

/// 🏷️ Gives an entry another key without overwriting one.
pub async fn rename(mut input: Inputs, _: &mut Pace) -> Result<Node, EvalError> {
    let (schema, mut entries) = input.dictionary("dictionary")?;
    let (from, to) = (input.text("from")?, free_key(input.text("to")?)?);
    if from != to {
        if entries.contains_key(&to) {
            return Err(refuse(format!("the key \"{to}\" already exists")));
        }
        let value = entries.remove(&from).ok_or_else(|| refuse(format!("the dictionary has no key \"{from}\"")))?;
        entries.insert(to, value);
    }
    Ok(Node::Map(schema, entries))
}

/// 🫳️ Keeps only the named keys.
pub async fn pick(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (schema, mut entries) = input.dictionary("dictionary")?;
    let mut picked = Entries::new();
    for name in input.names("names")? {
        pace.tick().await;
        if let Some(value) = entries.remove(&name) {
            picked.insert(name, value);
        }
    }
    Ok(Node::Map(schema, picked))
}

/// 🙅️ Drops the named keys.
pub async fn omit(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (schema, mut entries) = input.dictionary("dictionary")?;
    for name in input.names("names")? {
        pace.tick().await;
        entries.remove(&name);
    }
    Ok(Node::Map(schema, entries))
}

/// 🔤️ Compares texts with runs of digits read as numbers, so `a2` comes before `a10`.
pub fn natural(left: &str, right: &str) -> Ordering {
    let (mut left_rest, mut right_rest) = (left, right);
    loop {
        let (Some(a), Some(b)) = (left_rest.chars().next(), right_rest.chars().next()) else { return left_rest.len().cmp(&right_rest.len()).then_with(|| left.cmp(right)) };
        if a.is_ascii_digit() && b.is_ascii_digit() {
            let split = |text: &str| text.find(|character: char| !character.is_ascii_digit()).unwrap_or(text.len());
            let (a_end, b_end) = (split(left_rest), split(right_rest));
            let (a_digits, b_digits) = (left_rest[..a_end].trim_start_matches('0'), right_rest[..b_end].trim_start_matches('0'));
            let order = a_digits.len().cmp(&b_digits.len()).then_with(|| a_digits.cmp(b_digits));
            if order != Ordering::Equal {
                return order;
            }
            (left_rest, right_rest) = (&left_rest[a_end..], &right_rest[b_end..]);
        } else if a != b {
            return a.cmp(&b);
        } else {
            (left_rest, right_rest) = (&left_rest[a.len_utf8()..], &right_rest[b.len_utf8()..]);
        }
    }
}

/// 🔃️ Lists keys and values in a chosen order; a dictionary itself always keeps code point order.
pub async fn sort_keys(mut input: Inputs, pace: &mut Pace) -> Result<(Node, Node), EvalError> {
    let (_, entries) = input.dictionary("dictionary")?;
    let order = input.choice("order", &["ascending", "descending", "natural", "naturalDescending"])?;
    let ignore_case = input.boolean("ignoreCase")?;
    let mut sorted = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        pace.tick().await;
        sorted.push((if ignore_case { key.to_lowercase() } else { key.clone() }, key, value));
    }
    sorted.sort_by(|a, b| if order.starts_with("natural") { natural(&a.0, &b.0) } else { a.0.cmp(&b.0) }.then_with(|| a.1.cmp(&b.1)));
    if order.ends_with("escending") {
        sorted.reverse();
    }
    let (mut keys, mut values) = (Vec::with_capacity(sorted.len()), Vec::with_capacity(sorted.len()));
    for (_, key, value) in sorted {
        pace.tick().await;
        keys.push(Node::Text(key));
        values.push(value);
    }
    Ok((Node::List(keys), Node::List(values)))
}

fn words(text: &str) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    let mut words = vec![String::new()];
    for (index, &character) in characters.iter().enumerate() {
        if !character.is_alphanumeric() {
            words.push(String::new());
            continue;
        }
        let previous = index.checked_sub(1).map(|index| characters[index]);
        let starts = character.is_uppercase()
            && previous.is_some_and(|previous| previous.is_lowercase() || previous.is_numeric() || previous.is_uppercase() && characters.get(index + 1).is_some_and(|next| next.is_lowercase()));
        if starts {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut() {
            word.push(character);
        }
    }
    words.retain(|word| !word.is_empty());
    words
}

fn capitalized(word: &str) -> String {
    let mut characters = word.chars();
    characters.next().map_or_else(String::new, |first| first.to_uppercase().chain(characters.flat_map(char::to_lowercase)).collect())
}

fn recased(key: &str, case: &str) -> String {
    let joined = |separator: &str| words(key).iter().map(|word| word.to_lowercase()).collect::<Vec<_>>().join(separator);
    match case {
        "lower" => key.to_lowercase(),
        "upper" => key.to_uppercase(),
        "snake" => joined("_"),
        "kebab" => joined("-"),
        "pascal" => words(key).iter().map(|word| capitalized(word)).collect(),
        "camel" => words(key).iter().enumerate().map(|(index, word)| if index == 0 { word.to_lowercase() } else { capitalized(word) }).collect(),
        _ => key.to_string(),
    }
}

/// 🔁️ Renames every key: changes its case, then adds a prefix and a suffix.
pub async fn map_keys(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let (schema, entries) = input.dictionary("dictionary")?;
    let (prefix, suffix) = (input.text("prefix")?, input.text("suffix")?);
    let case = input.choice("case", &["keep", "lower", "upper", "camel", "pascal", "snake", "kebab"])?;
    let mut mapped = Entries::new();
    for (key, value) in entries {
        pace.tick().await;
        insert_new(&mut mapped, format!("{prefix}{}{suffix}", recased(&key, case)), value)?;
    }
    Ok(Node::Map(schema, mapped))
}
