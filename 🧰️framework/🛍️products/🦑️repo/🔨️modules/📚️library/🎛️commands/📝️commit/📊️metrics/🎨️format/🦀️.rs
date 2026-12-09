//! 🎨️ Metric number and line formatting: three significant digits with k, M and byte units.

use super::super::bundle_model::{Delta, METRIC};

/// 🚧️ The commit metrics block header.
pub const COMMIT_METRIC_HEADER: &str = METRIC;
/// 💯️ The emoji of the aggregate total row.
pub const COMMIT_METRIC_TOTAL_EMOJI: &str = "🔢\u{FE0F}";
const BLOC: &str = "💯\u{FE0F}";
const UP: &str = "📈\u{FE0F}";
const DOWN: &str = "📉\u{FE0F}";
const RATIO: &str = "➗\u{FE0F}";
const ADDED: &str = "➕\u{FE0F}";
const EDITED: &str = "✏\u{FE0F}";
const REMOVED: &str = "➖\u{FE0F}";
const SUM: &str = "🟰\u{FE0F}";

/// 🏷️ The two metric kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Uloc,
    Size,
}

impl Kind {
    /// 🔖️ The token that follows the header.
    pub fn token(self) -> &'static str {
        match self { Kind::Uloc => "📃uloc", Kind::Size => "💾size" }
    }
    /// 🔢️ Formats a count of this kind.
    pub fn count(self, n: f64) -> String {
        match self { Kind::Uloc => format_metric_loc_count(n), Kind::Size => format_metric_size_count(n) }
    }
}

/// 🪧️ Rounds to `digits` significant figures, keeping the sign; zero and non-finite values give zero.
pub fn round_significant(n: f64, digits: i32) -> f64 {
    if !n.is_finite() || n == 0.0 { return 0.0; }
    let sign = if n < 0.0 { -1.0 } else { 1.0 };
    let abs = n.abs();
    let exp = abs.log10().floor();
    let factor = 10f64.powf(f64::from(digits) - 1.0 - exp);
    sign * (abs * factor).round() / factor
}

fn trim_zeros(text: &str) -> String {
    if !text.contains('.') { return text.to_owned(); }
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn expand_scientific(n: f64) -> String {
    if !n.is_finite() || n == 0.0 { return "0".to_owned(); }
    let abs = n.abs();
    let sign = if n < 0.0 { "-" } else { "" };
    if (1e-6..1e21).contains(&abs) {
        let decimals = (-(abs.log10().floor()) + 2.0).clamp(0.0, 16.0) as usize;
        return format!("{sign}{}", trim_zeros(&format!("{abs:.decimals$}")));
    }
    format!("{sign}{}", trim_zeros(&format!("{abs:.20}")))
}

fn format_tiny_positive(n: f64) -> String {
    let one = round_significant(n, 1);
    if one == 0.0 { expand_scientific(10f64.powf(n.log10().floor())) } else { expand_scientific(one) }
}

fn precision3(x: f64) -> String {
    let exp = x.abs().log10().floor() as i32;
    if exp < -6 { return expand_scientific(format!("{x:.2e}").parse().unwrap_or(x)); }
    format!("{x:.*}", (2 - exp).max(0) as usize)
}

fn significant_coeff(n: f64) -> String {
    if !n.is_finite() || n == 0.0 { return "0".to_owned(); }
    let rounded = round_significant(n, 3);
    if rounded == 0.0 { return format_tiny_positive(n.abs()); }
    if rounded.fract() == 0.0 || (rounded - rounded.round()).abs() < 1e-12 { return format!("{}", rounded.round()); }
    trim_zeros(&precision3(rounded))
}

fn scaled(n: f64, units: &[(f64, &str)]) -> String {
    let v = n.abs();
    if !v.is_finite() || v <= 0.0 { return "0".to_owned(); }
    let mut rounded = round_significant(v, 3);
    if rounded == 0.0 { rounded = round_significant(v, 1); }
    if rounded == 0.0 { return format_tiny_positive(v); }
    for (limit, suffix) in units {
        if rounded >= *limit { return format!("{}{suffix}", significant_coeff(rounded / limit)); }
    }
    format!("{}{}", significant_coeff(rounded), if units.len() == 3 { "B" } else { "" })
}

/// 🔢️ Formats a count with three significant digits and k or M.
pub fn format_metric_loc_count(n: f64) -> String {
    scaled(n, &[(1e6, "M"), (1e3, "k")])
}

/// 🧮️ Formats bytes with three significant digits and B, KB, MB or GB.
pub fn format_metric_size_count(n: f64) -> String {
    scaled(n, &[(1e9, "GB"), (1e6, "MB"), (1e3, "KB")])
}

/// ➗️ Formats a fraction as a percentage with three significant digits, never zero for a positive value.
pub fn format_metric_ratio(n: f64) -> String {
    if !n.is_finite() || n <= 0.0 { return "0".to_owned(); }
    let pct = n * 100.0;
    let mut v = round_significant(pct, 3);
    if v == 0.0 { v = round_significant(pct, 1); }
    if v == 0.0 { return format_tiny_positive(pct); }
    if v >= 1.0 { return significant_coeff(v); }
    let places = if v >= 0.1 { 3 } else if v >= 0.01 { 2 } else if v >= 0.001 { 3 } else { 4 };
    let factor = 10f64.powi(places);
    let capped = (v * factor).round() / factor;
    if capped == 0.0 { significant_coeff(1.0 / factor) } else { significant_coeff(capped) }
}

/// 🏷️ The lowercase metrics slug of a language bucket.
pub fn language_slug(lang: &str) -> String {
    match lang {
        "TypeScript" => "typescript".into(),
        "JavaScript" => "javascript".into(),
        "C#" => "csharp".into(),
        "Bourne Shell" | "Bourne Again Shell" | "Shell" => "shell".into(),
        "Docker" => "docker".into(),
        _ => lang.to_lowercase().chars().filter(char::is_ascii_alphanumeric).take(24).collect(),
    }
}

/// 🐙️ One metric line input.
pub struct Body<'a> {
    pub kind: Kind,
    pub code: f64,
    pub delta: Delta,
    pub lang: Option<(&'a str, &'a str)>,
}

