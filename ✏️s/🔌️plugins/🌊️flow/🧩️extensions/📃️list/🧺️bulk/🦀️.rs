//! 🧺️ The computations of the List operators that run as a [`Bulk`](super::job::Bulk) job: each reads its scalar inputs, checks everything and describes its result.

use super::job::{as_item, hold, length, list_at, same_schema, Held, Node, Outputs};
use flow_extension_sdk::authoring::{read_boolean, read_integer, read_number, read_text};
use neural_engine::registry::MAXIMUM_MAPPED_ITEMS;
use neural_engine::{Atom, Dictionary, EvalError, Value};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

/// 🚧️ The largest number of items all windows of one list hold together.
const MAXIMUM_WINDOWED: usize = 1_000_000;

fn refusal(message: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(message.into())
}

fn present(input: &Dictionary, key: &str) -> bool {
    input.get(key).is_some_and(|value| !value.is_null())
}

fn integer(input: &Dictionary, key: &str, default: i64) -> Result<i64, EvalError> {
    if present(input, key) { read_integer(input, key) } else { Ok(default) }
}

fn decimal(input: &Dictionary, key: &str, default: f64) -> Result<f64, EvalError> {
    if present(input, key) { read_number(input, key) } else { Ok(default) }
}

fn flag(input: &Dictionary, key: &str, default: bool) -> Result<bool, EvalError> {
    if present(input, key) { read_boolean(input, key) } else { Ok(default) }
}

fn positive(input: &Dictionary, key: &str, default: i64) -> Result<usize, EvalError> {
    usize::try_from(integer(input, key, default)?).ok().filter(|value| *value > 0).ok_or_else(|| refusal(format!("{key} must be at least 1")))
}

fn amount(input: &Dictionary, key: &str, default: i64) -> Result<usize, EvalError> {
    usize::try_from(integer(input, key, default)?).map_err(|_| refusal(format!("{key} must not be negative")))
}

fn bounded(count: usize, maximum: usize) -> Result<usize, EvalError> {
    if count <= maximum { Ok(count) } else { Err(refusal(format!("the result would have more than {maximum} items"))) }
}

fn value(input: &Dictionary, key: &str) -> Result<Held, EvalError> {
    as_item(input.get(key).unwrap_or(&Value::Atom(Atom::Integer(0))))
}

fn joining(kept: Option<&Value>, added: &Value) -> Result<(), EvalError> {
    let mut schema = None;
    kept.map_or(Ok(()), |kept| same_schema(&mut schema, kept))?;
    same_schema(&mut schema, added)
}

fn values<'a>(list: &'a Dictionary) -> Result<Vec<&'a Value>, EvalError> {
    let mut slots = vec![None; length(list)];
    for (key, value) in list.iter() {
        if let Some(slot) = key.parse::<usize>().ok().and_then(|index| slots.get_mut(index)) {
            *slot = Some(value);
        }
    }
    slots.into_iter().enumerate().map(|(index, slot)| slot.ok_or_else(|| refusal(format!("the list has no item at index {index}")))).collect()
}

fn read<'a>(input: &'a Dictionary, key: &str) -> Result<Vec<&'a Value>, EvalError> {
    values(list_at(input, key)?)
}

fn read_optional<'a>(input: &'a Dictionary, key: &str) -> Result<Vec<&'a Value>, EvalError> {
    if present(input, key) { read(input, key) } else { Ok(Vec::new()) }
}

fn connected<'a>(input: &'a Dictionary, key: &str) -> Vec<&'a Value> {
    let Some(slots) = input.get(key).and_then(Value::as_dictionary) else { return Vec::new() };
    let mut numbered: Vec<(usize, &Value)> = slots.iter().filter_map(|(key, value)| Some((key.parse().ok()?, value))).collect();
    numbered.sort_unstable_by_key(|(index, _)| *index);
    numbered.into_iter().map(|(_, value)| value).collect()
}

fn inner<'a>(value: &'a Value) -> Result<Vec<&'a Value>, EvalError> {
    values(value.as_dictionary().filter(|dictionary| dictionary.schema() == Some("list")).ok_or_else(|| refusal("every item has to be a list"))?)
}

fn item(value: &Value) -> Node {
    Node::Item(hold(value))
}

fn items<'a>(values: impl IntoIterator<Item = &'a Value>) -> Node {
    Node::List(values.into_iter().map(item).collect())
}

