//! 📇️ Verification catalogue of EN 1996: the case input, the outcome of one verification and the registry that maps every catalogue id M-nn to its evaluator. See [`semio_s_artifact_norm_en1996_masonry`].

extern crate semio_s_plugin_norm_mechanics as mechanics;

use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, DesignSituation, LocalizedCopy, Quantity, QuantityKind, Refusal, Remedy, SubjectRef};
use semio_s_artifact_norm_en1996_model::{BarKind, ChaseKind, ConcentratedAction, ExposureClass, FrostClass, TieKind, WallBar, WallTie, MasonryClass, MasonryWall, MortarClass, MortarType, UnitGroup, UnitMaterial, WallLoadCase, WallType};
use semio_s_artifact_norm_en1996_masonry_formulas::*;
use semio_s_artifact_norm_en1996_masonry_tables::*;
use std::collections::BTreeMap;

#[path = "🧪️materials/🦀️.rs"]
mod materials;
#[path = "🧱️vertical-load/🦀️.rs"]
mod vertical_load;
#[path = "🪵️shear-and-lateral/🦀️.rs"]
mod shear_and_lateral;
#[path = "🪢️reinforced-special-and-ties/🦀️.rs"]
mod reinforced_special_and_ties;
#[path = "🌦️serviceability-simplified-and-fire/🦀️.rs"]
mod serviceability_simplified_and_fire;
pub use semio_s_artifact_norm_en1996_masonry_tables::numerical_models;
#[path = "🥞️diaphragm/🦀️.rs"]
mod diaphragm;
pub use diaphragm::*;
#[path = "🧮️document-cases/🦀️.rs"]
mod document_cases;
pub use document_cases::{bracing_case, bracing_walls};
pub use document_cases::{document_case_results, document_cases};
pub use shear_and_lateral::{bracing_distribution, Bracing, WALL_LENGTH_KEYS};
pub use reinforced_special_and_ties::{joint_spacing_limit_m, ROW_KEYS};
pub use serviceability_simplified_and_fire::bed_joint_range_m;

/// 🧱️ The largest wall thickness [m] a remedy proposes.
pub const MOST_THICKNESS_M: f64 = 3.0;

/// 🧮️ For vectors that must be equally long and not empty: the number, counted from 1, of the first missing element and the keys that lack it.
fn first_gap<'a>(vectors: &[(&'a str, &[f64])]) -> Option<(usize, Vec<&'a str>)> {
    let longest = vectors.iter().map(|(_, values)| values.len()).max().unwrap_or(0).max(1);
    let shortest = vectors.iter().map(|(_, values)| values.len()).min()?;
    (shortest < longest).then(|| (shortest + 1, vectors.iter().filter(|(_, values)| values.len() == shortest).map(|(key, _)| *key).collect()))
}

/// ⚠️ Result of one evaluator: its outcomes or the reason why the inputs are insufficient.
pub type R = Result<Vec<Outcome>, Refusal>;

/// 🧾 Inputs of one catalogue verification in SI units (m, Pa, N, N·m); keys are the snake names listed in [`Entry::inputs`].
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub annex: AnnexChoice,
    pub num: BTreeMap<String, f64>,
    pub text: BTreeMap<String, String>,
    pub vec: BTreeMap<String, Vec<f64>>,
    pub subject: Option<(String, String, LocalizedCopy)>,
    pub paths: BTreeMap<String, String>,
    pub advisory: bool,
    pub reads: Vec<&'static str>,
    pub gap: Option<Gap>,
    pub awaits: Option<Gap>,
}

/// 🕳️ Why a case of the document has nothing to evaluate.
#[derive(Clone, Debug)]
pub struct Gap {
    pub reason: LocalizedCopy,
    pub kind: GapKind,
}

/// 🚦️ What a gap means: the effect is absent, a mandatory input is missing, or an entry of 0 may be meant or forgotten; the last two name the document path and the remedy.
#[derive(Clone, Debug)]
pub enum GapKind {
    Absent,
    Missing(String, LocalizedCopy),
    Open(String, LocalizedCopy),
}

