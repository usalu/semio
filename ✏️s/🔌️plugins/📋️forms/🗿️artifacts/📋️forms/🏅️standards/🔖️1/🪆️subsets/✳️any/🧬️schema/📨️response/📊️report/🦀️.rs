//! 📊️ Readable answers, column layout, timestamps and incrementally computed statistics over stored responses.

#[path = "🪈️piping/🦀️.rs"]
pub mod piping;
#[path = "💯️scoring/🦀️.rs"]
pub mod scoring;

use super::FormsResponse;
use crate::schema::definition::FormsDefinition;
use semio_framework_value::DslValue;
use std::collections::HashMap;

pub const LATEST_TEXTS: usize = 5;
pub const BAR_LIMIT: usize = 64;
pub const HISTOGRAM_BINS: usize = 8;

/// 🗣️ The locale words and date order a readable answer needs; the caller supplies them, there is no default language.
#[derive(Clone, Copy, Debug)]
pub struct ReportWords<'a> {
    pub yes: &'a str,
    pub no: &'a str,
    pub signature: &'a str,
    pub day_first: bool,
}

/// 🏛️ One question as a column of the response table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportColumn {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub options: Vec<(String, String)>,
    pub rows: Vec<(String, String)>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
}

impl ReportColumn {
    fn option_label<'a>(&'a self, value: &'a str) -> &'a str {
        self.options.iter().find(|(option, _)| option == value).map_or(value, |(_, label)| label.as_str())
    }

    fn row_label<'a>(&'a self, value: &'a str) -> &'a str {
        self.rows.iter().find(|(row, _)| row == value).map_or(value, |(_, label)| label.as_str())
    }

    fn summarises_numbers(&self) -> bool {
        matches!(self.kind.as_str(), "number" | "slider" | "rating" | "scale" | "calculated")
    }

    fn lists_texts(&self) -> bool {
        !matches!(self.kind.as_str(), "single" | "multi" | "boolean" | "ranking" | "matrix" | "rating" | "scale" | "number" | "slider")
    }
}

/// 🏛️ The answerable questions of the current definition in form order.
pub fn definition_columns(definition: &FormsDefinition) -> Vec<ReportColumn> {
    definition.steps.iter().flat_map(|step| &step.blocks).filter(|question| !matches!(question.kind.as_str(), "note" | "image")).map(|question| ReportColumn { label: piping::preview(definition, &question.label), ..question_column(question) }).collect()
}

/// 🏛️ One question as a column.
pub fn question_column(question: &crate::FormQuestion) -> ReportColumn {
    let options = |list: &Option<Vec<_>>| list.iter().flatten().map(|option: &semio_framework_artifact_playbook_playbook::PlaybookBlockOption| (option.value.clone(), option.label.clone())).collect();
    ReportColumn { id: question.id.clone(), label: question.label.clone(), kind: question.kind.clone(), options: options(&question.options), rows: options(&question.rows), minimum: question.min, maximum: question.max }
}

/// ➕️ Appends the questions a response answered that the current definition no longer has.
pub fn extend_columns(columns: &mut Vec<ReportColumn>, index: &mut HashMap<String, usize>, response: &FormsResponse) {
    for answer in &response.answers {
        if !index.contains_key(&answer.question_id) {
            index.insert(answer.question_id.clone(), columns.len());
            columns.push(ReportColumn { id: answer.question_id.clone(), label: answer.label.clone(), kind: answer.kind.clone(), ..Default::default() });
        }
    }
}

/// 🗂️ Column positions by question id.
pub fn column_index(columns: &[ReportColumn]) -> HashMap<String, usize> {
    columns.iter().enumerate().map(|(position, column)| (column.id.clone(), position)).collect()
}

fn number_text(value: &DslValue) -> Option<String> {
    value.as_f64().map(|number| if number.fract() == 0.0 && number.abs() < 9.0e15 { format!("{}", number as i64) } else { number.to_string() })
}

fn member<'a>(entries: &'a [(String, DslValue)], name: &str) -> Option<&'a DslValue> {
    entries.iter().find(|(key, _)| key == name).map(|(_, value)| value)
}

fn date_text(value: &str, day_first: bool) -> String {
    let (date, time) = value.split_once('T').map_or((value, None), |(date, time)| (date, Some(time)));
    let parts: Vec<&str> = date.split('-').collect();
    let date = match parts.as_slice() {
        [year, month, day] if day_first && year.len() == 4 => format!("{day}.{month}.{year}"),
        _ => date.to_string(),
    };
    time.map_or(date.clone(), |time| format!("{date} {time}"))
}