/// ⚛️ The atom a value stands for when it is a single scalar: a bare atom, a number, a text, a boolean or a calendar date; a quantity or a record is not one.
fn scalar_atom(value: &Value) -> Option<&Atom> {
    match value {
        Value::Atom(atom) => Some(atom),
        Value::Dictionary(dictionary) => dictionary.get("value").and_then(Value::as_atom).filter(|_| matches!(dictionary.schema(), Some("number" | "integer" | "text" | "boolean" | "date"))),
    }
}

fn write_key(value: &Value, key: &mut String) {
    if let Some(atom) = scalar_atom(value) {
        match atom {
            Atom::Null => key.push('0'),
            Atom::Boolean(value) => write!(key, "b{value}").expect("writing to a text cannot fail"),
            Atom::Integer(value) => write!(key, "n{}", *value as f64).expect("writing to a text cannot fail"),
            Atom::Decimal(value) => write!(key, "n{}", value + 0.0).expect("writing to a text cannot fail"),
            Atom::String(value) => write!(key, "t{}:{value}", value.len()).expect("writing to a text cannot fail"),
        }
    } else if let Some(dictionary) = value.as_dictionary() {
        key.push('{');
        for (name, entry) in dictionary.iter() {
            write!(key, "{}:{name}", name.len()).expect("writing to a text cannot fail");
            write_key(entry, key);
        }
        key.push('}');
    }
}

fn identity(value: &Value) -> String {
    let mut key = String::new();
    write_key(value, &mut key);
    key
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
enum Scalar<'a> {
    Boolean(bool),
    Number(f64),
    Text(&'a str),
}

impl Scalar<'_> {
    fn name(self) -> String {
        match self {
            Self::Boolean(value) => value.to_string(),
            Self::Number(value) => (value + 0.0).to_string(),
            Self::Text(value) => value.to_owned(),
        }
    }
}

fn scalars<'a>(values: impl Iterator<Item = &'a Value>) -> Result<Vec<Scalar<'a>>, EvalError> {
    let scalars = values
        .map(|value| match scalar_atom(value) {
            Some(Atom::Boolean(value)) => Ok(Scalar::Boolean(*value)),
            Some(Atom::Integer(value)) => Ok(Scalar::Number(*value as f64)),
            Some(Atom::Decimal(value)) => Ok(Scalar::Number(*value)),
            Some(Atom::String(value)) => Ok(Scalar::Text(value)),
            _ => Err(refusal("only numbers, texts and booleans can be ordered")),
        })
        .collect::<Result<Vec<_>, _>>()?;
    if scalars.windows(2).any(|pair| std::mem::discriminant(&pair[0]) != std::mem::discriminant(&pair[1])) {
        return Err(refusal("the values to order mix numbers, texts and booleans"));
    }
    Ok(scalars)
}

fn booleans(values: &[&Value], key: &str) -> Result<Vec<bool>, EvalError> {
    values.iter().map(|value| scalar_atom(value).and_then(|atom| match atom { Atom::Boolean(value) => Some(*value), _ => None }).ok_or_else(|| refusal(format!("{key} expects booleans")))).collect()
}

fn pattern(input: &Dictionary, key: &str, default: [bool; 2]) -> Result<Vec<bool>, EvalError> {
    if !present(input, key) {
        return Ok(default.to_vec());
    }
    let pattern = booleans(&read(input, key)?, key)?;
    if pattern.is_empty() { Err(refusal(format!("{key} is empty"))) } else { Ok(pattern) }
}

fn sequence(input: &Dictionary, default_count: i64, output: &'static str) -> Result<Outputs, EvalError> {
    let (start, step) = (decimal(input, "start", 0.0)?, decimal(input, "step", 1.0)?);
    let count = bounded(amount(input, "count", default_count)?, MAXIMUM_MAPPED_ITEMS)?;
    if count > 0 && !(start + step * (count - 1) as f64).is_finite() {
        return Err(refusal("the result is not a finite number"));
    }
    Ok(vec![(output, Node::List((0..count).map(|index| Node::Number(start + step * index as f64)).collect()))])
}

/// 📐️ Arithmetic sequence with one item by default.
pub(crate) fn range(input: &Dictionary) -> Result<Outputs, EvalError> {
    sequence(input, 1, "range")
}

/// 🪜️ Arithmetic sequence with ten items by default.
pub(crate) fn series(input: &Dictionary) -> Result<Outputs, EvalError> {
    sequence(input, 10, "series")
}