impl Case {
    pub fn new(id: &str, annex: AnnexChoice) -> Self {
        Self { id: id.into(), annex, num: BTreeMap::new(), text: BTreeMap::new(), vec: BTreeMap::new(), subject: None, paths: BTreeMap::new(), advisory: false, reads: Vec::new(), gap: None, awaits: None }
    }
    /// 🔗️ Bind the case to a document entity: subject entity, subject path and label, so results resolve in the document.
    pub fn bound(mut self, entity: &str, path: &str, label: LocalizedCopy) -> Self {
        self.subject = Some((entity.into(), path.into(), label));
        self
    }
    /// 💡 Report limit outcomes as warnings, never failures (alternative resistance models).
    pub fn advisory(mut self) -> Self {
        self.advisory = true;
        self
    }
    /// 🚫️ Mark the case as not computable because the input at `path` is missing: it fails with a remedy, or warns when advisory.
    pub fn missing(mut self, path: &str, reason: LocalizedCopy, action: LocalizedCopy) -> Self {
        self.gap = Some(Gap { reason, kind: GapKind::Missing(path.into(), action) });
        self
    }
    /// 💤️ Leave the case open because the entry at `path` is 0, which may be meant or forgotten.
    pub fn open(mut self, path: &str, reason: LocalizedCopy, action: LocalizedCopy) -> Self {
        self.gap = Some(Gap { reason, kind: GapKind::Open(path.into(), action) });
        self
    }
    /// ⏳️ Without load cases on the wall the outcomes that rest on a load ([`Outcome::loaded`]) stay open and name `loadCases`; the other outcomes stay calculated. An entered load case counts, also one with the load 0.
    pub fn until_loaded(mut self, wall: &MasonryWall) -> Self {
        if wall.load_cases.is_empty() {
            self.awaits = Some(Gap {
                reason: loc("No load case is entered: the load of this check is unknown, so it is not verified.", "Kein Lastfall ist eingegeben: Die Last dieses Nachweises ist unbekannt, er ist daher nicht geführt."),
                kind: GapKind::Open(wall_path(wall, "loadCases"), loc("Enter at least one load case; enter 0 for a load that does not act.", "Mindestens einen Lastfall eingeben; für eine Last, die nicht wirkt, 0 eingeben.")),
            });
        }
        self
    }
    /// 💤️ Mark the case as not applicable for a stated reason.
    pub fn without(mut self, reason: LocalizedCopy) -> Self {
        self.gap = Some(Gap { reason, kind: GapKind::Absent });
        self
    }
    /// 🧾️ Cite the registry rows behind the inputs of the case: action, combination and material factors read before the evaluator runs.
    pub fn cites(mut self, reads: &[&'static str]) -> Self {
        self.reads.extend_from_slice(reads);
        self
    }
    /// 🔗️ Map an input key to the document path a remedy writes.
    pub fn with_path(mut self, key: &str, path: &str) -> Self {
        self.paths.insert(key.into(), path.into());
        self
    }
    pub fn with_paths<'a>(mut self, paths: impl IntoIterator<Item = (&'a str, String)>) -> Self {
        for (key, path) in paths {
            self.paths.insert(key.into(), path);
        }
        self
    }
    pub fn with_n(mut self, key: &str, value: f64) -> Self {
        self.num.insert(key.into(), value);
        self
    }
    pub fn with_s(mut self, key: &str, value: &str) -> Self {
        self.text.insert(key.into(), value.into());
        self
    }
    pub fn with_v(mut self, key: &str, value: &[f64]) -> Self {
        self.vec.insert(key.into(), value.to_vec());
        self
    }
    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        self.num.get(key).copied().ok_or_else(|| Refusal::missing(key))
    }
    pub fn opt(&self, key: &str) -> Option<f64> {
        self.num.get(key).copied()
    }
    pub fn s(&self, key: &str) -> Result<&str, Refusal> {
        self.text.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }
    pub fn v(&self, key: &str) -> Result<&[f64], Refusal> {
        self.vec.get(key).map(Vec::as_slice).ok_or_else(|| Refusal::missing(key))
    }
    pub fn de(&self) -> bool {
        self.annex == AnnexChoice::De
    }
    pub fn material(&self) -> Result<UnitMaterial, Refusal> {
        match self.s("material")? {
            "clay" => Ok(UnitMaterial::Clay),
            "calcium_silicate" => Ok(UnitMaterial::CalciumSilicate),
            "aerated" => Ok(UnitMaterial::Aerated),
            "concrete" => Ok(UnitMaterial::Concrete),
            other => Err(Refusal::not_offered("material", other)),
        }
    }
    pub fn group(&self) -> Result<UnitGroup, Refusal> {
        let group = self.n("group")?;
        Ok(match group as u8 {
            1 => UnitGroup::Group1,
            2 => UnitGroup::Group2,
            3 => UnitGroup::Group3,
            4 => UnitGroup::Group4,
            _ => return Err(Refusal::new("value.unit-group", &["group"], "The unit group {value} does not exist; enter 1, 2, 3 or 4", "Die Steingruppe {value} gibt es nicht; 1, 2, 3 oder 4 eingeben").with_value(group)),
        })
    }
    pub fn mortar(&self) -> Result<MortarType, Refusal> {
        match self.s("mortar")? {
            "gp" => Ok(MortarType::GeneralPurpose),
            "tl" => Ok(MortarType::ThinLayer),
            "lw" => Ok(MortarType::Lightweight),
            other => Err(Refusal::not_offered("mortar", other)),
        }
    }
    /// ⚖️ The partial factor γ_M of the masonry the case enters; without it the case stays open.
    pub fn gamma_m(&self) -> Result<f64, Refusal> {
        self.n("gamma_m")
    }
    /// 🧩️ Whether the case enters one of `keys`: the inputs of an additional check belong together, so the first one entered asks for the others.
    pub fn enters(&self, keys: &[&str]) -> bool {
        keys.iter().any(|key| self.num.contains_key(*key) || self.text.contains_key(*key) || self.vec.contains_key(*key))
    }
}

