//! 📇️ Verification catalogue of EN 1997: the case input, the outcome of one verification and the registry that maps every catalogue id (PF, G, GEO, EQU, UPL, HYD, SLS, PILE, RW, SLOPE, EMB, GI, ANC, DEW) to its evaluator. See [`super`].

use super::*;
use std::collections::BTreeMap;

#[path = "🧮️factors/🦀️.rs"]
pub mod factors;
#[path = "🧱️earth-pressure/🦀️.rs"]
pub mod earth_pressure;
#[path = "🏛️foundations/🦀️.rs"]
pub mod foundations;
#[path = "📉️settlement/🦀️.rs"]
pub mod settlement;
#[path = "🪵️piles/🦀️.rs"]
pub mod piles;
#[path = "⚓️walls-and-anchors/🦀️.rs"]
pub mod walls_and_anchors;
#[path = "⛰️slopes/🦀️.rs"]
pub mod slopes;
#[path = "🔬️investigation/🦀️.rs"]
pub mod investigation;
#[path = "💧hydraulics/🦀️.rs"]
pub mod hydraulics;
#[path = "🌊️seepage/🦀️.rs"]
pub mod seepage;
#[path = "🧗️wall-sections/🦀️.rs"]
pub mod wall_sections;
#[path = "🛤️embankments/🦀️.rs"]
pub mod embankments;

/// ⚠️ Result of one evaluator: its outcomes or the typed refusal that says which inputs are insufficient and why.
pub type R = Result<Vec<Outcome>, Refusal>;

/// 🧾 Inputs of one catalogue verification in SI units (N, Pa, m, N·m, degrees); keys are the snake names listed in [`Entry::inputs`].
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub annex: AnnexChoice,
    pub num: BTreeMap<String, f64>,
    pub text: BTreeMap<String, String>,
}

impl Case {
    pub fn new(id: &str, annex: AnnexChoice) -> Self {
        Self { id: id.into(), annex, num: BTreeMap::new(), text: BTreeMap::new() }
    }
    pub fn with_n(mut self, key: &str, value: f64) -> Self {
        self.num.insert(key.into(), value);
        self
    }
    pub fn with_s(mut self, key: &str, value: &str) -> Self {
        self.text.insert(key.into(), value.into());
        self
    }
    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        self.num.get(key).copied().ok_or_else(|| Refusal::missing(key))
    }
    pub fn opt(&self, key: &str) -> Option<f64> {
        self.num.get(key).copied()
    }
    /// 🔤️ The entered text; an absent one is asked for by name.
    pub fn s(&self, key: &str) -> Result<&str, Refusal> {
        self.text.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }
    /// 🔀️ The entered choice, one of `admissible`.
    pub fn choice(&self, key: &str, admissible: &[&str]) -> Result<&str, Refusal> {
        let value = self.s(key)?;
        gate(admissible.contains(&value), || Refusal::not_offered(key, value))?;
        Ok(value)
    }
    /// 🧩️ The inputs of one additional check: without any of them the check is left out, the first one entered asks for the others.
    pub fn group<const N: usize>(&self, keys: [&str; N]) -> Result<Option<[f64; N]>, Refusal> {
        if keys.iter().all(|key| self.opt(key).is_none()) {
            return Ok(None);
        }
        let mut values = [0.0; N];
        for (value, key) in values.iter_mut().zip(keys) {
            *value = self.n(key)?;
        }
        Ok(Some(values))
    }
    /// ⚖️ The companion of an action (its lever arm, its area): asked for while the action is not zero.
    pub fn beside(&self, action: f64, key: &str) -> Result<f64, Refusal> {
        if action == 0.0 { Ok(0.0) } else { self.n(key) }
    }
    pub fn de(&self) -> bool {
        self.annex == AnnexChoice::De
    }
    pub fn gamma_w(&self) -> Result<f64, Refusal> {
        self.positive("gamma_w")
    }
    pub fn factors(&self) -> Result<AnnexParams, Refusal> {
        Ok(resolve_params(parse_design_approach(self.s("approach")?), self.annex, self.s("situation")?))
    }
    pub fn upl(&self) -> Result<UplParams, Refusal> {
        Ok(resolve_upl_params(self.annex, self.s("situation")?))
    }
    pub fn positive(&self, key: &str) -> Result<f64, Refusal> {
        let value = self.n(key)?;
        gate(value.is_finite(), || Refusal::not_finite(key))?;
        gate(value > 0.0, || Refusal::out_of_range(key, (std::ops::Bound::Excluded(0.0), std::ops::Bound::Unbounded)))?;
        Ok(value)
    }
    /// 🔢️ A count of the calculation model within `range`; the range is our model's, not the standard's. That it is a whole number is a rule of the input vocabulary.
    pub fn count(&self, key: &str, range: (u32, u32)) -> Result<usize, Refusal> {
        let value = self.n(key)?;
        let range = f64::from(range.0)..=f64::from(range.1);
        gate(range.contains(&value), || Refusal::out_of_range(key, range.clone()))?;
        Ok(value as usize)
    }
    /// 📏️ The entered members of a numbered series up to the last one; a gap is asked for by name, so no later member is dropped.
    pub fn series(&self, prefix: &str) -> Result<Vec<f64>, Refusal> {
        let last = self.num.keys().filter_map(|key| key.strip_prefix(prefix)?.parse::<u32>().ok()).max().unwrap_or(0);
        (1..=last).map(|i| self.n(&format!("{prefix}{i}"))).collect()
    }
}