/// 🔂️ One value many times.
pub(crate) fn repeat(input: &Dictionary) -> Result<Outputs, EvalError> {
    let repeated = value(input, "value")?;
    let count = bounded(amount(input, "count", 3)?, MAXIMUM_MAPPED_ITEMS)?;
    Ok(vec![("repeated", items(std::iter::repeat_n(repeated.value(), count)))])
}

/// 🧱️ The connected items as a list.
pub(crate) fn create(input: &Dictionary) -> Result<Outputs, EvalError> {
    Ok(vec![("created", items(connected(input, "items")))])
}

/// ✖️ Every pair of two lists as two aligned lists.
pub(crate) fn cross(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, other) = (read(input, "list")?, read(input, "other")?);
    bounded(list.len().saturating_mul(other.len()), MAXIMUM_MAPPED_ITEMS)?;
    let left = list.iter().flat_map(|value| std::iter::repeat_n(*value, other.len()));
    let right = list.iter().flat_map(|_| other.iter().copied());
    Ok(vec![("left", items(left)), ("right", items(right))])
}

/// 🔁️ The items of a list over and over until there are as many as asked for.
pub(crate) fn cycle(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let count = bounded(amount(input, "count", 10)?, MAXIMUM_MAPPED_ITEMS)?;
    if list.is_empty() && count > 0 {
        return Err(refusal("the list is empty"));
    }
    Ok(vec![("cycled", items(list.iter().copied().cycle().take(count)))])
}

/// 🗑️ The list without the item at an index.
pub(crate) fn remove(input: &Dictionary) -> Result<Outputs, EvalError> {
    let mut list = read(input, "list")?;
    let index = usize::try_from(integer(input, "index", 0)?).ok().filter(|index| *index < list.len()).ok_or_else(|| refusal("index out of range"))?;
    list.remove(index);
    Ok(vec![("listOut", items(list))])
}

/// 📌️ The list with a value inserted before an index.
pub(crate) fn insert(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let index = usize::try_from(integer(input, "index", 0)?).ok().filter(|index| *index <= list.len()).ok_or_else(|| refusal("index out of range"))?;
    let inserted = value(input, "value")?;
    joining(list.first().copied(), inserted.value())?;
    let mut result: Vec<Node> = list.into_iter().map(item).collect();
    result.insert(index, item(inserted.value()));
    Ok(vec![("listOut", Node::List(result))])
}

/// 🔁️ The list back to front.
pub(crate) fn reverse(input: &Dictionary) -> Result<Outputs, EvalError> {
    Ok(vec![("reversed", items(read(input, "list")?.into_iter().rev()))])
}

/// ✂️ The items from a start to an end index, both included, negative indices counting from the end.
pub(crate) fn slice(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let size = list.len() as i64;
    let from_end = |index: i64| if index < 0 { index.saturating_add(size) } else { index };
    let low = from_end(integer(input, "start", 0)?).max(0);
    let high = from_end(integer(input, "end", -1)?).min(size - 1);
    let count = if high < low { 0 } else { (high - low + 1) as usize };
    Ok(vec![("sliced", items(list.into_iter().skip(low as usize).take(count)))])
}

fn cut(size: usize, at: i64) -> usize {
    if at >= 0 { usize::try_from(at).map_or(size, |at| at.min(size)) } else { size.saturating_sub(usize::try_from(at.unsigned_abs()).unwrap_or(usize::MAX)) }
}

/// 🫴️ The first items, or the last ones for a negative count.
pub(crate) fn take(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let count = integer(input, "count", 1)?;
    let at = cut(list.len(), count);
    let taken = if count >= 0 { &list[..at] } else { &list[at..] };
    Ok(vec![("taken", items(taken.iter().copied()))])
}

/// 🍂️ The list without its first items, or without its last ones for a negative count.
pub(crate) fn drop_items(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let count = integer(input, "count", 1)?;
    let at = cut(list.len(), count);
    let rest = if count >= 0 { &list[at..] } else { &list[..at] };
    Ok(vec![("rest", items(rest.iter().copied()))])
}

/// 🦘️ Every n-th item from an offset.
pub(crate) fn every_nth(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let step = positive(input, "step", 2)?;
    let offset = amount(input, "offset", 0)?;
    Ok(vec![("picked", items(list.into_iter().skip(offset).step_by(step)))])
}

/// 🪓️ The items before an index and the items from it on.
pub(crate) fn split(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let (head, tail) = list.split_at(cut(list.len(), integer(input, "index", 1)?));
    Ok(vec![("head", items(head.iter().copied())), ("tail", items(tail.iter().copied()))])
}

