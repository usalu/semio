//! ✏️ Operators that turn one text into another.

use crate::segments::Segmented;
use crate::work::{boolean_or, integer_or, output, refuse, text_input, text_or, text_value, Outputs, Tick, Work, TEXT_LIMIT};
use flow_extension_sdk::authoring::read_integer;
use neural_engine::{Dictionary, EvalError};

fn written(channel: &str, text: String) -> Result<Outputs, EvalError> {
    if text.len() > TEXT_LIMIT {
        return Err(refuse("the result is longer than 4 MiB"));
    }
    Ok(output(channel, text_value(text)))
}

/// 🔗️ Joins two texts.
pub fn concat(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let (a, b) = (text_input(input, "a")?, text_input(input, "b")?);
    let weight = a.len() + b.len();
    Work::new(&tick.clone(), weight, async move {
        tick.advance(weight).await;
        written("text", a + &b)
    })
}

async fn cased(text: &str, tick: &Tick, map: fn(&str) -> String) -> String {
    let mut result = String::with_capacity(text.len());
    let mut from = 0;
    for piece in text.split_inclusive(char::is_whitespace) {
        let to = piece.as_ptr() as usize - text.as_ptr() as usize + piece.len();
        if to - from >= 4096 || to == text.len() {
            result.push_str(&map(&text[from..to]));
            tick.advance(to - from).await;
            from = to;
        }
    }
    result
}

fn case(input: &Dictionary, tick: Tick, map: fn(&str) -> String) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move { written("textOut", cased(&text, &tick, map).await) })
}

/// 🔠️ Turns every letter into upper case.
pub fn upper(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    case(input, tick, str::to_uppercase)
}

/// 🔡️ Turns every letter into lower case.
pub fn lower(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    case(input, tick, str::to_lowercase)
}

/// 🆎️ Turns the first letter, or the first letter of every word, into upper case.
pub fn capitalize(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let words = boolean_or(input, "words", false)?;
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let mut result = String::with_capacity(text.text.len());
        let (mut inside, mut pending) = (false, true);
        for index in 0..text.len() {
            let cluster = text.get(index);
            let first = cluster.chars().next().unwrap_or(' ');
            if first.is_alphanumeric() && pending && !inside {
                result.extend(first.to_uppercase());
                result.push_str(&cluster[first.len_utf8()..]);
                pending = words;
            } else {
                result.push_str(cluster);
            }
            inside = first.is_alphanumeric() || (inside && (first == '\'' || first == '’'));
            tick.advance(cluster.len()).await;
        }
        written("textOut", result)
    })
}

/// 🧹️ Removes white space at the ends.
pub fn trim(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let side = text_or(input, "side", "both")?;
    let cut: fn(&str) -> &str = match side.as_str() {
        "both" => str::trim,
        "start" => str::trim_start,
        "end" => str::trim_end,
        _ => return Err(refuse("side expects both, start or end")),
    };
    Work::new(&tick.clone(), text.len(), async move {
        tick.advance(text.len()).await;
        written("textOut", cut(&text).to_owned())
    })
}

/// ↔️ Fills a text up to a number of characters.
pub fn pad(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let length = integer_or(input, "length", 8)?;
    let fill = text_or(input, "fill", " ")?;
    let side = text_or(input, "side", "start")?;
    if !(0..=TEXT_LIMIT as i64).contains(&length) {
        return Err(refuse("length expects a number from 0 to 4194304"));
    }
    if fill.is_empty() {
        return Err(refuse("fill is empty"));
    }
    if !matches!(side.as_str(), "both" | "start" | "end") {
        return Err(refuse("side expects both, start or end"));
    }
    let weight = text.len() + fill.len() + length as usize;
    Work::new(&tick.clone(), weight, async move {
        let text = Segmented::new(text, &tick).await;
        let fill = Segmented::new(fill, &tick).await;
        let missing = (length as usize).saturating_sub(text.len());
        let before = match side.as_str() {
            "start" => missing,
            "end" => 0,
            _ => missing / 2,
        };
        let mut result = String::new();
        for (count, tail) in [(before, text.text.as_str()), (missing - before, "")] {
            for index in 0..count {
                result.push_str(fill.get(index % fill.len()));
                if result.len() > TEXT_LIMIT {
                    return Err(refuse("the result is longer than 4 MiB"));
                }
                tick.advance(1).await;
            }
            result.push_str(tail);
        }
        written("textOut", result)
    })
}

