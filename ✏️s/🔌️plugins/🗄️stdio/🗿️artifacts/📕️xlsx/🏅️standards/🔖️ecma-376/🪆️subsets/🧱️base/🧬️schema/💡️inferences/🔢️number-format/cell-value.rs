//! ✍️ XLSX cell draft spelling and formatted presentation.
use super::{Locale,XlsxCellNumberFormat,display::format_presented_number};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxCellValue;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::formula::{formula_editor_expression,formula_from_german,formula_to_german,workbook_storage_formula};

/// 🔢️ The decimal separator a session locale types and reads; `None` is the canonical invariant OOXML spelling used by agents and stored values.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn xlsx_decimal_separator(locale: Option<Locale>) -> char {
    match locale {
        Some(Locale::De) => ',',
        Some(Locale::En) | None => '.',
    }
}

/// 🔢️ Displays one number with the locale's decimal separator; the stored canonical value is never touched.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn format_xlsx_number(number: f64, locale: Option<Locale>) -> String {
    format!("{number}").replace('.', &xlsx_decimal_separator(locale).to_string())
}

/// 🔢️ Parses one typed number: only the locale's decimal separator is a decimal mark, so `1,5` is 1.5 in German and plain text in English, while the other locale's separator never silently regroups digits.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(crate) fn parse_xlsx_number(text: &str, locale: Option<Locale>) -> Option<f64> {
    let separator = xlsx_decimal_separator(locale);
    let foreign = if separator == '.' { ',' } else { '.' };
    if text.contains(foreign) || text.matches(separator).count() > 1 {
        return None;
    }
    let canonical = text.replace(separator, ".");
    canonical.parse::<f64>().ok().filter(|number| number.is_finite())
}

/// 🔤️ Spells literal text so that [`parse_xlsx_cell_value`] reads it back as the same text: text the parser would take for a number, boolean, formula, empty draft or apostrophe literal keeps a leading apostrophe.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn spell_xlsx_text(text: &str, locale: Option<Locale>) -> String {
    match parse_xlsx_cell_value(text, locale) {
        XlsxCellValue::InlineString(literal) if literal == text => text.to_string(),
        _ => format!("'{text}"),
    }
}

/// 🔎 Renders one cell value to display text. `SharedString` resolves against this document's own
/// `workbook.shared_strings` (the typed semantic view's own index-keyed table — never `opc`'s raw
/// XML, see the snapshot module's own doc comment on why the two must stay distinct); an
/// out-of-range index degrades to `"#<index>"` rather than panicking. `Formula` shows its editable
/// `=expr`; its optional computed cache remains separately editable in Details. Numbers use the
/// locale's decimal separator (`None` is the canonical invariant spelling).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn render_xlsx_cell_value(value: &XlsxCellValue, shared_strings: &[String], locale: Option<Locale>) -> String {
    match value {
        XlsxCellValue::Number(n) => format_xlsx_number(*n, locale),
        XlsxCellValue::SharedString(index) => shared_strings.get(*index).map_or_else(|| format!("#{index}"), |text| spell_xlsx_text(text, locale)),
        XlsxCellValue::InlineString(text) => spell_xlsx_text(text, locale),
        XlsxCellValue::IsoDate(text) => text.clone(),
        XlsxCellValue::Boolean(flag) => flag.to_string(),
        XlsxCellValue::Error(error) => error.clone(),
        XlsxCellValue::Formula { expr, .. } => {
            let editor = formula_editor_expression(expr);
            let text = if locale == Some(Locale::De) { formula_to_german(&editor).unwrap_or_else(|| editor.to_string()) } else { editor.into_owned() };
            format!("={text}")
        }
        XlsxCellValue::Empty => String::new(),
    }
}