/// 🍫️ Consecutive pieces of a size, the last one shorter if needed.
pub(crate) fn chunk(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let size = positive(input, "size", 2)?;
    Ok(vec![("chunks", Node::List(list.chunks(size).map(|piece| items(piece.iter().copied())).collect()))])
}

/// 🪟️ Every full run of a size, one step apart.
pub(crate) fn window(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let (size, step) = (positive(input, "size", 2)?, positive(input, "step", 1)?);
    let windows = if size > list.len() { 0 } else { (list.len() - size) / step + 1 };
    bounded(windows.saturating_mul(size), MAXIMUM_WINDOWED)?;
    Ok(vec![("windows", Node::List((0..windows).map(|index| items(list[index * step..index * step + size].iter().copied())).collect()))])
}

/// 🔗️ The connected lists one after another.
pub(crate) fn concatenate(input: &Dictionary) -> Result<Outputs, EvalError> {
    let lists = connected(input, "lists").into_iter().map(inner).collect::<Result<Vec<_>, _>>()?;
    Ok(vec![("joined", items(lists.into_iter().flatten()))])
}

fn flattened<'a>(values: Vec<&'a Value>, levels: usize, into: &mut Vec<&'a Value>) -> Result<(), EvalError> {
    for value in values {
        match value.as_dictionary().filter(|dictionary| levels > 0 && dictionary.schema() == Some("list")) {
            Some(_) => flattened(inner(value)?, levels - 1, into)?,
            None => into.push(value),
        }
    }
    Ok(())
}

/// 🫓️ A nested list without one level of inner lists, or without all of them.
pub(crate) fn flatten(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let levels = if flag(input, "deep", false)? { usize::MAX } else { 1 };
    let mut flat = Vec::new();
    flattened(list, levels, &mut flat)?;
    Ok(vec![("flattened", items(flat))])
}

/// 🎡️ The list turned so that the item at the amount comes first.
pub(crate) fn rotate(input: &Dictionary) -> Result<Outputs, EvalError> {
    let mut list = read(input, "list")?;
    let by = integer(input, "amount", 1)?;
    if !list.is_empty() {
        let by = by.rem_euclid(list.len() as i64) as usize;
        list.rotate_left(by);
    }
    Ok(vec![("rotated", items(list))])
}

/// 🎲️ A reproducible random order: Fisher–Yates driven by SplitMix64 from the seed.
pub(crate) fn shuffle(input: &Dictionary) -> Result<Outputs, EvalError> {
    let mut list = read(input, "list")?;
    let mut state = integer(input, "seed", 1)? as u64;
    for index in (1..list.len()).rev() {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut draw = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        draw = (draw ^ (draw >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        list.swap(index, ((draw ^ (draw >> 31)) % (index as u64 + 1)) as usize);
    }
    Ok(vec![("shuffled", items(list))])
}

/// 🔄️ The list with every occurrence of a value replaced.
pub(crate) fn replace_all(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let wanted = identity(value(input, "value")?.value());
    let replacement = value(input, "replacement")?;
    let replaced: Vec<bool> = list.iter().map(|entry| identity(entry) == wanted).collect();
    if replaced.contains(&true) {
        joining(list.iter().zip(&replaced).find(|(_, replaced)| !**replaced).map(|(entry, _)| *entry), replacement.value())?;
    }
    Ok(vec![("replaced", items(list.into_iter().zip(replaced).map(|(entry, replaced)| if replaced { replacement.value() } else { entry })))])
}

/// 🔀️ Rows turned into columns.
pub(crate) fn transpose(input: &Dictionary) -> Result<Outputs, EvalError> {
    let rows = read(input, "list")?.into_iter().map(inner).collect::<Result<Vec<_>, _>>()?;
    let width = rows.first().map_or(0, Vec::len);
    if rows.iter().any(|row| row.len() != width) {
        return Err(refusal("the rows have different lengths"));
    }
    Ok(vec![("transposed", Node::List((0..width).map(|column| Node::Tuple(rows.iter().map(|row| item(row[column])).collect())).collect()))])
}

/// 🤝️ One item of each list in turn until all are used.
pub(crate) fn interleave(input: &Dictionary) -> Result<Outputs, EvalError> {
    let lists = connected(input, "lists").into_iter().map(inner).collect::<Result<Vec<_>, _>>()?;
    let longest = lists.iter().map(Vec::len).max().unwrap_or(0);
    Ok(vec![("interleaved", items((0..longest).flat_map(|index| lists.iter().filter_map(move |list| list.get(index).copied()))))])
}

/// 🧶️ Two lists merged in the order given by a repeating pattern: false takes from the list, true from the other one.
pub(crate) fn weave(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, other) = (read(input, "list")?, read(input, "other")?);
    let pattern = pattern(input, "pattern", [false, true])?;
    let (mut list, mut other) = (list.into_iter().peekable(), other.into_iter().peekable());
    let (takes_list, takes_other) = (pattern.contains(&false), pattern.contains(&true));
    let mut woven = Vec::new();
    let mut turns = pattern.iter().cycle();
    while takes_list && takes_other && list.peek().is_some() && other.peek().is_some() {
        woven.extend(if turns.next() == Some(&true) { other.next() } else { list.next() });
    }
    if takes_list {
        woven.extend(list);
    }
    if takes_other {
        woven.extend(other);
    }
    Ok(vec![("woven", items(woven))])
}

fn selected<'a>(list: Vec<&'a Value>, mask: &[bool]) -> (Vec<&'a Value>, Vec<&'a Value>) {
    let (mut yes, mut no) = (Vec::new(), Vec::new());
    for (index, value) in list.into_iter().enumerate() {
        if mask[index % mask.len()] { yes.push(value) } else { no.push(value) }
    }
    (yes, no)
}