/// 🔤️ One answer as a person reads it: option labels, yes and no, dates; empty when unanswered. Never raw JSON.
pub fn answer_text(column: &ReportColumn, value: &DslValue, words: &ReportWords<'_>) -> String {
    match value {
        DslValue::Null => String::new(),
        DslValue::Bool(flag) => if *flag { words.yes } else { words.no }.to_string(),
        DslValue::String(text) if matches!(column.kind.as_str(), "date" | "dateTime") => date_text(text, words.day_first),
        DslValue::String(text) => column.option_label(text).to_string(),
        DslValue::Number(_) if column.kind == "calculated" => value.as_f64().map(crate::playbook::playbook_number_text).unwrap_or_default(),
        DslValue::Number(_) => number_text(value).unwrap_or_default(),
        DslValue::Array(items) => items.iter().map(|item| answer_text(column, item, words)).filter(|text| !text.is_empty()).collect::<Vec<_>>().join(match column.kind.as_str() { "ranking" => " > ", "vector" => ", ", _ => "; " }),
        DslValue::Object(entries) if column.kind == "matrix" => entries.iter().map(|(row, choice)| format!("{}: {}", column.row_label(row), answer_text(column, choice, words))).collect::<Vec<_>>().join("; "),
        DslValue::Object(entries) if crate::playbook::is_extension_block_kind(&column.kind) => entries.iter().filter(|(key, _)| !key.starts_with("__")).map(|(key, member)| format!("{key}: {}", answer_text(column, member, words))).collect::<Vec<_>>().join("; "),
        DslValue::Object(entries) => {
            if let Some(other) = member(entries, "other").and_then(DslValue::as_str) { return other.to_string(); }
            if member(entries, "strokes").is_some() { return words.signature.to_string(); }
            if let Some(name) = member(entries, "name").and_then(DslValue::as_str) {
                return member(entries, "size").and_then(number_text).map_or_else(|| name.to_string(), |size| format!("{name} ({size} B)"));
            }
            String::new()
        }
        _ => String::new(),
    }
}

fn civil(milliseconds: u64) -> (u64, u64, u64, u64, u64, u64, u64) {
    let (seconds, millis) = (milliseconds / 1000, milliseconds % 1000);
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let shifted = days + 719_468;
    let era = shifted / 146_097;
    let day_of_era = shifted % 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 { month_index + 3 } else { month_index - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day, rest / 3600, rest % 3600 / 60, rest % 60, millis)
}

/// 🕰️ ISO 8601 UTC with milliseconds.
pub fn iso_timestamp(milliseconds: u64) -> String {
    let (year, month, day, hour, minute, second, millis) = civil(milliseconds);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z")
}

