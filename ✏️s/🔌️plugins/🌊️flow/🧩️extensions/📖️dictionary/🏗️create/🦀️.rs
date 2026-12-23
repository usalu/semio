//! 🏗️ Operators that build a dictionary: from named ports, from two lists and from pairs.

use super::model::{insert_new, refuse, Entries, Inputs, Node, Pace};
use neural_engine::EvalError;

fn key_text(node: Node, place: &str) -> Result<String, EvalError> {
    if let Node::Text(text) = node { Ok(text) } else { Err(refuse(format!("{place} is not a text"))) }
}

/// 🧩️ Reads the ports in pairs: an even port names the entry, the port after it holds its value.
pub async fn create(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let mut slots: Vec<(usize, Node)> = match input.0.remove("items") {
        Some(Node::Map(_, slots)) => slots.into_iter().map(|(key, value)| Ok((key.parse().map_err(|_| refuse(format!("unknown port {key}")))?, value))).collect::<Result<_, EvalError>>()?,
        Some(Node::List(slots)) => slots.into_iter().enumerate().collect(),
        _ => Vec::new(),
    };
    slots.sort_unstable_by_key(|(port, _)| *port);
    let mut entries = Entries::new();
    let mut ports = slots.into_iter();
    while let Some((port, name)) = ports.next() {
        pace.tick().await;
        let value = ports.next().filter(|(next, _)| port % 2 == 0 && *next == port + 1);
        let Some((_, value)) = value else { return Err(refuse(format!("port {port} has no partner: connect a name and a value for every entry"))) };
        insert_new(&mut entries, key_text(name, &format!("the name at port {port}"))?, value)?;
    }
    Ok(Node::dictionary(entries))
}

/// 🤐️ Zips a list of names with a list of values.
pub async fn from_lists(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let names = input.names("names")?;
    let values = input.list("values")?;
    if names.len() != values.len() {
        return Err(refuse(format!("{} names but {} values", names.len(), values.len())));
    }
    let mut entries = Entries::new();
    for (name, value) in names.into_iter().zip(values) {
        pace.tick().await;
        insert_new(&mut entries, name, value)?;
    }
    Ok(Node::dictionary(entries))
}

/// 👫️ Builds a dictionary from `{key, value}` dictionaries or two-item lists.
pub async fn from_pairs(mut input: Inputs, pace: &mut Pace) -> Result<Node, EvalError> {
    let mut entries = Entries::new();
    for (index, pair) in input.list("pairs")?.into_iter().enumerate() {
        pace.tick().await;
        let malformed = || refuse(format!("pair {index} needs a key and a value"));
        let (key, value) = match pair {
            Node::Map(_, mut pair) => (pair.remove("key").ok_or_else(malformed)?, pair.remove("value").ok_or_else(malformed)?),
            Node::List(mut pair) if pair.len() == 2 => {
                let value = pair.pop().ok_or_else(malformed)?;
                (pair.pop().ok_or_else(malformed)?, value)
            }
            _ => return Err(malformed()),
        };
        insert_new(&mut entries, key_text(key, &format!("the key of pair {index}"))?, value)?;
    }
    Ok(Node::dictionary(entries))
}
