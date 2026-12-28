//! 📊️ Readable answers, column layout, timestamps and incrementally computed statistics over stored responses.

#[path = "🪈️piping/🦀️.rs"]
pub mod piping;
#[path = "💯️scoring/🦀️.rs"]
pub mod scoring;

use super::FormsResponse;
use crate::schema::definition::FormsDefinition;
use semio_framework_value::{DslValue, Number};
use crate::standards::v1::subsets::any::schema::value::{number_order, number_text};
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
    let questions: Vec<_> = definition.steps.iter().flat_map(|step| &step.blocks).collect();
    let labels = questions.iter().any(|question| question.label.contains("{{")).then(|| {
        let mut labels = HashMap::with_capacity(questions.len());
        for question in &questions { labels.entry(question.id.as_str()).or_insert(question.label.as_str()); }
        labels
    });
    questions.iter().copied().filter(|question| !matches!(question.kind.as_str(), "note" | "image")).map(|question| ReportColumn { label: labels.as_ref().map_or_else(|| question.label.clone(), |labels| piping::preview_indexed(&question.label, labels)), ..question_column(question) }).collect()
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
#[value(rename_all = "camelCase")]
pub struct NumberSummary {
    pub average: f64,
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub min_text: String,
    pub max_text: String,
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
    numbers: Vec<Number>,
    latest: Vec<(u64, String)>,
    months: std::collections::BTreeMap<String, u32>,
    day_first: bool,
}

fn rounded(value: f64) -> f64 {
    if value.abs() > f64::MAX / 100.0 { value } else { (value * 100.0 + 0.5).floor() / 100.0 }
}

fn number_label(value: f64, precise: bool) -> String {
    let shown = if precise { value } else { rounded(value) };
    if shown.abs() >= 1e21 || (precise && shown != 0.0 && shown.abs() < 0.01) { format!("{shown:e}") }
    else { number_text(&DslValue::Number(semio_framework_value::Number::Float(shown))).unwrap_or_default() }
}

fn integer(number: Number) -> Option<i128> {
    match number { Number::Int(value) => Some(i128::from(value)), Number::UInt(value) => Some(i128::from(value)), Number::Float(value) if value.is_finite() && value.fract() == 0.0 && value >= i64::MIN as f64 && value <= 18_446_744_073_709_551_616.0 => Some(value as i128), Number::Float(_) => None }
}

fn wide(number: Number) -> bool {
    !matches!(number, Number::Float(_)) && integer(number).is_some_and(|value| value.abs() > 9_007_199_254_740_991)
}

fn exact_label(number: Number) -> String {
    match number {
        Number::Float(value) => number_label(value, true),
        _ => number_text(&DslValue::Number(number)).unwrap_or_default(),
    }
}

fn eighths(value: i128) -> String {
    let magnitude = value.abs();
    let sign = if value < 0 { "-" } else { "" };
    if magnitude % 8 == 0 { return format!("{sign}{}", magnitude / 8); }
    format!("{sign}{}.{:03}", magnitude / 8, magnitude % 8 * 125).trim_end_matches('0').to_string()
}

fn wide_histogram(sorted: &[Number]) -> Option<Vec<ReportBar>> {
    if !sorted.iter().copied().any(wide) { return None; }
    let mut groups: Vec<(Number, u32)> = Vec::new();
    for &number in sorted {
        if groups.last().is_some_and(|(last, _)| number_order(*last, number).is_eq()) { groups.last_mut().unwrap().1 += 1; }
        else { groups.push((number, 1)); }
        if groups.len() > HISTOGRAM_BINS { break; }
    }
    if groups.len() <= HISTOGRAM_BINS { return Some(groups.into_iter().map(|(value, count)| ReportBar { label: exact_label(value), count }).collect()); }
    if !sorted.iter().all(|value| integer(*value).is_some()) { return None; }
    let low = integer(sorted[0]).unwrap();
    let high = integer(*sorted.last().unwrap()).unwrap();
    let range = high - low;
    let mut counts = [0u32; HISTOGRAM_BINS];
    for &value in sorted { counts[(((integer(value).unwrap() - low) * HISTOGRAM_BINS as i128 / range) as usize).min(HISTOGRAM_BINS - 1)] += 1; }
    Some(counts.iter().enumerate().map(|(bin, count)| ReportBar { label: format!("{} – {}", eighths(low * 8 + range * bin as i128), eighths(low * 8 + range * (bin + 1) as i128)), count: *count }).collect())
}