/// 🖼️ Renders the worksheet value or cached formula result as it appears outside the editor.
pub fn render_xlsx_cell_presentation(value: &XlsxCellValue, shared_strings: &[String], format: Option<&XlsxCellNumberFormat>, locale: Option<Locale>) -> Option<String> {
    let value = match value {
        XlsxCellValue::Formula { cached, .. } => cached.as_deref()?,
        value => value,
    };
    Some(match value {
        XlsxCellValue::Number(number) => format.zip(locale)
            .and_then(|(format, locale)| format_presented_number(*number, format, locale))
            .unwrap_or_else(|| format_xlsx_number(*number, locale)),
        XlsxCellValue::SharedString(index) => shared_strings.get(*index).cloned().unwrap_or_else(|| format!("#{index}")),
        XlsxCellValue::InlineString(text) | XlsxCellValue::Error(text) => text.clone(),
        XlsxCellValue::IsoDate(text) => format.zip(locale).and_then(|(format, locale)| {
            use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::iso_date::{parse_xlsx_iso_date, XlsxIsoEpoch};
            let epoch = match format.date_system? { super::XlsxDateSystem::Calendar1900 => XlsxIsoEpoch::Calendar1900, super::XlsxDateSystem::Calendar1904 => XlsxIsoEpoch::Calendar1904 };
            parse_xlsx_iso_date(text).ok().and_then(|value| format_presented_number(value.serial(epoch), format, locale))
        }).unwrap_or_else(|| text.clone()),
        XlsxCellValue::Boolean(flag) => if *flag { "TRUE" } else { "FALSE" }.into(),
        XlsxCellValue::Empty => String::new(),
        XlsxCellValue::Formula { .. } => return None,
    })
}

/// ✍️ Parses one spreadsheet cell draft without losing its common value kind. Empty text clears the
/// cell, `=expression` creates a formula, an apostrophe forces literal text, exact booleans retain
/// their type, and only finite complete numbers in the locale's notation become numeric cells
/// (stored canonically, whatever the locale). Shared-string indexing and a formula cache remain
/// available through Details because neither has an unambiguous text spelling.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn parse_xlsx_cell_value(text: &str, locale: Option<Locale>) -> XlsxCellValue {
    if text.is_empty() {
        return XlsxCellValue::Empty;
    }
    if let Some(literal) = text.strip_prefix("'") {
        return XlsxCellValue::InlineString(literal.to_string());
    }
    if let Some(expr) = text.strip_prefix('=') {
        let canonical = if locale == Some(Locale::De) { formula_from_german(expr).unwrap_or_else(|| expr.to_string()) } else { expr.to_string() };
        return XlsxCellValue::Formula { expr: workbook_storage_formula(&canonical).into_owned(), cached: None };
    }
    if let Some(flag) = parse_xlsx_boolean(text, locale) {
        return XlsxCellValue::Boolean(flag);
    }
    match parse_xlsx_number(text, locale) {
        Some(number) => XlsxCellValue::Number(number),
        None => XlsxCellValue::InlineString(text.to_string()),
    }
}

/// 🔘️ Reads a boolean literal the way Excel does: `TRUE`/`FALSE` in any letter case in every locale, plus the German `WAHR`/`FALSCH` when the input language is German.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn parse_xlsx_boolean(text: &str, locale: Option<Locale>) -> Option<bool> {
    let (truthy, falsy) = if locale == Some(Locale::De) { ("WAHR", "FALSCH") } else { ("TRUE", "FALSE") };
    match () {
        _ if text.eq_ignore_ascii_case("true") || text.eq_ignore_ascii_case(truthy) => Some(true),
        _ if text.eq_ignore_ascii_case("false") || text.eq_ignore_ascii_case(falsy) => Some(false),
        _ => None,
    }
}

/// 🌐️ Rewrites one typed cell draft into the canonical invariant spelling the edit command carries, because the bounded native reducer has no session locale: a number in the input language's notation becomes its invariant number text, and text that only the invariant notation would read as a number stays literal text behind an apostrophe, so `1,5` is 1.5 in German, `1.5` is text in German and `1,5` is text in English whatever path reduces the command.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn xlsx_canonical_cell_text(text: &str, locale: &str) -> String {
    let Some(locale) = Locale::parse(locale) else {
        return text.to_string();
    };
    match parse_xlsx_cell_value(text, Some(locale)) {
        XlsxCellValue::Number(number) => format_xlsx_number(number, None),
        XlsxCellValue::Boolean(flag) => if flag { "TRUE" } else { "FALSE" }.to_string(),
        XlsxCellValue::Formula { expr, .. } => format!("={expr}"),
        XlsxCellValue::InlineString(literal) if literal == text && parse_xlsx_number(text, None).is_some() => format!("'{text}"),
        _ => text.to_string(),
    }
}

