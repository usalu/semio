//! 🔍️ Operators that answer questions about a text.

use crate::segments::Segmented;
use crate::work::{boolean_or, boolean_value, integer_or, number_value, output, refuse, text_input, Tick, Work};
use neural_engine::{Dictionary, EvalError};
use std::cmp::Ordering;

async fn prepared(text: String, fold: bool, tick: &Tick) -> Segmented {
    let text = Segmented::new(text, tick).await;
    if fold { text.folded(tick).await } else { text }
}

/// 📏️ Counts the user-visible characters.
pub fn length(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move { Ok(output("length", number_value(Segmented::new(text, &tick).await.len() as f64))) })
}

/// ⬜️ Tells whether a text holds nothing but white space.
pub fn is_blank(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move {
        tick.advance(text.len()).await;
        Ok(output("blank", boolean_value(text.chars().all(char::is_whitespace))))
    })
}

#[derive(Clone, Copy)]
enum Question {
    Contains,
    StartsWith,
    EndsWith,
    IndexOf(i64),
    Count,
}

fn search(input: &Dictionary, tick: Tick, question: Question) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let search = text_input(input, "search")?;
    let fold = boolean_or(input, "ignoreCase", false)?;
    if matches!(question, Question::Count) && search.is_empty() {
        return Err(refuse("search is empty"));
    }
    Work::new(&tick.clone(), text.len() + search.len(), async move {
        let text = prepared(text, fold, &tick).await;
        let needle = prepared(search, fold, &tick).await.text;
        Ok(match question {
            Question::Contains => output("found", boolean_value(needle.is_empty() || text.find(&needle, 0, &tick).await.is_some())),
            Question::StartsWith => output("starts", boolean_value(text.text.starts_with(&needle) && (needle.is_empty() || text.is_boundary(needle.len())))),
            Question::EndsWith => output("ends", boolean_value(text.text.ends_with(&needle) && (needle.is_empty() || text.is_boundary(text.text.len() - needle.len())))),
            Question::IndexOf(from) => {
                let from = usize::try_from(from).unwrap_or(0).min(text.len());
                let index = if needle.is_empty() { Some(from) } else { text.find(&needle, text.offset(from), &tick).await.map(|(start, _)| text.index_of(start)) };
                output("index", number_value(index.map_or(-1.0, |index| index as f64)))
            }
            Question::Count => output("count", number_value(text.occurrences(&needle, &tick).await.len() as f64)),
        })
    })
}

/// 🔎️ Tells whether a text occurs in another.
pub fn contains(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    search(input, tick, Question::Contains)
}

/// ⏮️ Tells whether a text begins with another.
pub fn starts_with(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    search(input, tick, Question::StartsWith)
}

/// ⏭️ Tells whether a text ends with another.
pub fn ends_with(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    search(input, tick, Question::EndsWith)
}

/// 📍️ Finds the index of the first occurrence, or -1.
pub fn index_of(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let from = integer_or(input, "from", 0)?;
    search(input, tick, Question::IndexOf(from))
}

/// 🧮️ Counts the occurrences that do not overlap.
pub fn count(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    search(input, tick, Question::Count)
}

/// ⚖️ Orders two texts by their code points.
pub fn compare(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let a = text_input(input, "a")?;
    let b = text_input(input, "b")?;
    let fold = boolean_or(input, "ignoreCase", false)?;
    Work::new(&tick.clone(), a.len() + b.len(), async move {
        let a = prepared(a, fold, &tick).await;
        let b = prepared(b, fold, &tick).await;
        let order = a.text.cmp(&b.text);
        let mut outputs = output("order", number_value(match order {
            Ordering::Less => -1.0,
            Ordering::Equal => 0.0,
            Ordering::Greater => 1.0,
        }));
        outputs.extend(output("equal", boolean_value(order == Ordering::Equal)));
        Ok(outputs)
    })
}