/// 💧️ Unit weight of water [N/m³] that the checks of the entities state for the annex: 10 kN/m³ in Germany, 9.81 kN/m³ elsewhere.
pub fn water_unit_weight(annex: AnnexChoice) -> f64 {
    if annex == AnnexChoice::De { 10_000.0 } else { 9_810.0 }
}

/// 🔢️ Longest numbered input series of a case.
pub const SERIES_LENGTH: u32 = 64;

/// 🔖️ The number of the registry row `ndp.en1997.<key>`, the same in both annexes; the read is logged, so a check built right after a drain cites it.
pub fn registered(key: &str) -> f64 {
    semio_s_plugin_norm_compliance::ndp_common(&format!("ndp.en1997.{key}"))
}

/// 🔖️ [`registered`] without a trace in the log, with the ids to cite: for a number on which only one outcome of an entry rests.
pub fn cited(key: &str) -> (f64, Vec<&'static str>) {
    semio_s_plugin_norm_compliance::record_ndp_reads(|| registered(key))
}

/// 🎚 How an outcome is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Limit,
    Info,
}

/// 🧩️ A value a check of the document uses in place of an entry that is empty or has no field, in the words of the row.
#[derive(Clone, Debug)]
pub struct StandIn {
    /// 📝️ What is not entered, the value used and its source; empty for a gap of the method.
    pub note: LocalizedCopy,
    /// 🕳️ Why a kept limit proves nothing with this value, a favourable one or one without a source; `None` for a cautious or cited value.
    pub open: Option<LocalizedCopy>,
    /// 🧭️ The document field to enter with its label; `None` when the document has no field for it.
    pub entry: Option<(String, LocalizedCopy)>,
}

/// 📝️ The words of `values` for a row whose limit is `kept` or not, each sentence once.
pub fn stand_in_words(values: &[StandIn], kept: bool) -> LocalizedCopy {
    let sentences = |of: fn(&LocalizedCopy) -> &str| {
        let mut out: Vec<&str> = Vec::new();
        for sentence in values.iter().map(|value| of(&value.note)).chain(values.iter().filter(|_| kept).filter_map(|value| value.open.as_ref()).map(of)) {
            if !sentence.is_empty() && !out.contains(&sentence) {
                out.push(sentence);
            }
        }
        out.join(" ")
    };
    loc(&sentences(|copy| &copy.en), &sentences(|copy| &copy.de))
}

