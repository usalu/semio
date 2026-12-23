//! 🧵️ Operators that search a text with a regular expression.

/// ⚙️ The matching machine.
#[path = "⚙️engine/🦀️.rs"]
pub mod engine;

use super::parts::Pieces;
use super::segments::Segmented;
use super::work::{boolean_or, boolean_value, list_value, number_value, output, refuse, text_input, text_or, text_value, Tick, Work, LIST_LIMIT, TEXT_LIMIT};
use engine::{Pattern, UNSET};
use neural_engine::{Dictionary, EvalError, SCHEMA_KEY};
use semio_framework_value::DslValue;

fn prepared(input: &Dictionary) -> Result<(String, Pattern), EvalError> {
    let text = text_input(input, "text")?;
    let pattern = Pattern::new(&text_input(input, "pattern")?, &text_or(input, "flags", "")?)?;
    Ok((text, pattern))
}

fn weight(text: &str, pattern: &Pattern) -> usize {
    text.len().saturating_mul(pattern.size())
}

fn group<'a>(text: &'a str, slots: &[usize], index: usize) -> &'a str {
    let (start, end) = (slots[2 * index], slots[2 * index + 1]);
    if start == UNSET || end == UNSET { "" } else { &text[start..end] }
}

fn groups(text: &str, slots: &[usize], count: usize) -> DslValue {
    list_value((1..=count).map(|index| text_value(group(text, slots, index))))
}

fn after(text: &str, at: usize) -> Option<usize> {
    text[at..].chars().next().map(|character| at + character.len_utf8())
}

/// 🚶️ Walks over the successive matches of a pattern.
struct Walk<'a> {
    text: &'a str,
    pattern: &'a Pattern,
    next: Option<usize>,
}

impl Walk<'_> {
    async fn step(&mut self, tick: &Tick) -> Option<Vec<usize>> {
        let slots = self.pattern.find(self.text, self.next?, tick).await?;
        self.next = if slots[0] == slots[1] { after(self.text, slots[1]) } else { Some(slots[1]) };
        Some(slots)
    }
}

/// 🎯️ Reports the first match with its groups.
pub fn match_pattern(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let (text, pattern) = prepared(input)?;
    Work::new(&tick.clone(), weight(&text, &pattern), async move {
        let text = Segmented::new(text, &tick).await;
        let slots = pattern.find(&text.text, 0, &tick).await;
        let found = |index| slots.as_ref().map_or("", |slots| group(&text.text, slots, index));
        let mut outputs = output("matched", boolean_value(slots.is_some()));
        outputs.extend(output("match", text_value(found(0))));
        outputs.extend(output("start", number_value(slots.as_ref().map_or(-1.0, |slots| text.index_of(slots[0]) as f64))));
        let captured = if slots.is_some() { pattern.groups } else { 0 };
        outputs.extend(output("groups", list_value((1..=captured).map(|index| text_value(found(index))))));
        let named = pattern.names.iter().filter(|_| slots.is_some()).map(|(name, index)| (name.clone(), text_value(found(*index))));
        outputs.extend(output("named", DslValue::Object(std::iter::once((SCHEMA_KEY.to_owned(), DslValue::String("dictionary".to_owned()))).chain(named).collect())));
        Ok(outputs)
    })
}

/// 🔭️ Reports every match that does not overlap the one before.
pub fn find_all(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let (text, pattern) = prepared(input)?;
    Work::new(&tick.clone(), weight(&text, &pattern), async move {
        let text = Segmented::new(text, &tick).await;
        let (mut matches, mut starts, mut captured) = (Pieces::default(), Vec::new(), Vec::new());
        let mut walk = Walk { text: &text.text, pattern: &pattern, next: Some(0) };
        while let Some(slots) = walk.step(&tick).await {
            matches.push(group(&text.text, &slots, 0))?;
            starts.push(number_value(text.index_of(slots[0]) as f64));
            captured.push(groups(&text.text, &slots, pattern.groups));
            if captured.len().saturating_mul(pattern.groups) > LIST_LIMIT {
                return Err(refuse("the result has more than 100000 items"));
            }
        }
        let mut outputs = output("count", number_value(starts.len() as f64));
        outputs.extend(matches.outputs("matches"));
        outputs.extend(output("starts", list_value(starts)));
        outputs.extend(output("groups", list_value(captured)));
        Ok(outputs)
    })
}

fn expand(result: &mut String, replacement: &str, text: &str, slots: &[usize], pattern: &Pattern) {
    let mut rest = replacement;
    while let Some(at) = rest.find('$') {
        result.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let digits = rest.bytes().take(2).take_while(u8::is_ascii_digit).count();
        let numbered = (1..=digits).rev().find_map(|length| rest[..length].parse::<usize>().ok().filter(|&index| (1..=pattern.groups).contains(&index)).map(|index| (index, length)));
        let named = rest.strip_prefix('<').and_then(|name| name.split_once('>')).and_then(|(name, _)| pattern.names.iter().find(|(known, _)| known == name).map(|(known, index)| (*index, known.len() + 2)));
        if let Some((index, length)) = numbered.or(named) {
            result.push_str(group(text, slots, index));
            rest = &rest[length..];
        } else if let Some(after) = rest.strip_prefix('&') {
            result.push_str(group(text, slots, 0));
            rest = after;
        } else {
            result.push('$');
            rest = rest.strip_prefix('$').unwrap_or(rest);
        }
    }
    result.push_str(rest);
}

/// 🔄️ Puts a replacement where the pattern matches; `$1`, `$<name>`, `$&` and `$$` refer to the match.
pub fn replace_pattern(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let (text, pattern) = prepared(input)?;
    let replacement = text_or(input, "replacement", "")?;
    let all = boolean_or(input, "all", true)?;
    Work::new(&tick.clone(), weight(&text, &pattern), async move {
        let (mut result, mut copied, mut count) = (String::new(), 0, 0u32);
        let mut walk = Walk { text: &text, pattern: &pattern, next: Some(0) };
        while let Some(slots) = walk.step(&tick).await {
            result.push_str(&text[copied..slots[0]]);
            expand(&mut result, &replacement, &text, &slots, &pattern);
            copied = slots[1];
            count += 1;
            if result.len() > TEXT_LIMIT {
                return Err(refuse("the result is longer than 4 MiB"));
            }
            if !all {
                break;
            }
        }
        result.push_str(&text[copied..]);
        if result.len() > TEXT_LIMIT {
            return Err(refuse("the result is longer than 4 MiB"));
        }
        let mut outputs = output("textOut", text_value(result));
        outputs.extend(output("count", number_value(f64::from(count))));
        Ok(outputs)
    })
}

/// ✂️ Cuts a text at every match of the pattern.
pub fn split_pattern(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let (text, pattern) = prepared(input)?;
    Work::new(&tick.clone(), weight(&text, &pattern), async move {
        let (mut parts, mut copied) = (Pieces::default(), 0);
        let mut walk = Walk { text: &text, pattern: &pattern, next: Some(0) };
        while let Some(slots) = walk.step(&tick).await {
            let (start, end) = (slots[0], slots[1]);
            if start == end && (start == 0 || start == text.len() || start == copied) {
                continue;
            }
            parts.push(&text[copied..start])?;
            copied = end;
        }
        if !text.is_empty() || pattern.find("", 0, &tick).await.is_none() {
            parts.push(&text[copied..])?;
        }
        Ok(parts.outputs("parts"))
    })
}
