//! 🧩️ Operators that take a text apart into a list and put a list together again.

use super::segments::Segmented;
use super::work::{list_value, output, refuse, scalar_string, text_input, text_or, text_value, Outputs, Tick, Work, LIST_LIMIT, TEXT_LIMIT};
use flow_extension_sdk::authoring::read_items;
use neural_engine::{Dictionary, EvalError};

/// 🧺️ Collects the items of a text list and refuses an oversized one.
#[derive(Default)]
pub struct Pieces(Vec<String>);

impl Pieces {
    /// ➕️ Appends one item.
    pub fn push(&mut self, piece: &str) -> Result<(), EvalError> {
        if self.0.len() == LIST_LIMIT {
            return Err(refuse("the result has more than 100000 items"));
        }
        self.0.push(piece.to_owned());
        Ok(())
    }

    /// 📤️ Writes the collected items to a list channel.
    pub fn outputs(self, channel: &str) -> Outputs {
        output(channel, list_value(self.0.into_iter().map(text_value)))
    }
}

/// 🪓️ Cuts a text at every occurrence of a separator.
pub fn split(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let separator = text_or(input, "separator", ",")?;
    if separator.is_empty() {
        return Err(refuse("separator is empty"));
    }
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let (mut parts, mut from) = (Pieces::default(), 0);
        while let Some((start, end)) = text.find(&separator, from, &tick).await {
            parts.push(&text.text[from..start])?;
            tick.advance(end - from).await;
            from = end;
        }
        parts.push(&text.text[from..])?;
        Ok(parts.outputs("parts"))
    })
}

/// 📜️ Cuts a text into its lines.
pub fn lines(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move {
        let mut lines = Pieces::default();
        let mut rest = text.as_str();
        while !rest.is_empty() {
            let end = rest.find(['\n', '\r']).unwrap_or(rest.len());
            lines.push(&rest[..end])?;
            let skip = if rest[end..].starts_with("\r\n") { 2 } else { usize::from(end < rest.len()) };
            rest = &rest[end + skip..];
            tick.advance(end + skip).await;
        }
        Ok(lines.outputs("lines"))
    })
}

/// 🔡️ Cuts a text into its user-visible characters.
pub fn characters(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let mut characters = Pieces::default();
        for index in 0..text.len() {
            characters.push(text.get(index))?;
            tick.advance(1).await;
        }
        Ok(characters.outputs("characters"))
    })
}

/// 💬️ Picks the words: runs of letters and digits, joined by apostrophes and hyphens.
pub fn words(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let inner = |index: usize| text.get(index).chars().next().is_some_and(char::is_alphanumeric);
        let mut words = Pieces::default();
        let mut index = 0;
        while index < text.len() {
            if !inner(index) {
                index += 1;
                tick.advance(1).await;
                continue;
            }
            let from = index;
            while index < text.len() && (inner(index) || (matches!(text.get(index), "'" | "’" | "-") && index + 1 < text.len() && inner(index + 1))) {
                index += 1;
                tick.advance(1).await;
            }
            words.push(text.slice(from, index))?;
        }
        Ok(words.outputs("words"))
    })
}

/// 🪡️ Writes the items of a list one after the other with a separator between them.
pub fn join(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let items = read_items(input, "list")?.into_iter().enumerate().map(|(index, item)| scalar_string(item).ok_or_else(|| refuse(format!("item {index} of list is not a text, number or boolean")))).collect::<Result<Vec<_>, _>>()?;
    let separator = text_or(input, "separator", ", ")?;
    let weight = items.iter().map(|item| item.len() + separator.len()).sum();
    Work::new(&tick.clone(), weight, async move {
        let mut result = String::new();
        for (index, item) in items.iter().enumerate() {
            if index > 0 {
                result.push_str(&separator);
            }
            result.push_str(item);
            if result.len() > TEXT_LIMIT {
                return Err(refuse("the result is longer than 4 MiB"));
            }
            tick.advance(item.len() + separator.len()).await;
        }
        Ok(output("text", text_value(result)))
    })
}