/// 📶️ One bar per distinct number while there are few, else equal-width intervals; `sorted` is ascending.
fn histogram(sorted: &[f64]) -> Vec<ReportBar> {
    let (Some(&low), Some(&high)) = (sorted.first(), sorted.last()) else { return Vec::new() };
    let mut distinct = sorted.to_vec();
    distinct.dedup();
    if distinct.len() <= HISTOGRAM_BINS {
        let precise = distinct.windows(2).any(|pair| number_label(pair[0], false) == number_label(pair[1], false));
        return distinct.iter().map(|value| ReportBar { label: number_label(*value, precise), count: sorted.iter().filter(|number| *number == value).count() as u32 }).collect();
    }
    let scale = if (high - low).is_finite() { 1.0 } else { 2.0 };
    let start = low / scale;
    let width = (high / scale - start) / HISTOGRAM_BINS as f64;
    let mut counts = [0u32; HISTOGRAM_BINS];
    for value in sorted {
        counts[(((value / scale - start) / width) as usize).min(HISTOGRAM_BINS - 1)] += 1;
    }
    let boundary = |bin: usize| if bin == 0 { low } else if bin == HISTOGRAM_BINS { high } else if scale == 1.0 { low + width * bin as f64 } else { (start + width * bin as f64) * scale };
    let boundaries: Vec<f64> = (0..=HISTOGRAM_BINS).map(boundary).collect();
    let precise = boundaries.windows(2).any(|pair| number_label(pair[0], false) == number_label(pair[1], false));
    counts.iter().enumerate().map(|(bin, count)| ReportBar { label: format!("{} – {}", number_label(boundaries[bin], precise), number_label(boundaries[bin + 1], precise)), count: *count }).collect()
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
                (low..=high.min(low.saturating_add(BAR_LIMIT as i64 - 1))).map(|value| value.to_string()).collect()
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
            if let DslValue::Number(number) = value { self.numbers.push(*number); }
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
        self.numbers.sort_by(|left, right| number_order(*left, *right));
        let projected: Vec<f64> = self.numbers.iter().map(Number::as_f64).collect();
        let has_wide = self.numbers.iter().copied().any(wide);
        let number = (!self.numbers.is_empty()).then(|| {
            let count = self.numbers.len();
            let sum = projected.iter().sum::<f64>();
            let scale = projected[0].abs().max(projected[count - 1].abs());
            let (low, high) = (projected[(count - 1) / 2], projected[count / 2]);
            let mut scaled_mean = 0.0;
            if !sum.is_finite() {
                for i in 0..count / 2 { scaled_mean += (projected[i] / scale + projected[count - 1 - i] / scale) / count as f64; }
                if count % 2 != 0 { scaled_mean += high / scale / count as f64; }
            }
            NumberSummary { average: if sum.is_finite() { sum / count as f64 } else { scaled_mean.clamp(-1.0, 1.0) * scale }, median: if (low + high).is_finite() { (low + high) / 2.0 } else { low / 2.0 + high / 2.0 }, min: projected[0], max: projected[count - 1], min_text: if has_wide && projected[0].abs() > 9_007_199_254_740_991.0 { exact_label(self.numbers[0]) } else { String::new() }, max_text: if has_wide && projected[count - 1].abs() > 9_007_199_254_740_991.0 { exact_label(self.numbers[count - 1]) } else { String::new() } }
        });
        if matches!(column.kind.as_str(), "number" | "slider") {
            self.bars = wide_histogram(&self.numbers).unwrap_or_else(|| histogram(&projected));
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
    Timestamp(u64),
    Number(Number),
    Text(String),
}

impl SortKey {
    fn compare(&self, other: &Self, descending: bool) -> std::cmp::Ordering {
        use std::cmp::Ordering;
        let ordered = match (self, other) {
            (Self::Missing, Self::Missing) => return Ordering::Equal,
            (Self::Missing, _) => return Ordering::Greater,
            (_, Self::Missing) => return Ordering::Less,
            (Self::Timestamp(left), Self::Timestamp(right)) => left.cmp(right),
            (Self::Timestamp(_), _) => Ordering::Less,
            (_, Self::Timestamp(_)) => Ordering::Greater,
            (Self::Number(left), Self::Number(right)) => number_order(*left, *right),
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
                    SortKey::Timestamp(response.submitted_at)
                } else {
                    texts.iter().find(|(position, _, text)| self.columns[*position].id == self.query.sort && !text.is_empty()).map_or(SortKey::Missing, |(_, value, text)| match value { DslValue::Number(number) => SortKey::Number(*number), DslValue::String(raw) if matches!(self.columns[self.index[&self.query.sort]].kind.as_str(), "date" | "dateTime") => SortKey::Text(raw.clone()), _ => SortKey::Text(text.to_lowercase()) })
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
        self.order.sort_unstable_by(|left, right| left.0.compare(&right.0, descending).then(left.1.cmp(&right.1)));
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
