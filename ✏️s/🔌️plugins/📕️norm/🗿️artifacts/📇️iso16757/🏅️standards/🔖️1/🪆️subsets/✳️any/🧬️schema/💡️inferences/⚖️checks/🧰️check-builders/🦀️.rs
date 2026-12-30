//! 🧰 Shared builders for ISO 16757 compliance checks.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, RemedyBound, SubjectRef};
use semio_s_artifact_norm_iso16757_model::{CatalogueValue, Names};
use semio_s_plugin_norm_compliance::LocalizedText;

/// 🧮️ One evaluation section of the ISO 16757 catalogue: a named run of consecutive checks and the document facets (top-level fields) it reads; the full evaluation and the incremental units both iterate the same table, so their report order cannot drift.
#[derive(Clone, Copy)]
pub struct Section {
    pub id: &'static str,
    pub reads: &'static [&'static str],
    pub run: fn(&semio_s_artifact_norm_iso16757_model::Iso16757Snapshot, &mut semio_s_plugin_norm_compliance::CheckReport),
}

/// 📖️ Every top-level field of the document, the read set of a section that takes the whole document.
pub const ALL_FACETS: &[&str] = &["catalogue", "dictionary", "geometry", "selection", "partNumberRule", "partNumberInputs", "scriptLimits", "exchangeProcess"];

pub fn clause(part: &str, section: &str) -> ClauseId {
    ClauseId::new("ISO 16757", part, section)
}

pub fn copy(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

pub fn subject(entity_id: impl Into<String>, path: impl Into<String>, en: impl Into<String>, de: impl Into<String>) -> SubjectRef {
    SubjectRef::new(entity_id, path, copy(en, de))
}

pub fn catalogue_subject() -> SubjectRef {
    subject("catalogue", "catalogue", "Catalogue", "Katalog")
}

pub fn q_dim(value: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, value)
}

/// 💬️ Entered names in quotation marks, separated by commas: they read as entries in every language.
pub fn quoted(names: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    names.into_iter().map(|name| format!("'{}'", name.as_ref())).collect::<Vec<_>>().join(", ")
}

/// 🔑️ Keys as they stand in the catalogue and have to be written there, separated by commas.
pub fn keys(names: impl IntoIterator<Item = impl AsRef<str>>) -> String {
    names.into_iter().map(|name| format!("`{}`", name.as_ref())).collect::<Vec<_>>().join(", ")
}

/// 🔤️ The text of a catalogue value as entered, decimals included; `None` for a value without one text.
pub fn value_text(value: &CatalogueValue) -> Option<String> {
    match value {
        CatalogueValue::Decimal { value } | CatalogueValue::Quantity { value, .. } => Some(value.to_string()),
        CatalogueValue::Integer { value } => Some(value.to_string()),
        CatalogueValue::Text { value } | CatalogueValue::Identifier { value } | CatalogueValue::Enumeration { value } => Some(value.clone()),
        _ => None,
    }
}

/// 🔎️ Whether `text` contains `token`, without regard to case; a number at the edge of `token` counts only as a whole number, so `dn50` is not in `dn500` and `dn2` not in `dn2.9`.
pub fn names_token(text: &str, token: &str) -> bool {
    fn number_goes_on(mut side: impl Iterator<Item = char>) -> bool {
        match side.next() {
            Some('.' | ',') => side.next().is_some_and(|c| c.is_ascii_digit()),
            next => next.is_some_and(|c| c.is_ascii_digit()),
        }
    }
    let (text, token) = (text.to_ascii_lowercase(), token.to_ascii_lowercase());
    !token.is_empty()
        && text.match_indices(token.as_str()).any(|(at, _)| {
            let cut_before = token.starts_with(|c: char| c.is_ascii_digit()) && number_goes_on(text[..at].chars().rev());
            let cut_after = token.ends_with(|c: char| c.is_ascii_digit()) && number_goes_on(text[at + token.len()..].chars());
            !cut_before && !cut_after
        })
}

/// 🎛 1-based ordinal in a controlled list (0 = not a member).
pub fn controlled_ordinal(value: &str, allowed: &[&str]) -> f64 {
    let v = value.trim();
    allowed
        .iter()
        .position(|a| a.eq_ignore_ascii_case(v))
        .map(|i| (i + 1) as f64)
        .unwrap_or(0.0)
}

