//! 🧮️ The commit metric summary: per-language rows from repository counts and git deltas, summed, ordered and rendered.

use super::super::bundle_model::Delta;
use super::super::git::Git;
use super::super::texts::{refuse, Outcome};
use super::deltas::{accumulate_range_size, accumulate_range_uloc, accumulate_staged_size, accumulate_staged_uloc, LangDeltas};
use super::format::{format_metric_body, language_slug, Body, Kind, COMMIT_METRIC_TOTAL_EMOJI};
use super::path_rules::language_emoji;
use super::scan::{scan_tracked, ByLanguage, MetricsRunner, Progress};

/// 🌐️ One language row: repository count plus git deltas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LangMetrics {
    pub lang: String,
    pub emoji: String,
    pub code: i64,
    pub edited: i64,
    pub added: i64,
    pub removed: i64,
}

impl LangMetrics {
    fn delta(&self) -> Delta {
        Delta { added: self.added, removed: self.removed, edited: self.edited }
    }
    fn active(&self) -> bool {
        self.code > 0 || self.edited > 0 || self.added > 0 || self.removed > 0
    }
}

/// 📦️ Uloc and size rows of one commit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CommitMetrics {
    pub uloc: Vec<LangMetrics>,
    pub size: Vec<LangMetrics>,
}

/// 📂️ Lines of the tracked paths under prefixes.
pub fn count_loc_under_prefixes(git: &Git, prefixes: &[String], progress: Option<&Progress>) -> Outcome<i64> {
    Ok(scan_tracked(git, prefixes, progress)?.uloc_total())
}

/// 🔢️ Bytes of the tracked paths under prefixes.
pub fn count_bytes_under_prefixes(git: &Git, prefixes: &[String], progress: Option<&Progress>) -> Outcome<i64> {
    Ok(scan_tracked(git, prefixes, progress)?.size_total())
}

fn locale_order(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| b.cmp(a))
}

fn sorted_languages(code: &ByLanguage, deltas: &[&str]) -> Vec<String> {
    let mut langs: Vec<String> = code.iter().filter(|(_, n)| **n > 0).map(|(lang, _)| lang.clone()).collect();
    for lang in deltas { if !langs.iter().any(|l| l == lang) { langs.push((*lang).to_owned()); } }
    langs.sort_by(|a, b| code.get(b).unwrap_or(&0).cmp(code.get(a).unwrap_or(&0)).then_with(|| locale_order(a, b)));
    langs
}

fn build_rows(code: &ByLanguage, deltas: &LangDeltas) -> Vec<LangMetrics> {
    let names: Vec<&str> = deltas.keys().map(String::as_str).collect();
    sorted_languages(code, &names)
        .into_iter()
        .filter_map(|lang| {
            let d = deltas.get(&lang).copied().unwrap_or_default();
            let n = code.get(&lang).copied().unwrap_or(0);
            (n != 0 || d.total() != 0).then(|| LangMetrics { emoji: language_emoji(&lang).to_owned(), lang, code: n, edited: d.edited, added: d.added, removed: d.removed })
        })
        .collect()
}

/// 📊️ Metrics of the staged changes.
pub fn build_commit_metrics(git: &Git, runner: &dyn MetricsRunner) -> Outcome<CommitMetrics> {
    let (uloc_deltas, size_deltas) = (accumulate_staged_uloc(git)?, accumulate_staged_size(git));
    Ok(CommitMetrics { uloc: build_rows(&runner.uloc_by_language(git)?, &uloc_deltas), size: build_rows(&runner.size_by_language(git)?, &size_deltas) })
}

/// 🐙️ Metrics of a revision range.
pub fn build_commit_metrics_for_range(git: &Git, base: &str, head: &str, prefixes: Option<&[String]>, runner: &dyn MetricsRunner) -> Outcome<CommitMetrics> {
    let (uloc_deltas, size_deltas) = (accumulate_range_uloc(git, base, head, prefixes)?, accumulate_range_size(git, base, head, prefixes));
    Ok(CommitMetrics { uloc: build_rows(&runner.uloc_by_language(git)?, &uloc_deltas), size: build_rows(&runner.size_by_language(git)?, &size_deltas) })
}