/// 📅️ The same instant for reading.
pub fn readable_timestamp(milliseconds: u64, day_first: bool) -> String {
    let (year, month, day, hour, minute, _, _) = civil(milliseconds);
    format!("{} UTC", date_text(&format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}"), day_first))
}

/// 🔍️ What the reader asked for: a case-insensitive search and one sort column; an empty column sorts by submission time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportQuery {
    pub search: String,
    pub sort: String,
    pub descending: bool,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct ReportBar {
    pub label: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct NumberSummary {
    pub average: f64,
    pub median: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct QuestionSummary {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub answered: u32,
    pub bars: Vec<ReportBar>,
    pub number: Option<NumberSummary>,
    pub latest: Vec<String>,
}

/// 📋️ The computed view: matching response positions in display order and one summary per column.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
pub struct ResponseReport {
    pub total: u32,
    pub matched: Vec<u32>,
    pub questions: Vec<QuestionSummary>,
}

#[derive(Default)]
struct Tally {
    answered: u32,
    bars: Vec<ReportBar>,
    numbers: Vec<f64>,
    latest: Vec<(u64, String)>,
    months: std::collections::BTreeMap<String, u32>,
    day_first: bool,
}

fn rounded(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

/// 📶️ One bar per distinct number while there are few, else equal-width intervals; `sorted` is ascending.
fn histogram(sorted: &[f64]) -> Vec<ReportBar> {
    let (Some(&low), Some(&high)) = (sorted.first(), sorted.last()) else { return Vec::new() };
    let text = |value: f64| number_text(&DslValue::Number(semio_framework_value::Number::Float(rounded(value)))).unwrap_or_default();
    let mut distinct = sorted.to_vec();
    distinct.dedup();
    if distinct.len() <= HISTOGRAM_BINS {
        return distinct.iter().map(|value| ReportBar { label: text(*value), count: sorted.iter().filter(|number| *number == value).count() as u32 }).collect();
    }
    let width = (high - low) / HISTOGRAM_BINS as f64;
    let mut counts = [0u32; HISTOGRAM_BINS];
    for value in sorted {
        counts[(((value - low) / width) as usize).min(HISTOGRAM_BINS - 1)] += 1;
    }
    counts.iter().enumerate().map(|(bin, count)| ReportBar { label: format!("{} – {}", text(low + width * bin as f64), text(low + width * (bin + 1) as f64)), count: *count }).collect()
}

impl Tally {
    fn seeded(column: &ReportColumn, words: &ReportWords<'_>) -> Self {
        let labels: Vec<String> = match column.kind.as_str() {
            "single" | "multi" | "ranking" => column.options.iter().map(|(_, label)| label.clone()).collect(),
            "boolean" => vec![words.yes.to_string(), words.no.to_string()],
            "rating" => (1..=column.maximum.unwrap_or(5.0).clamp(1.0, 10.0) as u32).map(|value| value.to_string()).collect(),
            "scale" => {
                let low = column.minimum.unwrap_or(0.0) as i64;
                let high = column.maximum.unwrap_or(10.0) as i64;
                (low..=high.min(low + BAR_LIMIT as i64 - 1)).map(|value| value.to_string()).collect()
            }
            _ => Vec::new(),
        };
        Self { bars: labels.into_iter().take(BAR_LIMIT).map(|label| ReportBar { label, count: 0 }).collect(), day_first: words.day_first, ..Default::default() }
    }

    fn count(&mut self, label: String) {
        if label.is_empty() { return; }
        match self.bars.iter().position(|bar| bar.label == label) {
            Some(index) => self.bars[index].count += 1,
            None if self.bars.len() < BAR_LIMIT => self.bars.push(ReportBar { label, count: 1 }),
            None => {}
        }
    }

    fn add(&mut self, column: &ReportColumn, value: &DslValue, text: String, submitted_at: u64, words: &ReportWords<'_>) {
        if text.is_empty() { return; }
        self.answered += 1;
        if column.summarises_numbers() {
            if let Some(number) = value.as_f64() { self.numbers.push(number); }
        }
        if let ("date" | "dateTime", Some(month)) = (column.kind.as_str(), value.as_str().and_then(|date| date.get(..7))) {
            *self.months.entry(month.to_string()).or_default() += 1;
        }
        match (column.kind.as_str(), value) {
            ("single" | "boolean" | "rating" | "scale", _) => self.count(text),
            ("multi", DslValue::Array(items)) => items.iter().for_each(|item| self.count(answer_text(column, item, words))),
            ("ranking", DslValue::Array(items)) => items.first().into_iter().for_each(|item| self.count(answer_text(column, item, words))),
            ("matrix", DslValue::Object(entries)) => entries.iter().for_each(|(row, choice)| self.count(format!("{}: {}", column.row_label(row), answer_text(column, choice, words)))),
            _ if column.lists_texts() => {
                let at = self.latest.partition_point(|(stamp, _)| *stamp >= submitted_at);
                if at < LATEST_TEXTS {
                    self.latest.insert(at, (submitted_at, text));
                    self.latest.truncate(LATEST_TEXTS);
                }
            }
            _ => {}
        }
    }

    fn summary(mut self, column: &ReportColumn) -> QuestionSummary {
        self.numbers.sort_by(f64::total_cmp);
        let number = (!self.numbers.is_empty()).then(|| {
            let count = self.numbers.len();
            NumberSummary { average: self.numbers.iter().sum::<f64>() / count as f64, median: (self.numbers[(count - 1) / 2] + self.numbers[count / 2]) / 2.0, min: self.numbers[0], max: self.numbers[count - 1] }
        });
        if matches!(column.kind.as_str(), "number" | "slider") {
            self.bars = histogram(&self.numbers);
        }
        if !self.months.is_empty() {
            let skipped = self.months.len().saturating_sub(BAR_LIMIT);
            let day_first = self.day_first;
            self.bars = std::mem::take(&mut self.months).into_iter().skip(skipped).map(|(month, count)| ReportBar { label: match month.split_once('-') { Some((year, month)) if day_first => format!("{month}.{year}"), _ => month }, count }).collect();
        }
        QuestionSummary { id: column.id.clone(), label: column.label.clone(), kind: column.kind.clone(), answered: self.answered, bars: self.bars, number, latest: self.latest.into_iter().map(|(_, text)| text).collect() }
    }
}

enum SortKey {
    Missing,
    Number(f64),
    Text(String),
}

impl SortKey {
    fn compare(&self, other: &Self, descending: bool) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        let ordered = match (self, other) {
            (Self::Missing, Self::Missing) => return Ordering::Equal,
            (Self::Missing, _) => return Ordering::Greater,
            (_, Self::Missing) => return Ordering::Less,
            (Self::Number(left), Self::Number(right)) => left.total_cmp(right),
            (Self::Number(_), Self::Text(_)) => Ordering::Less,
            (Self::Text(_), Self::Number(_)) => Ordering::Greater,
            (Self::Text(left), Self::Text(right)) => left.cmp(right),
        };
        if descending { ordered.reverse() } else { ordered }
    }
}

/// 🧵️ Folds one response at a time so a caller can report progress or stop between any two.
pub struct ReportBuilder {
    query: ReportQuery,
    search: String,
    columns: Vec<ReportColumn>,
    index: HashMap<String, usize>,
    tallies: Vec<Tally>,
    order: Vec<(SortKey, u32)>,
    cursor: usize,
}

impl ReportBuilder {
    pub fn new(definition: &FormsDefinition, query: ReportQuery, words: &ReportWords<'_>) -> Self {
        let columns = definition_columns(definition);
        let index = column_index(&columns);
        let tallies = columns.iter().map(|column| Tally::seeded(column, words)).collect();
        Self { search: query.search.to_lowercase(), query, columns, index, tallies, order: Vec::new(), cursor: 0 }
    }

    /// ⏱️ Responses folded so far.
    pub fn done(&self) -> usize {
        self.cursor
    }

    /// 👣️ Folds at most `budget` responses and answers whether all of them are folded.
    pub fn advance(&mut self, responses: &[FormsResponse], words: &ReportWords<'_>, budget: usize) -> bool {
        for response in responses.iter().skip(self.cursor).take(budget) {
            let known = self.columns.len();
            extend_columns(&mut self.columns, &mut self.index, response);
            for column in &self.columns[known..] { self.tallies.push(Tally::seeded(column, words)); }
            let texts: Vec<(usize, &DslValue, String)> = response.answers.iter().filter_map(|answer| self.index.get(&answer.question_id).map(|position| (*position, &answer.value, answer_text(&self.columns[*position], &answer.value, words)))).collect();
            if self.search.is_empty() || response.id.to_lowercase().contains(&self.search) || texts.iter().any(|(_, _, text)| text.to_lowercase().contains(&self.search)) {
                let key = if self.query.sort.is_empty() {
                    SortKey::Number(response.submitted_at as f64)
                } else {
                    texts.iter().find(|(position, _, text)| self.columns[*position].id == self.query.sort && !text.is_empty()).map_or(SortKey::Missing, |(_, value, text)| value.as_f64().map_or_else(|| SortKey::Text(match value { DslValue::String(raw) if matches!(self.columns[self.index[&self.query.sort]].kind.as_str(), "date" | "dateTime") => raw.clone(), _ => text.to_lowercase() }), SortKey::Number))
                };
                self.order.push((key, self.cursor as u32));
                for (position, value, text) in texts {
                    self.tallies[position].add(&self.columns[position], value, text, response.submitted_at, words);
                }
            }
            self.cursor += 1;
        }
        self.cursor >= responses.len()
    }

    pub fn finish(mut self) -> ResponseReport {
        let descending = self.query.descending;
        self.order.sort_by(|left, right| left.0.compare(&right.0, descending).then(left.1.cmp(&right.1)));
        ResponseReport { total: self.cursor as u32, matched: self.order.into_iter().map(|(_, position)| position).collect(), questions: self.tallies.into_iter().zip(&self.columns).map(|(tally, column)| tally.summary(column)).collect() }
    }
}

/// 📊️ The whole report at once, for response counts small enough to compute inside one frame.
pub fn report(definition: &FormsDefinition, responses: &[FormsResponse], query: ReportQuery, words: &ReportWords<'_>) -> ResponseReport {
    let mut builder = ReportBuilder::new(definition, query, words);
    builder.advance(responses, words, usize::MAX);
    builder.finish()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
