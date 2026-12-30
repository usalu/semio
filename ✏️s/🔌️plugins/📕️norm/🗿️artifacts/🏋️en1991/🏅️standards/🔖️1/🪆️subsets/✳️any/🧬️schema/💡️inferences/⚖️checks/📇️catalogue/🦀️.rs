//! 📇️ Verification catalogue of EN 1991: the case input, the outcome of one verification and the registry that maps every catalogue id E11.01 … E4.xx to its evaluator.

use super::*;
use semio_s_plugin_norm_compliance::{design_case::CaseCatalogue, german_number, Refusal};
use std::collections::BTreeMap;
use std::ops::{Bound, RangeBounds};

#[path = "🧱️gravity/🦀️.rs"]
mod gravity;
#[path = "🔥️fire/🦀️.rs"]
mod fire;
#[path = "❄️snow/🦀️.rs"]
mod snow;
#[path = "🌬️wind/🦀️.rs"]
mod wind;
#[path = "🌡️actions/🦀️.rs"]
mod actions;
#[path = "🌉️structures/🦀️.rs"]
mod structures;

/// ⚠️ Result of one evaluator: its outcomes or the refusal that names the inputs which are missing or outside the normative domain.
pub type R = Result<Vec<Outcome>, Refusal>;

/// 🧾 Inputs of one catalogue verification in SI units (m, Pa, N, kg, s) with temperatures in °C, angles in degrees and times as named in [`Entry::inputs`].
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub annex: AnnexChoice,
    pub num: BTreeMap<String, f64>,
    pub text: BTreeMap<String, String>,
    pub vec: BTreeMap<String, Vec<f64>>,
    pub subject: Option<(String, String, LocalizedCopy)>,
}

impl Case {
    pub fn new(id: &str, annex: AnnexChoice) -> Self { Self { id: id.into(), annex, num: BTreeMap::new(), text: BTreeMap::new(), vec: BTreeMap::new(), subject: None } }
    /// 🔗️ Bind the case to a document entity so its results resolve in the document.
    pub fn bound(mut self, entity: &str, path: &str, label: LocalizedCopy) -> Self { self.subject = Some((entity.into(), path.into(), label)); self }
    pub fn with_n(mut self, key: &str, value: f64) -> Self { self.num.insert(key.into(), value); self }
    pub fn with_s(mut self, key: &str, value: &str) -> Self { self.text.insert(key.into(), value.into()); self }
    pub fn with_v(mut self, key: &str, value: &[f64]) -> Self { self.vec.insert(key.into(), value.to_vec()); self }
    pub fn n(&self, key: &str) -> Result<f64, Refusal> { self.num.get(key).copied().ok_or_else(|| Refusal::missing(key)) }
    pub fn opt(&self, key: &str) -> Option<f64> { self.num.get(key).copied() }
    pub fn s(&self, key: &str) -> Result<&str, Refusal> { self.text.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key)) }
    pub fn v(&self, key: &str) -> Result<&[f64], Refusal> { self.vec.get(key).map(Vec::as_slice).ok_or_else(|| Refusal::missing(key)) }
    /// 🧩️ Inputs of an additional check: `None` while none of them is entered; the first one entered asks for the others.
    pub fn together<const N: usize>(&self, keys: [&str; N]) -> Result<Option<[f64; N]>, Refusal> {
        if !keys.iter().any(|key| self.num.contains_key(*key)) { return Ok(None); }
        let mut values = [0.0; N];
        for (value, key) in values.iter_mut().zip(keys) { *value = self.n(key)?; }
        Ok(Some(values))
    }
    /// 🔘️ Yes (1) or no (0); a missing answer is asked for, never read as no.
    pub fn yes(&self, key: &str) -> Result<bool, Refusal> {
        let value = self.n(key)?;
        if value == 0.0 || value == 1.0 { Ok(value == 1.0) } else { Err(Refusal::yes_no(key)) }
    }
    pub fn de(&self) -> bool { self.annex == AnnexChoice::De }
    /// 🔢 Whole number from 0 to 255, such as a zone, class or category; a fraction or a number outside is refused, never rounded.
    pub fn whole(&self, key: &str) -> Result<u8, Refusal> {
        if self.finite(key)?.fract() != 0.0 { return Err(Refusal::whole_number(key)); }
        self.within(key, 0.0..=f64::from(u8::MAX)).map(|value| value as u8)
    }
    /// ♾️ Input that is a number, rejected when infinite or not a number.
    pub fn finite(&self, key: &str) -> Result<f64, Refusal> { let v = self.n(key)?; if v.is_finite() { Ok(v) } else { Err(Refusal::not_finite(key)) } }
    /// 📏 Input inside `range`; the refusal states the limits that decided.
    pub fn within(&self, key: &str, range: impl RangeBounds<f64>) -> Result<f64, Refusal> {
        let value = self.finite(key)?;
        if range.contains(&value) { Ok(value) } else { Err(Refusal::out_of_range(key, range)) }
    }
    /// 📏 Positive input, rejected when non-positive or not finite.
    pub fn pos(&self, key: &str) -> Result<f64, Refusal> { self.within(key, (Bound::Excluded(0.0), Bound::Unbounded)) }
    /// 📏 Input of zero or more, rejected when negative or not finite.
    pub fn non_negative(&self, key: &str) -> Result<f64, Refusal> { self.within(key, 0.0..) }
}

