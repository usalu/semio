//! ⚡️ List operators whose work does not grow with the list: they evaluate in one short call.

use super::job::{as_item, hold, length, list_at, same_schema, Held};
use flow_extension_sdk::authoring::{number, outputs, read_boolean, read_integer};
use neural_engine::{ColdDictionaryBuilder, Dictionary, EvalError, Value, SCHEMA_KEY};

const MAXIMUM_READ: i64 = 1024;

fn item_at<'a>(list: &'a Dictionary, index: usize) -> Result<&'a Value, EvalError> {
    list.get(&index.to_string()).ok_or_else(|| EvalError::InvalidInput(format!("the list has no item at index {index}")))
}

fn position(input: &Dictionary, list: &Dictionary) -> Result<usize, EvalError> {
    let index = if input.get("index").is_some() { read_integer(input, "index")? } else { 0 };
    usize::try_from(index).ok().filter(|index| *index < length(list)).ok_or_else(|| EvalError::InvalidInput("index out of range".into()))
}

fn new_item(input: &Dictionary, list: &Dictionary, replaced: Option<usize>) -> Result<Held, EvalError> {
    let item = as_item(input.get("value").ok_or_else(|| EvalError::MissingInput("value".into()))?)?;
    if let Some(other) = (0..length(list)).find(|index| Some(*index) != replaced) {
        let mut schema = None;
        same_schema(&mut schema, item_at(list, other)?)?;
        same_schema(&mut schema, item.value())?;
    }
    Ok(item)
}

flow_extension_sdk::immediate_operator!(
    /// 📭️ Creates an empty list.
    Empty, |_input| Ok(outputs([("list", Value::Dictionary(Dictionary::with_schema("list")))]))
);

flow_extension_sdk::immediate_operator!(
    /// 📦️ Wraps the connected value into a list; a whole merged output gives one item per channel, in channel order.
    Pack, |input| {
        let connected: Vec<&Value> = match input.get("*") {
            Some(value) => vec![value],
            None => input.iter().filter(|(key, _)| key.as_str() != SCHEMA_KEY).map(|(_, value)| value).collect(),
        };
        let mut schema = None;
        let mut items = Vec::with_capacity(connected.len());
        for value in connected {
            let item = as_item(value)?;
            same_schema(&mut schema, item.value())?;
            items.push(item);
        }
        let mut list = ColdDictionaryBuilder::from_dictionary(Dictionary::with_schema("list"));
        for (index, item) in items.into_iter().enumerate() {
            list.insert(index.to_string(), item.into_value());
        }
        Ok(outputs([("list", Value::Dictionary(list.finish()))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🔍️ Reads consecutive items from an index, optionally wrapping around the ends; `count` is not a channel: the host sets it to the number of output ports.
    Get, |input| {
        let list = list_at(input, "list")?;
        let index = if input.get("index").is_some() { read_integer(input, "index")? } else { 0 };
        let wrap = input.get("wrap").is_some() && read_boolean(input, "wrap")?;
        let count = if input.get("count").is_some() { read_integer(input, "count")? } else { 1 };
        if !(1..=MAXIMUM_READ).contains(&count) {
            return Err(EvalError::InvalidInput("count is not between 1 and 1024".into()));
        }
        let size = length(list) as i64;
        if size == 0 {
            return Err(EvalError::InvalidInput("the list is empty".into()));
        }
        let mut items = Vec::with_capacity(count as usize);
        for offset in 0..count {
            let at = if wrap { (index.rem_euclid(size) + offset) % size } else { index.saturating_add(offset) };
            if !(0..size).contains(&at) {
                return Err(EvalError::InvalidInput("index out of range".into()));
            }
            items.push(item_at(list, at as usize)?);
        }
        let mut channels = ColdDictionaryBuilder::new();
        for (offset, item) in items.into_iter().enumerate() {
            channels.insert(offset.to_string(), match item {
                Value::Dictionary(_) => hold(item).into_value(),
                Value::Atom(_) => as_item(item)?.into_value(),
            });
        }
        Ok(channels.finish())
    }
);

flow_extension_sdk::immediate_operator!(
    /// ✏️ Replaces the item at an index.
    Set, |input| {
        let list = list_at(input, "list")?;
        let index = position(input, list)?;
        let item = new_item(input, list, Some(index))?;
        Ok(outputs([("listOut", Value::Dictionary(list.clone().insert(index.to_string(), item.into_value())))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// ➕️ Adds an item at the end.
    Append, |input| {
        let list = list_at(input, "list")?;
        let item = new_item(input, list, None)?;
        Ok(outputs([("listOut", Value::Dictionary(list.clone().insert(length(list).to_string(), item.into_value())))]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 📏️ Counts the items of a list.
    Size, |input| Ok(outputs([("count", number(length(list_at(input, "list")?) as f64)?)]))
);

flow_extension_sdk::immediate_operator!(
    /// 🥇️ Reads the first item.
    First, |input| {
        let list = list_at(input, "list")?;
        if length(list) == 0 { return Err(EvalError::InvalidInput("the list is empty".into())); }
        Ok(outputs([("item", as_item(item_at(list, 0)?)?.into_value())]))
    }
);

flow_extension_sdk::immediate_operator!(
    /// 🔚️ Reads the last item.
    Last, |input| {
        let list = list_at(input, "list")?;
        let last = length(list).checked_sub(1).ok_or_else(|| EvalError::InvalidInput("the list is empty".into()))?;
        Ok(outputs([("item", as_item(item_at(list, last)?)?.into_value())]))
    }
);