/// 📏️ Renders one explicit metric line and omits the empty segments.
pub fn format_metric_body(input: &Body<'_>) -> String {
    let Body { kind, code, delta, lang } = input;
    let mut line = COMMIT_METRIC_HEADER.to_owned();
    if let Some((emoji, slug)) = lang.filter(|(emoji, slug)| !emoji.is_empty() && !slug.is_empty()) {
        line.push_str(emoji);
        line.push_str(slug);
    }
    line.push_str(kind.token());
    let bloc = code.round().max(0.0);
    if bloc > 0.0 { line.push_str(&format!("{BLOC}{}", kind.count(bloc))); }
    let net = (delta.added - delta.removed) as f64;
    if net != 0.0 {
        line.push_str(&format!("{}{}", if net > 0.0 { UP } else { DOWN }, kind.count(net.abs())));
        let previous = bloc - net;
        if previous > 0.0 { line.push_str(&format!("{RATIO}{}", format_metric_ratio(net.abs() / previous))); }
    }
    if delta.added > 0 { line.push_str(&format!("{ADDED}{}", kind.count(delta.added as f64))); }
    if delta.edited > 0 { line.push_str(&format!("{EDITED}{}", kind.count(delta.edited as f64))); }
    if delta.removed > 0 { line.push_str(&format!("{REMOVED}{}", kind.count(delta.removed as f64))); }
    if delta.total() > 0 { line.push_str(&format!("{SUM}{}", kind.count(delta.total() as f64))); }
    line
}

/// 🐙️ Appends the added, edited and removed counters and their total to a line.
pub fn append_git_delta_suffix(line: &str, d: &Delta) -> String {
    let mut out = line.to_owned();
    if d.added > 0 { out.push_str(&format!("{ADDED}{}", format_metric_loc_count(d.added as f64))); }
    if d.edited > 0 { out.push_str(&format!("{EDITED}{}", format_metric_loc_count(d.edited as f64))); }
    if d.removed > 0 { out.push_str(&format!("{REMOVED}{}", format_metric_loc_count(d.removed as f64))); }
    if d.total() > 0 { out.push_str(&format!("{SUM}{}", format_metric_loc_count(d.total() as f64))); }
    out
}

/// 📊️ The inline uloc and size metric suffixes of a bundle header or day line.
pub fn format_bundle_metric_suffixes(uloc: &Delta, size: &Delta, uloc_bloc: i64, size_bloc: i64) -> String {
    format_bundle_metric_suffixes_for(uloc, size, uloc_bloc, size_bloc, None)
}

/// 📊️ The same suffixes for one language row.
pub fn format_bundle_metric_suffixes_for(uloc: &Delta, size: &Delta, uloc_bloc: i64, size_bloc: i64, lang: Option<(&str, &str)>) -> String {
    format_metric_body(&Body { kind: Kind::Uloc, code: uloc_bloc as f64, delta: *uloc, lang }) + &format_metric_body(&Body { kind: Kind::Size, code: size_bloc as f64, delta: *size, lang })
}