/// 🚮️ Keeps the items whose entry of the repeating mask is true.
pub(crate) fn cull(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let mask = pattern(input, "mask", [true, false])?;
    Ok(vec![("kept", items(selected(list, &mask).0))])
}

/// 🚦️ Splits by a mask that answers for every item.
pub(crate) fn partition(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, mask) = (read(input, "list")?, read(input, "mask")?);
    let mask = booleans(&mask, "mask")?;
    if mask.len() != list.len() {
        return Err(refusal("mask and list have different lengths"));
    }
    let (matched, unmatched) = if mask.is_empty() { (Vec::new(), Vec::new()) } else { selected(list, &mask) };
    Ok(vec![("matched", items(matched)), ("unmatched", items(unmatched))])
}

/// 📮️ Deals the items to two lists by a repeating pattern.
pub(crate) fn dispatch(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let pattern = pattern(input, "pattern", [true, false])?;
    let (first, second) = selected(list, &pattern);
    Ok(vec![("listA", items(first)), ("listB", items(second))])
}

fn distinct<'a>(values: impl Iterator<Item = &'a Value>, keep: impl Fn(&str) -> bool) -> Node {
    let mut seen = HashSet::new();
    items(values.filter(|value| {
        let key = identity(value);
        keep(&key) && seen.insert(key)
    }))
}

/// ❄️ Every value once, in order of first appearance.
pub(crate) fn unique(input: &Dictionary) -> Result<Outputs, EvalError> {
    Ok(vec![("distinct", distinct(read(input, "list")?.into_iter(), |_| true))])
}

/// 🪢️ The values of either list, each once.
pub(crate) fn union(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, other) = (read(input, "list")?, read(input, "other")?);
    Ok(vec![("united", distinct(list.into_iter().chain(other), |_| true))])
}

fn identities(values: Vec<&Value>) -> HashSet<String> {
    values.into_iter().map(identity).collect()
}

/// 🎯️ The values found in both lists, each once.
pub(crate) fn intersection(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, other) = (read(input, "list")?, identities(read(input, "other")?));
    Ok(vec![("common", distinct(list.into_iter(), |key| other.contains(key)))])
}

/// ➖️ The values of the list that the other one lacks, each once.
pub(crate) fn difference(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, other) = (read(input, "list")?, identities(read(input, "other")?));
    Ok(vec![("remaining", distinct(list.into_iter(), |key| !other.contains(key)))])
}

fn matches<'a>(input: &'a Dictionary) -> Result<impl Iterator<Item = bool> + 'a, EvalError> {
    let wanted = identity(value(input, "value")?.value());
    Ok(read(input, "list")?.into_iter().map(move |entry| identity(entry) == wanted))
}

/// 🔎️ The first index of a value, or -1.
pub(crate) fn index_of(input: &Dictionary) -> Result<Outputs, EvalError> {
    let position = matches(input)?.position(|found| found).map_or(-1.0, |index| index as f64);
    Ok(vec![("position", Node::Number(position))])
}