/// 📐 One quantity comparison or derived value of a verification; values are SI (Pa, N, m, N·m).
#[derive(Clone, Debug)]
pub struct Outcome {
    pub key: String,
    pub en: String,
    pub de: String,
    pub kind: QuantityKind,
    pub demand: f64,
    pub capacity: f64,
    pub mode: Mode,
    pub steps: LocalizedCopy,
    /// 🕳️ Why an entry this comparison rests on cannot be checked against the document; a kept limit is then an unverified basis.
    pub unchecked: Option<LocalizedCopy>,
    /// 🧩️ The values this outcome rests on in place of entries.
    pub stand_ins: Vec<StandIn>,
    /// 🔖️ Registry rows only this outcome rests on, beside those the whole entry reads.
    pub rows: Vec<&'static str>,
}

impl Outcome {
    pub fn limit(kind: QuantityKind, key: &str, en: &str, de: &str, demand: f64, capacity: f64) -> Self {
        let steps = loc(&format!("{en}: demand {} vs resistance {}", f(demand), f(capacity)), &format!("{de}: Beanspruchung {} gegen Widerstand {}", semio_s_plugin_norm_compliance::german_number(f(demand)), semio_s_plugin_norm_compliance::german_number(f(capacity))));
        Self { key: key.into(), en: en.into(), de: de.into(), kind, demand, capacity, mode: Mode::Limit, steps, unchecked: None, stand_ins: Vec::new(), rows: Vec::new() }
    }
    pub fn info(kind: QuantityKind, key: &str, en: &str, de: &str, value: f64) -> Self {
        let steps = loc(&format!("{en} = {}", f(value)), &format!("{de} = {}", semio_s_plugin_norm_compliance::german_number(f(value))));
        Self { key: key.into(), en: en.into(), de: de.into(), kind, demand: 0.0, capacity: value, mode: Mode::Info, steps, unchecked: None, stand_ins: Vec::new(), rows: Vec::new() }
    }
    pub fn force(key: &str, en: &str, de: &str, demand: f64, capacity: f64) -> Self {
        Self::limit(QuantityKind::Force, key, en, de, demand, capacity)
    }
    pub fn moment(key: &str, en: &str, de: &str, demand: f64, capacity: f64) -> Self {
        Self::limit(QuantityKind::Moment, key, en, de, demand, capacity)
    }
    pub fn pressure(key: &str, en: &str, de: &str, demand: f64, capacity: f64) -> Self {
        Self::limit(QuantityKind::Pressure, key, en, de, demand, capacity)
    }
    pub fn length(key: &str, en: &str, de: &str, demand: f64, capacity: f64) -> Self {
        Self::limit(QuantityKind::Length, key, en, de, demand, capacity)
    }
    pub fn ratio(key: &str, en: &str, de: &str, demand: f64, capacity: f64) -> Self {
        Self::limit(QuantityKind::Dimensionless, key, en, de, demand, capacity)
    }
    pub fn number(key: &str, en: &str, de: &str, value: f64) -> Self {
        Self::info(QuantityKind::Dimensionless, key, en, de, value)
    }
    pub fn newton(key: &str, en: &str, de: &str, value: f64) -> Self {
        Self::info(QuantityKind::Force, key, en, de, value)
    }
    pub fn pascal(key: &str, en: &str, de: &str, value: f64) -> Self {
        Self::info(QuantityKind::Pressure, key, en, de, value)
    }
    pub fn metre(key: &str, en: &str, de: &str, value: f64) -> Self {
        Self::info(QuantityKind::Length, key, en, de, value)
    }
    pub fn newton_metre(key: &str, en: &str, de: &str, value: f64) -> Self {
        Self::info(QuantityKind::Moment, key, en, de, value)
    }
    /// 🕳️ A comparison whose limit has no source or stands only in this program: kept, it stays open with `reason` (a clause after "because" and "weil"); exceeded, it fails.
    pub fn unsourced(self, reason_en: &str, reason_de: &str) -> Self {
        Self { unchecked: Some(kept_but_open(reason_en, reason_de)), ..self }
    }
    /// 🔖️ Cites registry rows on this outcome alone.
    pub fn resting_on(mut self, rows: &[&'static str]) -> Self {
        self.rows.extend_from_slice(rows);
        self
    }
    pub fn utilization(&self) -> f64 {
        if self.mode == Mode::Info {
            0.0
        } else if !self.demand.is_finite() || !self.capacity.is_finite() {
            1.0e6
        } else if self.capacity <= f64::EPSILON {
            if self.demand <= f64::EPSILON { 0.0 } else { 1.0e6 }
        } else {
            (self.demand / self.capacity).min(1.0e6)
        }
    }
    pub fn value(&self) -> f64 {
        if self.mode == Mode::Info { self.capacity } else { self.utilization() }
    }
}

/// 🕳️ The one wording of a kept limit that proves nothing; the reason is a clause after "because" and "weil".
pub fn kept_but_open(reason_en: &str, reason_de: &str) -> LocalizedCopy {
    loc(&format!("The limit is kept, but not verified, because {reason_en}."), &format!("Die Grenze ist eingehalten, aber nicht nachgewiesen, weil {reason_de}."))
}

/// 🗂 One registry row: catalogue id, clause, titles, documented input keys and evaluator.
pub struct Entry {
    pub id: &'static str,
    pub part: &'static str,
    pub clause: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub inputs: &'static [&'static str],
    pub eval: fn(&Case) -> R,
}