/// ♾️ Refusal of a result that leaves the range of numbers although every input is one: names the inputs it was calculated from.
fn overflow(keys: &[&str]) -> Refusal {
    Refusal::new("input.result-not-finite", keys, "The result is not a finite number; check whether these values are too large or too small: {label}", "Das Ergebnis ist keine endliche Zahl; prüfen, ob diese Werte zu groß oder zu klein sind: {label}")
}

/// 🎚️ Whether an outcome is information, a hard limit, a warning-only limit or a limit of the calculation model, which leaves the row open on either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode { Info, Limit, Warn, Model }

#[path = "🗣️words/🦀️.rs"]
mod words;
pub use words::{case_word, form_word, stored_names, FORM_WORDS};

/// 🔟 A formula both languages share, in German: the point of a decimal number becomes a comma; a number written onto a letter (`E4.02`) or with several points (`6.3.1.2`) is a name and stays. A clause with a single point needs its own German text.
fn commas(text: &str) -> String {
    let signs: Vec<char> = text.chars().collect();
    let digit = |at: usize| signs.get(at).is_some_and(char::is_ascii_digit);
    let decimal = |at: usize| {
        let start = (0..at).rev().take_while(|&i| digit(i)).last();
        let end = (at + 1..signs.len()).find(|&i| !digit(i)).unwrap_or(signs.len());
        digit(at + 1) && start.is_some_and(|start| start == 0 || !(signs[start - 1].is_alphabetic() || matches!(signs[start - 1], '.' | '_'))) && !(signs.get(end) == Some(&'.') && digit(end + 1))
    };
    signs.iter().enumerate().map(|(at, &sign)| if sign == '.' && decimal(at) { ',' } else { sign }).collect()
}

/// 🧾 One computed quantity of a verification, with its capacity when the clause defines a limit.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub key: String,
    pub en: String,
    pub de: String,
    pub kind: QuantityKind,
    pub value: f64,
    pub capacity: f64,
    pub mode: Mode,
    pub steps: String,
    pub steps_de: String,
    pub basis: Vec<&'static str>,
}

impl Outcome {
    fn make(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, capacity: f64, mode: Mode) -> Self { Self { key: key.into(), en: en.into(), de: de.into(), kind, value, capacity, mode, steps: String::new(), steps_de: String::new(), basis: Vec::new() } }
    /// ℹ️ Informative result without a limit.
    pub fn info(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64) -> Self { Self::make(key, en, de, kind, value, 0.0, Mode::Info) }
    /// 🧱 Result that must not exceed its capacity.
    pub fn limit(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, capacity: f64) -> Self { Self::make(key, en, de, kind, value, capacity, Mode::Limit) }
    /// ⚠️ Result whose exceedance of the capacity is only a warning (validity range).
    pub fn warn(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, capacity: f64) -> Self { Self::make(key, en, de, kind, value, capacity, Mode::Warn) }
    /// 🚧 Result against the range of the calculation model: never a verdict on the structure.
    pub fn model(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, capacity: f64) -> Self { Self::make(key, en, de, kind, value, capacity, Mode::Model) }
    /// 📝 Attach the calculation steps; German reads the same formula with the decimal comma of [`commas`].
    pub fn steps(mut self, text: impl Into<String>) -> Self { self.steps = text.into(); self.steps_de = commas(&self.steps); self }
    /// 📝 German calculation steps; call after [`Self::steps`], which sets both languages for language-neutral formulas.
    pub fn steps_de(mut self, text: impl Into<String>) -> Self { self.steps_de = text.into(); self }
    /// 🔖 Attach the ids of the unverified normative values used.
    pub fn basis(mut self, ids: &[&'static str]) -> Self { self.basis = ids.to_vec(); self }
    /// 📊 Utilisation value/capacity, 0 for information.
    pub fn utilization(&self) -> f64 {
        if self.mode == Mode::Info { 0.0 } else if self.capacity.abs() < f64::EPSILON { if self.value.abs() < f64::EPSILON { 0.0 } else { 1.0e6 } } else { self.value / self.capacity }
    }
}

/// 🗂️ One registry row: catalogue id, standard, clause, titles, documented input keys and evaluator.
pub struct Entry {
    pub id: &'static str,
    pub standard: &'static str,
    pub clause: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub inputs: &'static [&'static str],
    pub eval: fn(&Case) -> R,
}

/// 🗄️ Every catalogue entry implemented by this artifact.
pub fn registry() -> Vec<&'static Entry> {
    let mut all: Vec<&'static Entry> = Vec::new();
    for group in [gravity::ENTRIES, fire::ENTRIES, snow::ENTRIES, wind::ENTRIES, actions::ENTRIES, structures::ENTRIES] { all.extend(group.iter()); }
    all
}