/// 🔂️ Writes a text several times in a row.
pub fn repeat(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let count = integer_or(input, "count", 2)?;
    let count = usize::try_from(count).map_err(|_| refuse("count is negative"))?;
    let length = text.len().checked_mul(count).filter(|&length| length <= TEXT_LIMIT).ok_or_else(|| refuse("the result is longer than 4 MiB"))?;
    Work::new(&tick.clone(), length, async move {
        let mut result = String::with_capacity(length);
        while result.len() < length {
            result.push_str(&text);
            tick.advance(text.len()).await;
        }
        written("textOut", result)
    })
}

/// 🔃️ Writes the characters from last to first.
pub fn reverse(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let mut result = String::with_capacity(text.text.len());
        for index in (0..text.len()).rev() {
            result.push_str(text.get(index));
            tick.advance(1).await;
        }
        written("textOut", result)
    })
}

/// 🔁️ Puts a replacement where the searched text stands.
pub fn replace(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let search = text_input(input, "search")?;
    let replacement = text_or(input, "replacement", "")?;
    let all = boolean_or(input, "all", true)?;
    if search.is_empty() {
        return Err(refuse("search is empty"));
    }
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let (mut result, mut from) = (String::new(), 0);
        while let Some((start, end)) = text.find(&search, from, &tick).await {
            result.push_str(&text.text[from..start]);
            result.push_str(&replacement);
            tick.advance(end - from).await;
            from = end;
            if !all || result.len() > TEXT_LIMIT {
                break;
            }
        }
        result.push_str(&text.text[from..]);
        written("textOut", result)
    })
}

fn position(index: i64, length: usize) -> i64 {
    if index < 0 { index.saturating_add(length as i64) } else { index }
}

fn inside(index: i64, length: usize, name: &str) -> Result<usize, EvalError> {
    usize::try_from(position(index, length)).ok().filter(|&found| found <= length).ok_or_else(|| refuse(format!("{name} {index} lies outside a text of {length} characters")))
}

fn clamped(index: i64, length: usize) -> usize {
    position(index, length).clamp(0, length as i64) as usize
}

/// 📥️ Puts a text in front of the character at an index.
pub fn insert(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let index = integer_or(input, "index", 0)?;
    let insertion = text_or(input, "insertion", "")?;
    Work::new(&tick.clone(), text.len() + insertion.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let at = text.offset(inside(index, text.len(), "index")?);
        written("textOut", [&text.text[..at], &insertion, &text.text[at..]].concat())
    })
}

/// ➖️ Takes characters out of a text.
pub fn remove(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let start = integer_or(input, "start", 0)?;
    let count = integer_or(input, "count", 1)?;
    let count = usize::try_from(count).map_err(|_| refuse("count is negative"))?;
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let from = inside(start, text.len(), "start")?;
        let to = from.saturating_add(count).min(text.len());
        written("textOut", [text.slice(0, from), text.slice(to, text.len())].concat())
    })
}

/// 🍰️ Takes the characters between two indices; negative indices count from the end.
pub fn slice(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let start = integer_or(input, "start", 0)?;
    let end = if input.get("end").is_some_and(|value| !value.is_null()) { Some(read_integer(input, "end")?) } else { None };
    Work::new(&tick.clone(), text.len(), async move {
        let text = Segmented::new(text, &tick).await;
        let from = clamped(start, text.len());
        let to = end.map_or(text.len(), |end| clamped(end, text.len()));
        written("textOut", text.slice(from, to).to_owned())
    })
}