/// ➕️ Sums rows into one total row.
pub fn sum_lang_metrics(rows: &[LangMetrics]) -> LangMetrics {
    rows.iter().fold(LangMetrics { lang: "Total".into(), emoji: COMMIT_METRIC_TOTAL_EMOJI.into(), code: 0, edited: 0, added: 0, removed: 0 }, |mut total, row| {
        total.code += row.code;
        total.edited += row.edited;
        total.added += row.added;
        total.removed += row.removed;
        total
    })
}

/// 🌐️ Formats one language row of a kind.
pub fn format_commit_metric_line(kind: Kind, row: &LangMetrics) -> String {
    let slug = language_slug(&row.lang);
    format_metric_body(&Body { kind, code: row.code as f64, delta: row.delta(), lang: Some((&row.emoji, &slug)) })
}

/// 🖌️ Renders the totals per kind, then the uloc and size pair of each language.
pub fn format_commit_metrics_lines(bundle: &CommitMetrics) -> Vec<String> {
    let CommitMetrics { uloc, size } = bundle;
    if uloc.is_empty() && size.is_empty() { return Vec::new(); }
    let mut lines = Vec::new();
    for (kind, rows) in [(Kind::Uloc, uloc), (Kind::Size, size)] {
        let total = sum_lang_metrics(rows);
        if total.active() { lines.push(format_metric_body(&Body { kind, code: total.code as f64, delta: total.delta(), lang: None })); }
    }
    let code: ByLanguage = uloc.iter().map(|row| (row.lang.clone(), row.code)).collect();
    let names: Vec<&str> = uloc.iter().map(|row| row.lang.as_str()).collect();
    let langs = sorted_languages(&code, &names);
    for lang in &langs {
        if let Some(row) = uloc.iter().find(|row| &row.lang == lang).filter(|row| row.active()) { lines.push(format_commit_metric_line(Kind::Uloc, row)); }
        if let Some(row) = size.iter().find(|row| &row.lang == lang).filter(|row| row.active()) { lines.push(format_commit_metric_line(Kind::Size, row)); }
    }
    for row in size.iter().filter(|row| !langs.contains(&row.lang) && row.active()) { lines.push(format_commit_metric_line(Kind::Size, row)); }
    lines
}

/// ✅️ Whether two sums match on added, edited and removed.
pub fn delta_sums_equal(a: &Delta, b: &Delta) -> bool {
    a == b
}

/// 🚫️ The per-language sums must equal the footer total of the kind.
pub fn validate_lang_metrics_delta_sum(rows: &[LangMetrics], kind: Kind) -> Outcome<()> {
    if rows.is_empty() { return Ok(()); }
    let total = sum_lang_metrics(rows);
    let sum = rows.iter().fold(Delta::default(), |sum, row| sum.plus(&row.delta()));
    if delta_sums_equal(&sum, &total.delta()) { return Ok(()); }
    Err(refuse("failed", "metrics.per-language-deltas-do-not", &[("kindToken", kind.token().to_owned()), ("added", sum.added.to_string()), ("edited", sum.edited.to_string()), ("removed", sum.removed.to_string()), ("sum", sum.total().to_string()), ("footerAdded", total.added.to_string()), ("footerEdited", total.edited.to_string()), ("footerRemoved", total.removed.to_string()), ("footerSum", total.delta().total().to_string())]))
}

/// ⚖️ The per-language sums of uloc and size.
pub fn validate_commit_metrics_delta_sum(bundle: &CommitMetrics) -> Outcome<()> {
    validate_lang_metrics_delta_sum(&bundle.uloc, Kind::Uloc)?;
    validate_lang_metrics_delta_sum(&bundle.size, Kind::Size)
}

impl LangMetrics {
    /// ➕️ The row's delta.
    pub fn as_delta(&self) -> Delta {
        self.delta()
    }
}