/// 🔎 Entry by catalogue id such as `E14.05`.
pub fn entry(id: &str) -> Option<&'static Entry> { registry().into_iter().find(|e| e.id == id) }

fn subject(case: &Case, leaf: &str) -> SubjectRef {
    match &case.subject {
        Some((entity, path, label)) => SubjectRef::new(entity, path, label.clone()),
        None => SubjectRef::new(&case.id, format!("catalogue[id={}].{leaf}", case.id), copy(&case.id, &case.id)),
    }
}

/// 🧾 Raw outcomes of one catalogue entry; `Err` carries the refusal when inputs are missing, outside the domain or the id is unknown.
pub fn evaluate_outcomes(entry_id: &str, case: &Case) -> R { (entry(entry_id).ok_or_else(|| Refusal::new("catalogue.unknown-entry", &[], "The design check {value} does not exist", "Den Nachweis {value} gibt es nicht").with_value(entry_id))?.eval)(case) }

/// 🧮 Evaluate one case against its catalogue entry; a refusal yields a single open result that names the inputs, or a not-applicable one when the National Annex rules the method out.
pub fn evaluate_case(entry_id: &str, case: &Case) -> Vec<CheckResult> {
    let Some(e) = entry(entry_id) else {
        return vec![CheckResult::assess(format!("en1991.{entry_id}.unknown"), "EN 1991", ClauseId::new("EN 1991", "§0", "0"), subject(case, "id"), copy("Unknown catalogue entry", "Unbekannter Katalogeintrag")).annex(case.annex).evidence_only(CheckStatus::UnverifiedBasis).explanation(copy(&format!("No catalogue entry {entry_id}."), &format!("Kein Katalogeintrag {entry_id}."))).remedy(Remedy::advisory(subject(case, "id"), copy("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen."))).build()];
    };
    let id_base = e.id.to_ascii_lowercase();
    let base = |key: &str, en: &str, de: &str| CheckResult::assess(format!("en1991.{id_base}.{key}.{}", case.id), e.standard, ClauseId::new(e.standard, &format!("§{}", e.clause), e.clause), subject(case, "inputs"), copy(en, de)).annex(case.annex);
    let (evaluated, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (e.eval)(case));
    match evaluated {
        Err(refusal) => vec![refusal.row::<En1991Cases>(base("input", e.en, e.de).ndps(&read), e.id, Some(&case.id))],
        Ok(outcomes) => outcomes
            .into_iter()
            .map(|o| {
                let b = base(&o.key, &format!("{} – {}", e.en, o.en), &format!("{} – {}", e.de, o.de))
                    .explanation(copy(&o.steps, &o.steps_de))
                    .ndps(&o.basis)
                    .ndps(&read);
                match o.mode {
                    Mode::Info => value_row(b, Quantity::new(o.kind, o.value), case.annex, &[&o.basis[..], &read[..]].concat()).build(),
                    Mode::Model => {
                        let b = b.informative(Quantity::new(o.kind, o.value)).status(CheckStatus::UnverifiedBasis);
                        if o.utilization() > 1.0 { b.remedy(Remedy::one_of(subject(case, "inputs"), e.inputs.iter().map(|s| s.to_string()).collect(), copy("The calculation model does not apply: correct the listed inputs or use another model.", "Das Rechenmodell gilt nicht: die genannten Eingaben berichtigen oder ein anderes Modell verwenden."))).build() } else { b.build() }
                    }
                    Mode::Warn | Mode::Limit if o.value < 0.0 || (o.capacity < 0.0 && o.value <= 0.0) => b.informative(Quantity::new(o.kind, o.value)).status(CheckStatus::UnverifiedBasis).explanation(super::negative_demand(&copy(&o.steps, &o.steps_de))).build(),
                    Mode::Warn | Mode::Limit => {
                        let b = b.utilization(Quantity::new(o.kind, o.value), Quantity::new(o.kind, o.capacity));
                        let b = if o.mode == Mode::Warn { b.status(CheckStatus::Pass).warn_above(1.0) } else { b };
                        if o.utilization() > 1.0 { b.remedy(Remedy::one_of(subject(case, "inputs"), e.inputs.iter().map(|s| s.to_string()).collect(), copy("Revise the listed inputs.", "Die genannten Eingaben überarbeiten."))).build() } else { b.build() }
                    }
                }
            })
            .collect(),
    }
}

pub use semio_s_artifact_norm_en1991_checks_case_inputs as case_inputs;

#[path = "🗂️cases/🦀️.rs"]
mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "🧪️tests/🗣️german-reasons/🦀️.rs"]
mod german_reasons;