/// 🗄 Every catalogue entry of this artifact.
pub fn registry() -> Vec<&'static Entry> {
    let mut all: Vec<&'static Entry> = Vec::new();
    for group in [factors::ENTRIES, earth_pressure::ENTRIES, foundations::ENTRIES, settlement::ENTRIES, piles::ENTRIES, walls_and_anchors::ENTRIES, slopes::ENTRIES, investigation::ENTRIES, hydraulics::ENTRIES, seepage::ENTRIES, wall_sections::ENTRIES, embankments::ENTRIES] {
        all.extend(group.iter());
    }
    all
}

/// 🔎 Entry by catalogue id such as `PILE-01`.
pub fn entry(id: &str) -> Option<&'static Entry> {
    registry().into_iter().find(|e| e.id == id)
}

fn subject(case: &Case) -> SubjectRef {
    SubjectRef::new(&case.id, format!("catalogue[id={}]", case.id), loc(&case.id, &case.id))
}

/// 🧾 Raw outcomes of one top-level catalogue evaluation: registry reads logged earlier on this thread belong to other checks and are dropped, so the citations of the outcomes never depend on the evaluation order.
pub fn evaluate_standalone(entry_id: &str, case: &Case) -> R {
    let _ = semio_s_plugin_norm_compliance::drain_ndp_reads();
    evaluate_outcomes(entry_id, case)
}

fn unknown_entry(entry_id: &str) -> Refusal {
    Refusal::new("catalogue.unknown-entry", &[], format!("The check {entry_id} does not exist"), format!("Den Nachweis {entry_id} gibt es nicht"))
}

/// 🧾 Raw outcomes of one catalogue entry, or the refusal when inputs are missing or the id is unknown.
pub fn evaluate_outcomes(entry_id: &str, case: &Case) -> R {
    (entry(entry_id).ok_or_else(|| unknown_entry(entry_id))?.eval)(case)
}

/// 🧮 Evaluate one design case against its catalogue entry; a refusal yields a single open result with a remedy on every input it names.
pub fn evaluate_case(entry_id: &str, case: &Case) -> Vec<CheckResult> {
    results_of(entry_id, case, evaluate_standalone(entry_id, case), Some(&case.id))
}

/// 🧮 Converts the raw outcomes of one catalogue entry (possibly extended by the caller with derived comparisons) into check results; a refused input leaves the verification unverified, so it counts in the overall verdict. A caller whose document shows that the effect is absent reports that itself. The values come from an entity of the document, so a refusal advises on its row and not on the inputs of a design case.
pub fn outcomes_to_results(entry_id: &str, case: &Case, outcomes: R) -> Vec<CheckResult> {
    results_of(entry_id, case, outcomes, None)
}