/// 🔗 Resolution score: positive ordinal when `target` is known; otherwise minus distance to the nearest known id (shared-prefix metric) so unresolved edits remain observable without folding raw identifier bytes into Pass quantities.
pub fn reference_slot_score(target: &str, known: impl IntoIterator<Item = impl AsRef<str>>) -> f64 {
    let ids: Vec<String> = {
        let mut v: Vec<String> = known.into_iter().map(|s| s.as_ref().to_string()).collect();
        v.sort();
        v.dedup();
        v
    };
    if let Some(i) = ids.iter().position(|k| k == target) {
        return (i + 1) as f64;
    }
    let mut best = f64::MAX;
    for k in &ids {
        let common = target.bytes().zip(k.bytes()).take_while(|(a, b)| a == b).count();
        let dist = (target.len() + k.len()) as f64 - 2.0 * common as f64;
        if dist < best {
            best = dist;
        }
    }
    if best == f64::MAX {
        -1.0
    } else {
        -(best + 1.0)
    }
}

pub fn q_len(value: f64) -> Quantity {
    Quantity::new(QuantityKind::Length, value)
}

pub fn q_vol(value: f64) -> Quantity {
    Quantity::new(QuantityKind::Volume, value)
}

pub fn part_label(part: &str) -> String {
    format!("ISO 16757-{part}")
}

fn locales_of<'a>(names: impl Iterator<Item = &'a LocalizedText>) -> Vec<String> {
    names.filter(|name| !name.locale.trim().is_empty()).fold(Vec::new(), |mut locales, name| {
        if !locales.contains(&name.locale) {
            locales.push(name.locale.clone());
        }
        locales
    })
}

/// 🗣️ Every language the names declare, also one whose text is blank.
pub fn name_locales(names: &Names) -> Vec<String> {
    locales_of(std::iter::once(&names.preferred).chain(&names.alternatives))
}

/// 🌐️ The required languages without a name; a blank text is no name.
pub fn names_cover(names: &Names, required: &[String]) -> Vec<String> {
    let have = locales_of(std::iter::once(&names.preferred).chain(&names.alternatives).filter(|name| !name.text.trim().is_empty()));
    required.iter().filter(|l| !have.iter().any(|h| h == *l)).cloned().collect()
}

pub fn text_for_locale(names: &Names, locale: &str) -> Option<String> {
    if names.preferred.locale == locale {
        return Some(names.preferred.text.clone());
    }
    names.alternatives.iter().find(|t| t.locale == locale).map(|t| t.text.clone())
}

/// 📜️ The rows whose requirement was read in the text of its clause, by the start of their id; only these can pass.
///
/// - [ISO 16757-2:2016 §§5.3, 5.5 and 6.1](https://cdn.standards.iteh.ai/samples/62080/b0a642c4da6d44a6b634ee6ccc422d4c/ISO-16757-2-2016.pdf)
/// - [ISO 16757-4:2025 §§4.4, 4.5.2 and 6.3.2](https://www.iso.org/standard/85070.html)
/// - [ISO 16757-5:2025 §§5.3 to 5.5](https://standards.iteh.ai/catalog/standards/iso/11cac163-1770-4de9-b913-b5642ae60766/iso-16757-5-2025)
pub const READ_REQUIREMENTS: &[&str] = &[
    "iso16757.2.5.3.1.overall.",
    "iso16757.4.4.1.inherited.",
    "iso16757.4.4.2.partLink.",
    "iso16757.4.4.3.blockLink.",
    "iso16757.4.4.5.propertyKind.",
    "iso16757.4.4.5.runtimeValue.",
    "iso16757.4.6.3.2.explicitValue.",
    "iso16757.5.5.portPlacement.",
    "iso16757.5.geometry.symbolicPlane.",
    "iso16757.5.type5.elements.",
];

/// 📜️ Whether the requirement of a row was read in its clause.
pub fn requirement_read(id: &str) -> bool {
    READ_REQUIREMENTS.iter().any(|start| id.starts_with(start))
}

/// ⚖️ A row without a read requirement compares entries of the document only: consistent entries are information, contradicting ones an input error.
fn grounded(id: &str, status: CheckStatus, explanation: LocalizedCopy) -> (CheckStatus, LocalizedCopy) {
    let (status, note) = match status {
        _ if requirement_read(id) => return (status, explanation),
        CheckStatus::Pass => (CheckStatus::Info, copy("For information: no requirement of the clause is confirmed by this row.", "Zur Information: Diese Zeile bestätigt keine Anforderung des Abschnitts.")),
        CheckStatus::Fail => (CheckStatus::Fail, copy("This is an input error, not a failed requirement of the clause.", "Das ist ein Eingabefehler, keine nicht erfüllte Anforderung des Abschnitts.")),
        _ => return (status, explanation),
    };
    (status, copy(format!("{} {}", explanation.en, note.en), format!("{} {}", explanation.de, note.de)))
}