/// 🎚 How an outcome is judged: `Limit` fails above one, `Warn` only warns, `Info` reports a derived value in `capacity` and has no limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Limit,
    Warn,
    Info,
}

/// 🔧 A remedy of an outcome: the input key to change, its current and required value, and the direction.
#[derive(Clone, Debug)]
pub struct Fix {
    pub key: &'static str,
    pub kind: QuantityKind,
    pub current: f64,
    pub required: f64,
    pub increase: bool,
    pub note: Option<(String, String)>,
}

/// 📐 One quantity comparison or derived value of a verification; values are SI.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub key: &'static str,
    pub en: String,
    pub de: String,
    pub kind: QuantityKind,
    pub demand: f64,
    pub capacity: f64,
    pub mode: Mode,
    pub steps: String,
    pub steps_de: String,
    pub basis: Vec<&'static str>,
    pub fix: Option<Fix>,
    pub loaded: bool,
}

impl Outcome {
    fn make(kind: QuantityKind, mode: Mode, key: &'static str, en: &str, de: &str, demand: f64, capacity: f64, steps: String) -> Self {
        Self { key, en: en.into(), de: de.into(), kind, demand, capacity, mode, steps_de: german_formula(&steps), steps, basis: Vec::new(), fix: None, loaded: matches!(kind, QuantityKind::Force | QuantityKind::Moment | QuantityKind::Stress) }
    }
    pub fn limit(kind: QuantityKind, key: &'static str, en: &str, de: &str, demand: f64, capacity: f64, steps: String) -> Self {
        Self::make(kind, Mode::Limit, key, en, de, demand, capacity, steps)
    }
    pub fn warn(kind: QuantityKind, key: &'static str, en: &str, de: &str, demand: f64, capacity: f64, steps: String) -> Self {
        Self::make(kind, Mode::Warn, key, en, de, demand, capacity, steps)
    }
    pub fn info(kind: QuantityKind, key: &'static str, en: &str, de: &str, value: f64, steps: String) -> Self {
        Self::make(kind, Mode::Info, key, en, de, 0.0, value, steps)
    }
    /// 📝 German calculation steps; the constructors set both languages from the language-neutral formula, the German one with the decimal comma.
    pub fn steps_de(mut self, text: impl Into<String>) -> Self {
        self.steps_de = text.into();
        self
    }
    pub fn basis(mut self, ids: &[&'static str]) -> Self {
        self.basis.extend_from_slice(ids);
        self
    }
    /// 🏋️ Whether the outcome rests on the design effects of the case and so cites [`Case::reads`]; forces, moments and stresses do by default. These outcomes stay open after [`Case::until_loaded`] on a wall without load cases.
    pub fn loaded(mut self, loaded: bool) -> Self {
        self.loaded = loaded;
        self
    }
    pub fn fix(mut self, key: &'static str, kind: QuantityKind, current: f64, required: f64, increase: bool) -> Self {
        self.fix = Some(Fix { key, kind, current, required, increase, note: None });
        self
    }
    /// 🧱️ The smallest wall thickness up to [`MOST_THICKNESS_M`] that `passes` as remedy; none when no such thickness helps, so that no remedy promises what it does not hold.
    pub fn thicken(self, current: f64, passes: impl Fn(f64) -> bool) -> Self {
        match solve_threshold(current, MOST_THICKNESS_M, 1e-3, passes) {
            Some(required) => self.fix("t_m", QuantityKind::Length, current, required, true),
            None => self,
        }
    }
    /// 💬 Word the remedy of the fix in both languages with the computed value instead of the generic "increase … / reduce …".
    pub fn fix_note(mut self, en: String, de: String) -> Self {
        if let Some(fix) = self.fix.as_mut() {
            fix.note = Some((en, de));
        }
        self
    }
    pub fn utilization(&self) -> f64 {
        if self.mode == Mode::Info || self.demand.abs() < f64::EPSILON {
            0.0
        } else if self.capacity < f64::EPSILON {
            f64::INFINITY
        } else {
            self.demand / self.capacity
        }
    }
}

/// 🇩🇪️ A language-neutral formula for a German reader: the point between the digits of a number becomes a comma; dotted numbers such as `6.1.3`, names and full stops stay.
fn german_formula(formula: &str) -> String {
    let characters: Vec<char> = formula.chars().collect();
    let digit = |at: usize| characters.get(at).is_some_and(char::is_ascii_digit);
    let decimal = |at: usize| {
        let before = (0..at).rev().find(|i| !digit(*i)).map(|i| characters[i]);
        let after = (at + 1..characters.len()).find(|i| !digit(*i));
        at > 0 && digit(at - 1) && digit(at + 1) && before.is_none_or(|c| c != '.' && !c.is_alphanumeric()) && after.is_none_or(|i| characters[i] != '.' || !digit(i + 1))
    };
    characters.iter().enumerate().map(|(at, c)| if *c == '.' && decimal(at) { ',' } else { *c }).collect()
}

/// 🏷️ The label the properties window shows for `value` of the choice input `key` of the entry `id`.
pub fn choice_label(id: &str, key: &str, value: &str) -> LocalizedCopy {
    let choices = semio_s_plugin_norm_compliance::design_case::spec::<En1996Cases>(id, key).map_or(&[][..], |spec| spec.choices);
    choices.iter().find(|choice| choice.value == value).map_or_else(|| loc(value, value), |choice| loc(choice.en, choice.de))
}

/// 🔚️ `text` with a full stop, so that the next sentence of the report starts after it.
fn sentence(text: &str) -> String {
    if text.is_empty() || text.ends_with('.') { text.to_owned() } else { format!("{text}.") }
}

/// 🏷️ The label the properties window shows for the input `key` of the entry `id`.
fn input_label(id: &str, key: &str) -> LocalizedCopy {
    semio_s_plugin_norm_compliance::design_case::spec::<En1996Cases>(id, key).map_or_else(|| loc(key, key), |spec| loc(spec.en, spec.de))
}

/// 💧️ The choice value of an exposure class in the input `exposure`.
pub fn exposure_key(exposure: ExposureClass) -> &'static str {
    match exposure {
        ExposureClass::Mx1 => "mx1",
        ExposureClass::Mx2 => "mx2",
        ExposureClass::Mx3 => "mx3",
        ExposureClass::Mx4 => "mx4",
        ExposureClass::Mx5 => "mx5",
    }
}

