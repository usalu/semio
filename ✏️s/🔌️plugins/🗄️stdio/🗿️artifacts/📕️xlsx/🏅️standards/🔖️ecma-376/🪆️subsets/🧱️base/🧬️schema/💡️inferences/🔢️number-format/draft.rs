//! ✍️ Locale-aware spreadsheet cell draft parsing and presentation.

use super::{format_xlsx_number, render_xlsx_cell_presentation, xlsx_decimal_separator, SharedStringSource, XlsxCellNumberFormat};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_ui_locale::Locale;

/// 🔢️ Parses one typed number: only the locale's decimal separator is a decimal mark, so `1,5` is 1.5 in German and plain text in English, while the other locale's separator never silently regroups digits.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_xlsx_number(text: &str, locale: Option<Locale>) -> Option<f64> {
    let separator = xlsx_decimal_separator(locale);
    let finite = |text: &str| text.parse::<f64>().ok().filter(|number| number.is_finite());
    if separator == '.' { return finite(text); }
    if text.contains('.') { return None; }
    let Some((whole, fraction)) = text.split_once(separator) else { return finite(text); };
    if fraction.contains(separator) { return None; }
    finite(&format!("{whole}.{fraction}"))
}

/// 🔤️ Spells literal text so that [`parse_xlsx_cell_value`] reads it back as the same text: text the parser would take for a number, boolean, formula, empty draft or apostrophe literal keeps a leading apostrophe.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn spell_xlsx_text(text: &str, locale: Option<Locale>) -> String {
    if xlsx_text_needs_quote(text, locale) { format!("'{text}") } else { text.to_owned() }
}

fn xlsx_text_needs_quote(text: &str, locale: Option<Locale>) -> bool {
    !matches!(classify_cell_draft(text, locale), CellDraft::Text(literal) if literal.len() == text.len())
}

/// 🔎 Renders a cell draft using the workbook's validated shared-string indices.
/// Missing indices display as `"#<index>"`. Formulas display their editable `=expr`.
/// Numbers use the requested locale, with `None` selecting the canonical decimal spelling.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn render_xlsx_cell_value(value: &XlsxCellValue, shared_strings: &(impl SharedStringSource + ?Sized), locale: Option<Locale>) -> String {
    match value {
        XlsxCellValue::Number(n) => format_xlsx_number(*n, locale),
        XlsxCellValue::SharedString(index) => shared_strings.text(*index).map_or_else(|| format!("#{index}"), |text| spell_xlsx_text(&text, locale)),
        XlsxCellValue::InlineString(text) => spell_xlsx_text(text, locale),
        XlsxCellValue::IsoDate(text) => text.clone(),
        XlsxCellValue::Boolean(flag) => flag.to_string(),
        XlsxCellValue::Error(error) => error.clone(),
        XlsxCellValue::Formula { expr, .. } => format!("={expr}"),
        XlsxCellValue::Empty => String::new(),
    }
}

/// 📊️ Builds the editable and idle fields together, reading a shared literal once.
pub fn render_xlsx_cell_fields(
    value: &XlsxCellValue,
    shared_strings: &(impl SharedStringSource + ?Sized),
    format: Option<&XlsxCellNumberFormat>,
    locale: Locale,
) -> (String, Option<String>) {
    use std::borrow::Cow;
    let locale = Some(locale);
    let literal = match value {
        XlsxCellValue::SharedString(index) => Some(shared_strings.text(*index).unwrap_or_else(|| Cow::Owned(format!("#{index}")))),
        XlsxCellValue::InlineString(text) => Some(Cow::Borrowed(text.as_str())),
        _ => None,
    };
    if let Some(text) = literal {
        return if xlsx_text_needs_quote(&text, locale) {
            (format!("'{text}"), Some(text.into_owned()))
        } else {
            (text.into_owned(), None)
        };
    }
    let draft = render_xlsx_cell_value(value, shared_strings, locale);
    let idle = render_xlsx_cell_presentation(value, shared_strings, format, locale).filter(|text| text != &draft);
    (draft, idle)
}

/// ✍️ Parses one spreadsheet cell draft without losing its common value kind. Empty text clears the
/// cell, `=expression` creates a formula, an apostrophe forces literal text, exact booleans retain
/// their type, and only finite complete numbers in the locale's notation become numeric cells
/// (stored canonically, whatever the locale). Shared-string indexing and a formula cache remain
/// available through Details because neither has an unambiguous text spelling.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_xlsx_cell_value(text: &str, locale: Option<Locale>) -> XlsxCellValue {
    match classify_cell_draft(text, locale) {
        CellDraft::Empty => XlsxCellValue::Empty,
        CellDraft::Text(text) => XlsxCellValue::InlineString(text.to_owned()),
        CellDraft::Formula(expr) => XlsxCellValue::Formula { expr: expr.to_owned(), cached: None },
        CellDraft::Boolean(flag) => XlsxCellValue::Boolean(flag),
        CellDraft::Number(number) => XlsxCellValue::Number(number),
    }
}

enum CellDraft<'a> { Empty, Text(&'a str), Formula(&'a str), Boolean(bool), Number(f64) }

fn classify_cell_draft(text: &str, locale: Option<Locale>) -> CellDraft<'_> {
    if text.is_empty() { return CellDraft::Empty; }
    if let Some(literal) = text.strip_prefix('\'') { return CellDraft::Text(literal); }
    if let Some(expr) = text.strip_prefix('=') { return CellDraft::Formula(expr); }
    if let Some(flag) = parse_xlsx_boolean(text, locale) { return CellDraft::Boolean(flag); }
    parse_xlsx_number(text, locale).map_or(CellDraft::Text(text), CellDraft::Number)
}

/// 🔘️ Reads a boolean literal the way Excel does: `TRUE`/`FALSE` in any letter case in every locale, plus the German `WAHR`/`FALSCH` when the input language is German.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_xlsx_boolean(text: &str, locale: Option<Locale>) -> Option<bool> {
    let (truthy, falsy) = match locale { Some(Locale::De) => (Some("WAHR"), Some("FALSCH")), Some(Locale::En) | None => (None, None) };
    let spelled = |word: &str, local: Option<&str>| text.eq_ignore_ascii_case(word) || local.is_some_and(|local| text.eq_ignore_ascii_case(local));
    match () {
        _ if spelled("true", truthy) => Some(true),
        _ if spelled("false", falsy) => Some(false),
        _ => None,
    }
}

/// 🌐️ Rewrites one typed cell draft into the canonical invariant spelling the edit command carries, because the bounded native reducer has no session locale: a number in the input language's notation becomes its invariant number text, and text that only the invariant notation would read as a number stays literal text behind an apostrophe, so `1,5` is 1.5 in German, `1.5` is text in German and `1,5` is text in English whatever path reduces the command.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_canonical_cell_text(text: &str, locale: &str) -> String {
    let Some(locale) = Locale::parse(locale) else {
        return text.to_string();
    };
    match classify_cell_draft(text, Some(locale)) {
        CellDraft::Number(number) => format_xlsx_number(number, None),
        CellDraft::Boolean(flag) => if flag { "TRUE" } else { "FALSE" }.to_owned(),
        CellDraft::Text(literal) if literal.len() == text.len() && parse_xlsx_number(text, None).is_some() => format!("'{text}"),
        _ => text.to_string(),
    }
}

