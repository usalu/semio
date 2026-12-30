//! 🗂️ EN 1995 design cases: the catalogue as the shared [`CaseCatalogue`] — typed inputs (unit, EN and DE label, choices, bounds) from [`super::case_inputs`], search, validation and sizing remedies from the compliance design-case bridge. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::design_case::{self, CaseCatalogue, CaseEntry, DesignCase, InputSpec};

/// 📏️ One failed check for every number of a document case that is negative or not finite: each input is a size, a count, a factor or the magnitude of an effect, and a negative demand would pass every check.
pub fn numbers_below_zero(case: &DesignCase, annex: AnnexChoice) -> Vec<CheckResult> {
    let Some(entry) = design_case::entry::<En1995Cases>(&case.entry_id) else {
        return Vec::new();
    };
    let owner = case.subject();
    case.values
        .numbers
        .iter()
        .filter(|(_, value)| !value.is_finite() || **value < 0.0)
        .map(|(key, value)| {
            let (en, de) = design_case::spec::<En1995Cases>(entry.id, key).map_or((key.as_str(), key.as_str()), |row| (row.en, row.de));
            let subject = SubjectRef::new(&owner.entity_id, format!("{}.numbers[id={key}].value", owner.path), owner.label.clone());
            CheckResult::assess(format!("en1995.{}.input.{key}.{}", entry.id.to_ascii_lowercase(), case.id), entry.part, ClauseId::new(entry.part, format!("§{}", entry.clause), entry.clause), subject.clone(), loc(&format!("Input out of range: {en}"), &format!("Eingabe außerhalb des zulässigen Bereichs: {de}")))
                .annex(annex)
                .explanation(loc(&format!("{en} must be 0 or greater, but {value} is entered; enter the magnitude."), &format!("{de} muss mindestens 0 sein, eingegeben ist aber {}; den Betrag eingeben.", decimal_comma(*value))))
                .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
                .remedy(semio_s_plugin_norm_compliance::Remedy::advisory(subject, loc(&format!("Enter {en} as 0 or greater."), &format!("{de} mit mindestens 0 eingeben."))))
                .build()
        })
        .collect()
}

/// ✍️ The inputs a new case leaves empty although they have an example, because each decides a resistance or a deflection: without them the case has no verdict and names the missing one.
const DECIDED: [&str; 3] = ["sc", "duration", "psi_2"];

/// 📚️ The EN 1995 catalogue T-nn as a [`CaseCatalogue`].
pub struct En1995Cases;

fn case_entry(e: &'static Entry) -> CaseEntry {
    CaseEntry { id: e.id, part: e.part, clause: e.clause, en: e.en, de: e.de, inputs: e.inputs, geometry: geometry::geometry_of(e.id) }
}

/// 🧾 The evaluator input of a design case (N, mm, N/mm², degrees).
pub fn case_input(annex: AnnexChoice, case: &DesignCase) -> Case {
    let mut input = Case::new(&case.id, annex).with_label(&case.label_en, &case.label_de);
    input.num.extend(case.values.numbers.iter().map(|(key, value)| (key.clone(), *value)));
    input.text.extend(case.values.texts.iter().map(|(key, value)| (key.clone(), value.clone())));
    input
}

impl CaseCatalogue for En1995Cases {
    fn entries() -> Vec<CaseEntry> {
        registry().into_iter().map(case_entry).collect()
    }

    fn vocabulary() -> &'static [InputSpec] {
        case_inputs::VOCABULARY
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        evaluate_case(entry.id, &case_input(annex, case))
    }

    fn new_document_case(entry: &CaseEntry, id: &str) -> DesignCase {
        let mut case = design_case::seed::<Self>(entry, id);
        case.values.numbers.retain(|key, _| !DECIDED.contains(&key.as_str()));
        case.values.texts.retain(|key, _| !DECIDED.contains(&key.as_str()));
        case
    }
}

thread_local! {
    static CASE_EVALUATIONS: std::cell::Cell<CaseEvaluations> = const { std::cell::Cell::new(CaseEvaluations { measured: 0, probed: 0 }) };
}