fn results_of(entry_id: &str, case: &Case, outcomes: R, case_id: Option<&str>) -> Vec<CheckResult> {
    let Some(e) = entry(entry_id) else {
        return vec![CheckResult::assess(format!("en1997.{entry_id}.unknown"), "EN 1997", ClauseId::new("EN 1997", "0", "0"), subject(case), loc("Unknown catalogue entry", "Unbekannter Katalogeintrag"))
            .annex(case.annex)
            .evidence_only(CheckStatus::UnverifiedBasis)
            .explanation(loc(&format!("No catalogue entry {entry_id}."), &format!("Kein Katalogeintrag {entry_id}.")))
            .remedy(Remedy::advisory(subject(case), loc("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen.")))
            .build()];
    };
    let base = |key: &str, en: &str, de: &str| {
        let (part, section) = if matches!(e.id, "GEO-F01" | "GEO-F02" | "GEO-F03") && matches!(key, "eccentricity_b" | "eccentricity_l") { ("EN 1997-1", "6.5.4") } else { (e.part, e.clause) };
        CheckResult::assess(format!("en1997.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), part, ClauseId::new(part, section.split('.').next().unwrap_or(section), section), subject(case), loc(en, de)).annex(case.annex)
    };
    let read = semio_s_plugin_norm_compliance::drain_ndp_reads();
    match outcomes {
        Err(refusal) => {
            let refused = refusal.copy::<En1997Cases>(e.id);
            let check = match case_id {
                Some(_) => base("input", e.en, e.de),
                None => base("input", e.en, e.de).remedy(Remedy::advisory(subject(case), loc(&format!("Enter or correct the input: {}", refused.en), &format!("Eingabe ergänzen oder berichtigen: {}", refused.de)))),
            };
            vec![refusal.row::<En1997Cases>(check, e.id, case_id)]
        }
        Ok(outcomes) => outcomes
            .into_iter()
            .map(|o| {
                let title_en = format!("{} – {}", e.en, o.en);
                let title_de = format!("{} – {}", e.de, o.de);
                let mut builder = base(&o.key, &title_en, &title_de).explanation(o.steps.clone());
                if matches!(e.id, "GEO-F01" | "GEO-F02" | "GEO-F03") && matches!(o.key.as_str(), "eccentricity_b" | "eccentricity_l") {
                    use foundations::eccentricity::{open_evidence, open_evidence_text, precaution_review, PrecautionReview};
                    let [reference, assessment, conclusion] = ["precaution_reference", "precaution_assessment", "precaution_conclusion"].map(|key| case.s(key).unwrap_or_default());
                    let dimension = case.opt(if o.key == "eccentricity_b" { "b" } else { "l" }).unwrap_or(0.0);
                    let review = precaution_review(o.demand, dimension, reference, assessment, conclusion);
                    let status = match review { PrecautionReview::Adequate | PrecautionReview::WithinThird => CheckStatus::Pass, PrecautionReview::Unverified => CheckStatus::UnverifiedBasis, PrecautionReview::Inadequate => CheckStatus::Fail };
                    let (finding, open) = (review.finding(), open_evidence(review, reference, assessment, conclusion));
                    let entries = open_evidence_text(&open);
                    builder = builder.utilization(Quantity::new(o.kind, o.demand), Quantity::new(o.kind, o.capacity)).status(status).explanation(loc(
                        &format!("{}. {} Reference: {reference}; assessment: {assessment}.{}", o.steps.en, finding.en, entries.en),
                        &format!("{}. {} Nachweis: {reference}; Beurteilung: {assessment}.{}", o.steps.de, finding.de, entries.de),
                    ));
                    for (key, _, copy) in open {
                        builder = builder.remedy(Remedy::advisory(SubjectRef::new(&case.id, format!("catalogue[id={}].{key}", case.id), loc(&case.id, &case.id)), copy));
                    }
                    if review == PrecautionReview::Inadequate {
                        builder = builder.remedy(Remedy::at_most(subject(case), Quantity::new(o.kind, o.demand), Quantity::new(o.kind, o.capacity), loc("Provide and assess adequate special precautions or reduce eccentricity.", "Geeignete besondere Maßnahmen nachweisen und beurteilen oder die Ausmitte verringern.")));
                    }
                    let rows: &[&str] = if review == PrecautionReview::Adequate { &[] } else { &o.rows };
                    return builder.ndps(rows).build();
                }
                if o.mode == Mode::Limit && (o.demand.is_nan() || o.demand < 0.0) {
                    return builder
                        .evidence_only(CheckStatus::UnverifiedBasis)
                        .explanation(loc(
                            &format!("Not verified: the action side of this check comes out as {}, below 0 or undefined, so its ratio proves nothing.", f(o.demand)),
                            &format!("Nicht nachgewiesen: Die Einwirkungsseite dieses Nachweises ergibt {}, also unter 0 oder unbestimmt, daher beweist das Verhältnis nichts.", semio_s_plugin_norm_compliance::german_number(f(o.demand))),
                        ))
                        .remedy(Remedy::advisory(subject(case), loc("Check the signs and sizes of the inputs of this check.", "Vorzeichen und Größe der Eingaben dieses Nachweises prüfen.")))
                        .ndps(&read)
                        .ndps(&o.rows)
                        .build()
                        .citing(&[]);
                }
                if o.mode == Mode::Limit {
                    builder = builder.utilization(Quantity::new(o.kind, o.demand), Quantity::new(o.kind, o.capacity));
                    if o.utilization() > 1.0 {
                        builder = builder.remedy(Remedy::at_most(
                            subject(case),
                            Quantity::new(o.kind, o.demand),
                            Quantity::new(o.kind, o.capacity),
                            loc("Reduce the action effect or raise the resistance of this verification.", "Einwirkung verringern oder Widerstand dieses Nachweises erhöhen."),
                        ));
                    }
                } else {
                    builder = builder.informative(Quantity::new(o.kind, o.capacity));
                }
                let kept = o.mode == Mode::Info || semio_s_plugin_norm_compliance::within_limit(o.utilization());
                let unchecked = o.unchecked.as_ref().filter(|_| o.mode == Mode::Limit && kept);
                if unchecked.is_some() || kept && o.stand_ins.iter().any(|value| value.open.is_some()) {
                    builder = builder.status(CheckStatus::UnverifiedBasis);
                }
                if unchecked.is_some() || !o.stand_ins.is_empty() {
                    let (note, words) = (unchecked.cloned().unwrap_or_else(|| loc("", "")), stand_in_words(&o.stand_ins, kept));
                    builder = builder.explanation(loc(format!("{}. {} {}", o.steps.en, note.en, words.en).replace("  ", " ").trim_end(), format!("{}. {} {}", o.steps.de, note.de, words.de).replace("  ", " ").trim_end()));
                }
                for (path, label) in o.stand_ins.iter().filter_map(|value| value.entry.as_ref()) {
                    builder = builder.remedy(Remedy::advisory(SubjectRef::new(&case.id, path.clone(), loc(&case.id, &case.id)), loc(&format!("Enter: {}.", label.en), &format!("Eingeben: {}.", label.de))));
                }
                builder.ndps(&read).ndps(&o.rows).build().citing(&[])
            })
            .collect(),
    }
}

pub fn rad(deg: f64) -> f64 {
    deg.to_radians()
}

pub fn f(x: f64) -> String {
    if x.abs() >= 1.0e6 || (x != 0.0 && x.abs() < 0.01) { format!("{x:.4e}") } else { format!("{x:.4}") }
}

/// 🚧️ Goes on while `ok` holds, else refuses; the refusal is only written when it is needed.
pub fn gate(ok: bool, refusal: impl FnOnce() -> Refusal) -> Result<(), Refusal> {
    if ok { Ok(()) } else { Err(refusal()) }
}

/// 📚️ The refusal of number series that must hold at least `least` `things` with a value in each of the series `keys`.
pub fn too_few(least: usize, keys: &[&str], (en, de): (&str, &str)) -> Refusal {
    Refusal::new("series.lengths", keys, format!("Enter at least {least} {en}, each with both values: {{label}}"), format!("Mindestens {least} {de} angeben, jeweils mit beiden Werten: {{label}}"))
}

pub use semio_s_artifact_norm_en1997_checks_case_inputs as case_inputs;

#[path = "🗂️cases/🦀️.rs"]
mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "🧪️tests/🗣️german-reasons/🦀️.rs"]
mod german_reasons;

#[cfg(test)]
#[path = "🧪️tests/📚️demo-document/🦀️.rs"]
mod demo_document;