/// 🧭️ Every index of a value, in order.
pub(crate) fn indices_of(input: &Dictionary) -> Result<Outputs, EvalError> {
    let positions = matches(input)?.enumerate().filter(|(_, found)| *found).map(|(index, _)| Node::Number(index as f64)).collect();
    Ok(vec![("positions", Node::List(positions))])
}

/// 🕵️ Whether a value is in the list.
pub(crate) fn contains(input: &Dictionary) -> Result<Outputs, EvalError> {
    Ok(vec![("found", Node::Boolean(matches(input)?.any(|found| found)))])
}

/// 🧾️ How often a value is in the list.
pub(crate) fn count_of(input: &Dictionary) -> Result<Outputs, EvalError> {
    Ok(vec![("occurrences", Node::Number(matches(input)?.filter(|found| *found).count() as f64))])
}

fn ordered(list: &[&Value], keys: &[Scalar<'_>], descending: bool) -> Node {
    let mut order: Vec<usize> = (0..list.len()).collect();
    order.sort_by(|left, right| {
        let order = keys[*left].partial_cmp(&keys[*right]).unwrap_or(Ordering::Equal);
        if descending { order.reverse() } else { order }
    });
    items(order.into_iter().map(|index| list[index]))
}

fn key_values<'a>(input: &'a Dictionary, list: &[&'a Value]) -> Result<Vec<Scalar<'a>>, EvalError> {
    let name = if present(input, "key") { read_text(input, "key")? } else { "" };
    if !name.is_empty() {
        let fields = list.iter().map(|entry| entry.as_dictionary().and_then(|dictionary| dictionary.get(name)).ok_or_else(|| refusal(format!("an item has no key {name}")))).collect::<Result<Vec<_>, _>>()?;
        return scalars(fields.into_iter());
    }
    if !present(input, "keys") {
        return Err(refusal("connect keys or name a key"));
    }
    let keys = read_optional(input, "keys")?;
    if keys.len() != list.len() {
        return Err(refusal("keys and list have different lengths"));
    }
    scalars(keys.into_iter())
}

/// 🔤️ Sorts numbers, texts or booleans; equal values keep their order.
pub(crate) fn sort(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let descending = flag(input, "descending", false)?;
    Ok(vec![("sorted", ordered(&list, &scalars(list.iter().copied())?, descending))])
}

/// 🗝️ Sorts by a second list of keys or by a key inside every item.
pub(crate) fn sort_by(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let descending = flag(input, "descending", false)?;
    Ok(vec![("sorted", ordered(&list, &key_values(input, &list)?, descending))])
}

/// 🗂️ Collects the items into one list per key.
pub(crate) fn group_by(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let mut slots: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<(String, Vec<Node>)> = Vec::new();
    for (scalar, entry) in key_values(input, &list)?.into_iter().zip(&list) {
        let name = scalar.name();
        if name == neural_engine::SCHEMA_KEY {
            return Err(refusal("a group cannot be named $schema"));
        }
        let slot = *slots.entry(name.clone()).or_insert_with(|| {
            groups.push((name, Vec::new()));
            groups.len() - 1
        });
        groups[slot].1.push(item(entry));
    }
    let names = Node::List(groups.iter().map(|(name, _)| Node::Text(name.clone())).collect());
    Ok(vec![("groups", Node::Groups(groups.into_iter().map(|(name, members)| (name, Node::List(members))).collect())), ("names", names)])
}

/// 🤐️ Pairs the items at the same index, as far as the shorter list goes.
pub(crate) fn zip(input: &Dictionary) -> Result<Outputs, EvalError> {
    let (list, other) = (read(input, "list")?, read(input, "other")?);
    Ok(vec![("zipped", Node::List(list.into_iter().zip(other).map(|(left, right)| Node::Tuple(vec![item(left), item(right)])).collect()))])
}

/// 🤏️ Takes a list of pairs apart.
pub(crate) fn unzip(input: &Dictionary) -> Result<Outputs, EvalError> {
    let list = read(input, "list")?;
    let (mut firsts, mut seconds) = (Vec::with_capacity(list.len()), Vec::with_capacity(list.len()));
    for entry in list {
        let Ok([first, second]) = <[&Value; 2]>::try_from(inner(entry)?) else { return Err(refusal("every item has to be a pair")) };
        firsts.push(first);
        seconds.push(second);
    }
    Ok(vec![("firsts", items(firsts)), ("seconds", items(seconds))])
}