/// 🩹️ A remedy as the reader meets it: a button only where there is a value to write, plain advice without one otherwise.
pub fn offered(mut remedy: Remedy) -> Remedy {
    if remedy.bound == RemedyBound::OneOf {
        remedy.options.retain(|option| !option.trim().is_empty());
        remedy.applicable &= !remedy.options.is_empty();
    }
    if !remedy.applicable {
        remedy.bound = RemedyBound::OneOf;
        remedy.options.clear();
    }
    remedy
}

pub fn assess(
    id: impl Into<String>,
    part: &str,
    section: &str,
    subject: SubjectRef,
    title: LocalizedCopy,
    explanation: LocalizedCopy,
    status: CheckStatus,
    computed: Quantity,
    limit: Quantity,
    remedies: Vec<Remedy>,
) -> CheckResult {
    let id = id.into();
    let (status, explanation) = grounded(&id, status, explanation);
    let check = CheckResult::assess(id, part_label(part), clause(part, section), subject, title);
    let measured = if status == CheckStatus::Info { check.informative(computed) } else { check.utilization(computed, limit).status(status) };
    let mut b = measured.explanation(explanation).annex(AnnexChoice::En);
    for remedy in remedies {
        b = b.remedy(offered(remedy));
    }
    b.build()
}

/// ↔️ The width of a range, or its only bound if the other is open.
pub fn range_width(low: Option<f64>, high: Option<f64>) -> f64 {
    match (low, high) {
        (Some(low), Some(high)) => high - low,
        (bound, other) => bound.or(other).unwrap_or(0.0),
    }
}

/// ℹ️ A row that shows a value and compares it with nothing.
pub fn inform(id: impl Into<String>, part: &str, section: &str, subject: SubjectRef, title: LocalizedCopy, explanation: LocalizedCopy, value: Quantity) -> CheckResult {
    CheckResult::assess(id, part_label(part), clause(part, section), subject, title).informative(value).explanation(explanation).annex(AnnexChoice::En).build()
}

/// 📏️ A check whose `computed` value has to reach the `minimum` read in its clause; the shared limit rule decides the status.
pub fn assess_minimum(
    id: impl Into<String>,
    part: &str,
    section: &str,
    subject: SubjectRef,
    title: LocalizedCopy,
    explanation: LocalizedCopy,
    computed: Quantity,
    minimum: Quantity,
    remedies: Vec<Remedy>,
) -> CheckResult {
    let id = id.into();
    assert!(requirement_read(&id), "{id} has no read requirement");
    remedies
        .into_iter()
        .fold(CheckResult::assess(id, part_label(part), clause(part, section), subject, title).minimum(computed, minimum).explanation(explanation).annex(AnnexChoice::En), |builder, remedy| builder.remedy(remedy))
        .build()
}

pub fn pass(
    id: impl Into<String>,
    part: &str,
    section: &str,
    subject: SubjectRef,
    title: LocalizedCopy,
    explanation: LocalizedCopy,
) -> CheckResult {
    let id = id.into();
    let (status, explanation) = grounded(&id, CheckStatus::Pass, explanation);
    CheckResult::assess(id, part_label(part), clause(part, section), subject, title).evidence_only(status).explanation(explanation).annex(AnnexChoice::En).build()
}

pub fn fail(
    id: impl Into<String>,
    part: &str,
    section: &str,
    subject: SubjectRef,
    title: LocalizedCopy,
    explanation: LocalizedCopy,
    remedies: Vec<Remedy>,
) -> CheckResult {
    assess(id, part, section, subject, title, explanation, CheckStatus::Fail, q_dim(2.0), q_dim(1.0), remedies)
}

pub fn na(
    id: impl Into<String>,
    part: &str,
    section: &str,
    subject: SubjectRef,
    title: LocalizedCopy,
    reason: LocalizedCopy,
) -> CheckResult {
    CheckResult::assess(id, part_label(part), clause(part, section), subject, title)
        .not_applicable(reason)
        .annex(AnnexChoice::En)
        .build()
}

pub fn ensure_locale_on_names(names: &Names, locale: &str, placeholder: &str) -> Names {
    let mut next = names.clone();
    if text_for_locale(&next, locale).is_some() {
        return next;
    }
    next.alternatives.push(LocalizedText { locale: locale.into(), text: placeholder.into() });
    next
}

//#region 🪢️Mounts
#[path = "🕳️entries/🦀️.rs"]
pub mod entries;
#[path = "🗣️words/🦀️.rs"]
pub mod words;
#[path = "🧩️parts/🦀️.rs"]
pub mod part_libraries;
pub use semio_s_artifact_norm_iso16757_model::part_2::solid as solid_volume;
//#endregion 🪢️Mounts