/// 🧈️ The choice value of a mortar type in the input `mortar`.
pub fn mortar_key(mortar: MortarType) -> &'static str {
    match mortar {
        MortarType::GeneralPurpose => "gp",
        MortarType::ThinLayer => "tl",
        MortarType::Lightweight => "lw",
    }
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

/// 🗄 Every catalogue entry M-01 … M-95 implemented by this artifact.
pub fn registry() -> Vec<&'static Entry> {
    let mut all: Vec<&'static Entry> = Vec::new();
    for group in [materials::ENTRIES, vertical_load::ENTRIES, shear_and_lateral::ENTRIES, reinforced_special_and_ties::ENTRIES, serviceability_simplified_and_fire::ENTRIES] {
        all.extend(group.iter());
    }
    all
}

/// 🔎 Entry by catalogue id such as `M-14`.
pub fn entry(id: &str) -> Option<&'static Entry> {
    registry().into_iter().find(|e| e.id == id)
}

fn subject(case: &Case, leaf: &str) -> SubjectRef {
    match &case.subject {
        Some((entity, path, label)) => SubjectRef::new(entity, path, label.clone()),
        None => SubjectRef::new(&case.id, format!("catalogue[id={}].{leaf}", case.id), loc(&case.id, &case.id)),
    }
}