/// 🔢️ How often design cases were evaluated: `measured` for their results, `probed` counts the sizes tried in the search for a sufficient one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CaseEvaluations {
    pub measured: usize,
    pub probed: usize,
}

/// 🔢️ The case evaluations of this thread since the last drain.
pub fn drain_case_evaluations() -> CaseEvaluations {
    CASE_EVALUATIONS.take()
}

fn count_evaluation(measured: usize, probed: usize) {
    CASE_EVALUATIONS.with(|count| {
        let known = count.get();
        count.set(CaseEvaluations { measured: known.measured + measured, probed: known.probed + probed });
    });
}

/// 📐️ One design case through the shared bridge without a proven size: input issues with remedies, then the catalogue checks addressed to the case row.
pub fn measure_design_case(case: &DesignCase, annex: AnnexChoice) -> Vec<CheckResult> {
    count_evaluation(1, 0);
    design_case::evaluate_case::<En1995Cases>(case, annex)
}

/// 🧮 One design case through the shared bridge: the results of [`measure_design_case`], every failed one with the sizes that satisfy it.
pub fn evaluate_design_case(case: &DesignCase, annex: AnnexChoice) -> Vec<CheckResult> {
    let mut results = measure_design_case(case, annex);
    for result in results.iter_mut().filter(|result| result.utilization > 1.0) {
        let id = result.id.clone();
        size_design_check(case, result, &|key, size| resized_utilization(case, annex, &id, key, size), &|_, _, required| Some(required));
    }
    results
}

/// 📐️ The utilisation of one check of a design case with one input set to a new size; `None` without a result.
fn resized_utilization(case: &DesignCase, annex: AnnexChoice, id: &str, key: &str, size: f64) -> Option<f64> {
    let entry = design_case::entry::<En1995Cases>(&case.entry_id)?;
    let mut resized = case.clone();
    resized.values.numbers.insert(key.to_owned(), size);
    semio_s_plugin_norm_compliance::record_ndp_reads(|| En1995Cases::evaluate(&entry, annex, &resized)).0.iter().find(|probe| probe.id == id).map(|probe| probe.utilization)
}

/// 📏️ Sizes one failed check of a design case. `reached` gives the utilisation of the check with an input key at a size; `confirm` receives the key, its current and its required value and returns the value that holds outside this case as well, or `None` to withdraw the size.
pub fn size_design_check(case: &DesignCase, result: &mut CheckResult, reached: &dyn Fn(&str, f64) -> Option<f64>, confirm: &dyn Fn(&str, f64, f64) -> Option<f64>) {
    if result.utilization <= 1.0 || result.id.starts_with("case.") {
        return;
    }
    if let Some(entry) = design_case::entry::<En1995Cases>(&case.entry_id) {
        prove_sizing(&entry, case, result, reached, confirm);
    }
}

/// 🩹 Replaces the first-order sizing remedy of a failed check by one remedy for every lever input that satisfies this very check on its own, each with the smallest sufficient size; without any, an advisory remedy says that no single size helps. It tries at most [`SEARCH_EVALUATIONS`] sizes per lever input.
fn prove_sizing(entry: &CaseEntry, case: &DesignCase, result: &mut CheckResult, reached: &dyn Fn(&str, f64) -> Option<f64>, confirm: &dyn Fn(&str, f64, f64) -> Option<f64>) {
    let levers: Vec<(&InputSpec, f64)> = design_case::declared::<En1995Cases>(entry).into_iter().filter(|row| row.lever).filter_map(|row| case.values.numbers.get(row.key).copied().filter(|current| *current > 0.0).map(|current| (row, current))).collect();
    let on_lever = |remedy: &Remedy| remedy.applicable && levers.iter().any(|(row, _)| remedy.target.path == design_case::input_path(&case.id, row.key, true));
    if !result.remedies.iter().any(|remedy| on_lever(remedy)) {
        return;
    }
    let probe = |key: &str, size: f64| {
        count_evaluation(0, 1);
        reached(key, size)
    };
    let sized: Vec<Remedy> = levers
        .iter()
        .filter_map(|(row, current)| {
            let factor = sufficient_factor(result.utilization, &|factor| probe(row.key, current * factor))?;
            confirm(row.key, *current, current * factor).map(|required| sizing_remedy(case, row, *current, required))
        })
        .collect();
    result.remedies.retain(|remedy| !on_lever(remedy));
    result.remedies.extend(sized);
    if result.remedies.is_empty() {
        result.remedies.push(Remedy::advisory(result.subject.clone(), loc("No single size of this case satisfies the check; revise its demand or its other inputs.", "Keine einzelne Abmessung dieses Falls erfüllt den Nachweis; Einwirkung oder andere Eingaben überarbeiten.")));
    }
}