fn remedy_target(case: &Case, key: &str) -> Option<SubjectRef> {
    match (&case.subject, case.paths.get(key)) {
        (Some((entity, _, label)), Some(path)) => Some(SubjectRef::new(entity, path, label.clone())),
        (Some(_), None) => None,
        (None, _) => Some(subject(case, &format!("inputs.{key}"))),
    }
}

/// 🧾 Raw outcomes of one catalogue entry, `Err` with the reason when inputs are missing or the id is unknown.
pub fn evaluate_outcomes(entry_id: &str, case: &Case) -> R {
    (entry(entry_id).ok_or_else(|| Refusal::new("catalogue.unknown-entry", &[], format!("The catalogue has no entry {entry_id}"), format!("Der Katalog hat keinen Eintrag {entry_id}")))?.eval)(case)
}

/// 🧮 Evaluate one case against its catalogue entry; a refusal yields a single open result that names the inputs.
pub fn evaluate_case(entry_id: &str, case: &Case) -> Vec<CheckResult> {
    let Some(e) = entry(entry_id) else {
        return vec![CheckResult::assess(format!("en1996.{entry_id}.unknown"), "EN 1996", clause("EN 1996", "§0", "0"), subject(case, "id"), loc("Unknown catalogue entry", "Unbekannter Katalogeintrag"))
            .annex(case.annex)
            .evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(&format!("No catalogue entry {entry_id}."), &format!("Kein Katalogeintrag {entry_id}."))).remedy(semio_s_plugin_norm_compliance::Remedy::advisory(subject(case, "id"), loc("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen.")))
            .build()];
    };
    let base = |key: &str, en: &str, de: &str| {
        CheckResult::assess(format!("en1996.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), e.part, clause(e.part, &format!("§{}", e.clause), e.clause), subject(case, "inputs"), loc(en, de)).annex(case.annex)
    };
    if let Some(gap) = &case.gap {
        let row = base("input", e.en, e.de);
        let (status, path, action) = match &gap.kind {
            GapKind::Absent => return vec![row.not_applicable(gap.reason.clone()).build()],
            GapKind::Missing(path, action) => (if case.advisory { CheckStatus::Warning } else { CheckStatus::Fail }, path, action),
            GapKind::Open(path, action) => (CheckStatus::UnverifiedBasis, path, action),
        };
        let target = case.subject.as_ref().map_or_else(|| subject(case, "inputs"), |(entity, _, label)| SubjectRef::new(entity, path, label.clone()));
        return vec![row.evidence_only(status).explanation(gap.reason.clone()).remedy(Remedy::advisory(target, action.clone())).build()];
    }
    let (evaluated, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (e.eval)(case));
    match evaluated {
        Err(refusal) => vec![refusal.row::<En1996Cases>(base("input", e.en, e.de), e.id, case.subject.as_ref().is_none_or(|(_, path, _)| path.starts_with("cases[")).then_some(case.id.as_str()))],
        Ok(outcomes) => outcomes
            .into_iter()
            .map(|o| {
                let row = base(o.key, &format!("{} – {}", e.en, o.en), &format!("{} – {}", e.de, o.de));
                if let Some(Gap { reason, kind: GapKind::Open(path, action) }) = case.awaits.as_ref().filter(|_| o.loaded) {
                    let target = case.subject.as_ref().map_or_else(|| subject(case, "inputs"), |(entity, _, label)| SubjectRef::new(entity, path, label.clone()));
                    return row.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason.clone()).remedy(Remedy::advisory(target, action.clone())).build();
                }
                if o.mode != Mode::Info && o.demand < -f64::EPSILON {
                    let reason = loc(&format!("{}. The load side of this comparison is negative, which would count as met whatever the resistance is, so nothing is compared. Enter forces, moments and pressures as positive numbers.", o.steps), &format!("{}. Die Einwirkungsseite dieses Vergleichs ist negativ und gälte bei jedem Widerstand als eingehalten, daher wird nichts verglichen. Kräfte, Momente und Drücke als positive Zahlen eingeben.", o.steps_de));
                    return row.evidence_only(CheckStatus::UnverifiedBasis).explanation(reason).remedy(Remedy::advisory(subject(case, "inputs"), loc("Correct the sign of the entered loads.", "Das Vorzeichen der eingegebenen Lasten berichtigen."))).build();
                }
                let row = if o.mode == Mode::Info { row.informative(Quantity::new(o.kind, o.capacity)) } else { row.utilization(Quantity::new(o.kind, o.demand), Quantity::new(o.kind, o.capacity)) };
                let mut b = row.explanation(loc(&sentence(&o.steps), &sentence(&o.steps_de)));
                let mode = if case.advisory && o.mode == Mode::Limit { Mode::Warn } else { o.mode };
                if mode == Mode::Warn {
                    b = b.warn_above(1.0).status(CheckStatus::Pass);
                }
                if mode == Mode::Limit && o.utilization() > 1.0 {
                    b = match o.fix.as_ref().and_then(|f| remedy_target(case, f.key).map(|target| (f, target))) {
                        Some((f, target)) => {
                            let (current, required) = (Quantity::new(f.kind, f.current), Quantity::new(f.kind, f.required));
                            let words = match &f.note {
                                Some((en, de)) => loc(en, de),
                                None => {
                                    let input = input_label(e.id, f.key);
                                    if f.increase { loc(&format!("Increase: {}.", input.en), &format!("Erhöhen: {}.", input.de)) } else { loc(&format!("Reduce: {}.", input.en), &format!("Verringern: {}.", input.de)) }
                                }
                            };
                            b.remedy(if f.increase { Remedy::at_least(target, current, required, words) } else { Remedy::at_most(target, current, required, words) })
                        }
                        None => {
                            let words = match o.fix.as_ref().and_then(|f| f.note.as_ref()) {
                                Some((en, de)) => loc(en, de),
                                None => loc("Revise the listed inputs.", "Die genannten Eingaben überarbeiten."),
                            };
                            b.remedy(Remedy::advisory(subject(case, "inputs"), words))
                        }
                    };
                }
                for id in o.basis.iter().chain(read.iter()).chain(case.reads.iter().filter(|_| o.loaded && o.mode != Mode::Info)) {
                    b = b.ndp(&if id.starts_with("ndp.") { (*id).to_owned() } else { format!("ndp.en1996.{id}") });
                }
                b.build()
            })
            .collect(),
    }
}

#[path = "📚️inputs/🦀️.rs"]
pub mod case_inputs;

#[path = "🗂️cases/🦀️.rs"]
mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "🧪️tests/🗣️german-reasons/🦀️.rs"]
mod german_reasons;

/// 📂️ Directory of the catalogue sources, scanned by the superseded-form tests.
pub const CATALOGUE_SOURCE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