/// 🔢️ The bisection steps of [`sufficient_factor`]: the bracket shrinks to a thousandth.
const BISECTION_STEPS: usize = 10;

/// 🔢️ The most evaluations [`sufficient_factor`] spends on one size: the first three powers of the utilisation, then the bisection.
pub const SEARCH_EVALUATIONS: usize = 3 + BISECTION_STEPS;

/// 🎯️ A size whose utilisation reaches this share of the limit is small enough.
const SNUG: f64 = 0.999;

/// 🔍️ The smallest factor on a size that satisfies its check, `reached` giving the utilisation at a factor: the utilisation itself where the check falls linearly with the size, else found by bisection up to its third power; `None` when the size does not lower the check or none of them satisfies it.
fn sufficient_factor(utilization: f64, reached: &dyn Fn(f64) -> Option<f64>) -> Option<f64> {
    let first = reached(utilization)?;
    let fits = semio_s_plugin_norm_compliance::within_limit;
    if fits(first) && first >= SNUG {
        return Some(utilization);
    }
    if first >= utilization {
        return None;
    }
    let satisfies = |factor: f64| reached(factor).is_some_and(fits);
    let power = if fits(first) { 1 } else { (2..=3).find(|power| satisfies(utilization.powi(*power)))? };
    let bracket = (utilization.powi(power - 1), utilization.powi(power));
    Some((0..BISECTION_STEPS).fold(bracket, |(low, high), _| { let middle = 0.5 * (low + high); if satisfies(middle) { (low, middle) } else { (middle, high) } }).1)
}

/// 📏️ The remedy that raises one lever input of a case from its current to the estimated required size.
fn sizing_remedy(case: &DesignCase, row: &InputSpec, current: f64, required: f64) -> Remedy {
    Remedy::at_least(
        SubjectRef::new(&case.id, design_case::input_path(&case.id, row.key, true), loc(row.en, row.de)),
        Quantity::new(QuantityKind::Dimensionless, current),
        Quantity::new(QuantityKind::Dimensionless, required),
        loc(&format!("Increase {} to at least ≈ {required:.0} {} (estimate).", row.en, row.unit.symbol()), &format!("{} auf mindestens ≈ {required:.0} {} erhöhen (Näherung).", row.de, row.unit.symbol())),
    )
}

/// 📚️ The demo cases of the catalogue: one seeded case per catalogue entry, so that every entry is reachable from a document.
pub fn catalogue_demo_cases() -> Vec<semio_s_artifact_norm_en1995_model::CaseRow> {
    En1995Cases::entries()
        .iter()
        .map(|entry| {
            let mut case = design_case::seed::<En1995Cases>(entry, &demo_case_id(entry.id));
            case.values = demo::demo_values(entry.id, case.values);
            semio_s_artifact_norm_en1995_model::CaseRow::from(&case)
        })
        .collect()
}

/// 🆔 The id of the demo case of one catalogue entry, without characters a value path cannot address.
pub fn demo_case_id(entry_id: &str) -> String {
    format!("case-{}", entry_id.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>())
}

/// 📐️ The geometry declarations of the cases: what each entry draws in 3D.
pub use semio_s_artifact_norm_en1995_kernel_catalogue_data::geometry;

use semio_s_artifact_norm_en1995_kernel_catalogue_data::demo;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
