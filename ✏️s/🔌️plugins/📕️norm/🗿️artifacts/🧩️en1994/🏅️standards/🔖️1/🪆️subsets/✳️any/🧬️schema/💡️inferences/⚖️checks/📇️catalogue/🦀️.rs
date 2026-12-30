//! 📇️ Design-case catalogue of EN 1994 catalogue formulas that no snapshot entity reaches: each entry turns an existing pure function into an editable, evaluated case through the shared [`CaseCatalogue`] bridge. See [`super`] and `./📚️inputs/🔣️.json`.

use semio_s_plugin_norm_compliance::design_case::{self, CaseCatalogue, CaseEntry, CaseRow, DesignCase, InputSpec};
use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckBuilder, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef, UnitId};

#[path = "📚️inputs/🦀️.rs"]
pub mod case_inputs;

#[path = "🧮️evaluators/🦀️.rs"]
pub mod evaluators;

#[path = "📐️geometry/🦀️.rs"]
pub mod geometry;

use evaluators::{Inputs, Outcome};

/// 🗂️ One catalogue entry with its evaluator.
pub struct Entry {
    pub id: &'static str,
    pub part: &'static str,
    pub clause: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub inputs: &'static [&'static str],
    pub eval: fn(&Inputs<'_>) -> Outcome,
}

/// 📋️ The catalogue entries in presentation order.
pub static ENTRIES: &[Entry] = &[
    Entry { id: "C94-01", part: "EN 1994-1-1", clause: "6.6.4.2", en: "Headed stud resistance with profiled sheeting", de: "Dübeltragfähigkeit mit Profilblech", inputs: &["d_stud", "h_sc", "fu_stud", "fck", "gamma_v", "h_p", "b_0", "t_sheet", "n_r", "ribs", "p_ed"], eval: evaluators::stud_sheeting },
    Entry { id: "C94-02", part: "EN 1993-1-5", clause: "6", en: "Patch loading of a web with bending interaction", de: "Lasteinleitung in den Steg mit Biegeinteraktion", inputs: &["h_w", "t_w", "b_f", "t_f", "fyw", "fyf", "s_s", "a_panel", "gamma_m1", "f_ed", "m_ed", "m_rd"], eval: evaluators::patch_loading },
    Entry { id: "C94-03", part: "EN 1994-1-1", clause: "6.7.4", en: "Load introduction into a composite column", de: "Lasteinleitung in eine Verbundstütze", inputs: &["kind", "n_intro", "perimeter", "d_min", "l_col", "p_rd"], eval: evaluators::load_introduction },
    Entry { id: "C94-04", part: "EN 1994-1-1", clause: "7.3.1", en: "Deflection of a simply supported composite beam", de: "Durchbiegung eines Verbundträgers als Einfeldträger", inputs: &["l_span", "g_line", "q_line", "i_long", "i_short", "span_ratio"], eval: evaluators::deflection_simple_span },
    Entry { id: "C94-05", part: "EN 1994-1-1", clause: "7.3.1", en: "Deflection of a two-span composite beam", de: "Durchbiegung eines zweifeldrigen Verbundträgers", inputs: &["l_span", "g_line", "q_line", "i_long", "i_short", "span_ratio"], eval: evaluators::deflection_two_span },
    Entry { id: "C94-06", part: "EN 1994-1-2", clause: "3.2", en: "Steel strength at elevated temperature", de: "Stahlfestigkeit bei erhöhter Temperatur", inputs: &["theta_a", "fy", "sigma_ed"], eval: evaluators::steel_at_temperature },
    Entry { id: "C94-07", part: "EN 1994-1-1", clause: "6.2.1.2", en: "Sagging plastic moment resistance with full shear connection", de: "Plastische Momententragfähigkeit im Feld bei vollständiger Verdübelung", inputs: &["sec_h", "sec_b", "sec_tf", "sec_tw", "sec_a", "sec_iy", "fyd", "ys", "b_eff", "h_c", "fck", "gamma_c", "m_ed"], eval: evaluators::sagging_plastic },
    Entry { id: "C94-08", part: "EN 1994-1-1", clause: "6.2.1.2", en: "Hogging plastic moment resistance", de: "Plastische Momententragfähigkeit über der Stütze", inputs: &["sec_h", "sec_b", "sec_tf", "sec_tw", "sec_a", "sec_iy", "fyd", "ys", "as_rebar", "fsd", "y_r", "m_ed"], eval: evaluators::hogging_plastic },
    Entry { id: "C94-09", part: "EN 1994-1-1", clause: "7.3.1", en: "Natural frequency of a composite floor beam", de: "Eigenfrequenz eines Verbunddeckenträgers", inputs: &["l_span", "g_line", "q_line", "psi_vib", "i_short", "f_min"], eval: evaluators::floor_vibration },
    Entry { id: "C94-10", part: "EN 1994-1-1", clause: "6.4.2", en: "Lateral-torsional buckling of a continuous composite beam over the support", de: "Biegedrillknicken eines Durchlaufverbundträgers über der Stütze", inputs: &["sec_h", "sec_b", "sec_tf", "sec_tw", "sec_a", "sec_iy", "fy", "gamma_m1", "m_ed", "l_ltb", "i2_slab", "a_beam", "k_alpha", "steel_kind"], eval: evaluators::ltb_continuous },
    Entry { id: "C94-11", part: "EN 1994-1-1", clause: "7.3.1", en: "Deflection with creep and shrinkage of a composite beam", de: "Durchbiegung eines Verbundträgers mit Kriechen und Schwinden", inputs: &["sec_h", "sec_b", "sec_tf", "sec_tw", "sec_a", "sec_iy", "ys", "b_eff", "h_c", "fck", "phi_t", "psi_l", "eps_cs", "l_span", "g_line", "q_line", "span_ratio"], eval: evaluators::deflection_creep_shrinkage },
    Entry { id: "C94-12", part: "EN 1994-1-2", clause: "4.3", en: "Protected steel temperature against the critical temperature", de: "Temperatur des bekleideten Stahls gegen die kritische Temperatur", inputs: &["am_v", "d_p", "lambda_p", "c_p", "rho_p", "t_fire", "mu0"], eval: evaluators::protected_steel_fire },
    Entry { id: "C94-13", part: "EN 1994-1-2", clause: "4.2.3.3 (Table 4.6)", en: "Fire design of a partially encased column by Table 4.6", de: "Brandbemessung einer Verbundstütze mit Kammerbeton nach Tabelle 4.6", inputs: &["fire_col_rating", "fire_col_restraint", "fire_col_steel", "fck", "fire_col_load_level", "fire_col_width", "fire_col_depth", "l_col", "fire_col_web_flange", "fire_col_axis", "fire_col_ambient_axis", "fire_col_rebar_ratio"], eval: evaluators::partially_encased_fire_table },
    Entry { id: "C94-14", part: "EN 1994-1-2", clause: "4.2.3.4 (Table 4.7)", en: "Fire design of a concrete-filled hollow section by Table 4.7", de: "Brandbemessung eines betongefüllten Hohlprofils nach Tabelle 4.7", inputs: &["fire_col_ext_rating", "fire_fill_basis", "fire_fill_shape", "fire_col_load_level", "fire_col_width", "fire_col_depth", "fire_fill_wall", "l_col", "fire_fill_rebar", "fire_fill_ratio", "fire_fill_axis", "fire_col_ambient_axis"], eval: evaluators::filled_column_fire_table },
    Entry { id: "C94-15", part: "EN 1994-1-2", clause: "4.2.3.2 (Table 4.4)", en: "Fire design of a fully encased column by Table 4.4", de: "Brandbemessung einer vollständig einbetonierten Verbundstütze nach Tabelle 4.4", inputs: &["fire_col_ext_rating", "fire_enc_basis", "fire_col_width", "fire_col_depth", "l_col", "fire_enc_steel_cover", "fire_col_axis", "fire_col_ambient_axis", "fire_enc_bar_count", "fire_enc_bar_diameter"], eval: evaluators::fully_encased_fire_table },
    Entry { id: "C94-16", part: "EN 1994-1-2", clause: "4.2.2(10)–(11) (Table 4.3)", en: "Concrete fire insulation for a beam by Table 4.3", de: "Brandschutzbekleidung aus Beton für einen Träger nach Tabelle 4.3", inputs: &["fire_col_ext_rating", "fire_ins_beam_basis", "fire_ins_cover", "fire_ins_mesh", "fire_ins_spacing", "fire_ins_diameter", "fire_ins_mesh_cover_min", "fire_ins_mesh_cover_max"], eval: evaluators::insulating_beam_fire_table },
    Entry { id: "C94-17", part: "EN 1994-1-2", clause: "4.2.3.2(5)–(6) (Table 4.5)", en: "Concrete fire insulation for a column by Table 4.5", de: "Brandschutzbekleidung aus Beton für eine Stütze nach Tabelle 4.5", inputs: &["fire_col_ext_rating", "fire_ins_column_basis", "fire_col_width", "fire_col_depth", "l_col", "fire_ins_cover", "fire_ins_mesh", "fire_ins_spacing", "fire_ins_diameter", "fire_ins_mesh_cover_min", "fire_ins_mesh_cover_max"], eval: evaluators::insulating_column_fire_table },
    Entry { id: "C94-18", part: "EN 1994-1-2", clause: "4.2.2 (Tables 4.1 and 4.2)", en: "Tabulated fire design of a partially encased composite beam", de: "Brandbemessung eines Verbundträgers mit Kammerbeton nach Tabellen", inputs: &["fire_col_ext_rating", "fire_beam_basis", "fire_beam_deck", "fire_beam_deck_coverage", "fire_beam_load_level", "fire_beam_width", "fire_beam_depth", "fire_beam_web", "fire_beam_flange", "fire_beam_slab", "fire_beam_effective_width", "fire_beam_as", "fire_beam_ac", "fire_beam_fy", "fire_beam_rebar", "fire_beam_u1", "fire_beam_u2", "fire_beam_ambient_u1", "fire_beam_ambient_u2"], eval: evaluators::partially_encased_beam_fire_table },
];

/// 🚫 A verification an entry names but does not model: entry id, result key, title and reason in English and German.
struct NotModelled {
    entry: &'static str,
    key: &'static str,
    title: (&'static str, &'static str),
    reason: (&'static str, &'static str),
}

/// 🚫 The floor acceleration and comfort criterion of EN 1990 A1.4.4 is a National Annex or project value that the repository text does not contain, so no limit is encoded and the response is reported as not modelled next to the frequency check.
static NOT_MODELLED: &[NotModelled] = &[NotModelled {
    entry: "C94-09",
    key: "acceleration",
    title: ("Floor acceleration and comfort", "Deckenbeschleunigung und Schwingungskomfort"),
    reason: (
        "EN 1990 A1.4.4 leaves the acceleration limit and the response model to the National Annex or the project; neither is in the repository text, so no limit is assumed and the response is not modelled (only f1 against fmin is checked).",
        "EN 1990 A1.4.4 überlässt Beschleunigungsgrenze und Antwortmodell dem Nationalen Anhang oder dem Projekt; beides steht nicht im Text des Repositorys, daher wird keine Grenze angenommen und die Antwort nicht modelliert (geprüft wird nur f1 gegen fmin).",
    ),
}];

fn case_entry(e: &'static Entry) -> CaseEntry {
    CaseEntry { id: e.id, part: e.part, clause: e.clause, en: e.en, de: e.de, inputs: e.inputs, geometry: geometry::geometry_of(e.id) }
}

/// 🔖️ Registry rows an entry rests on although its formula does not read them: clause readings, tables and values the formulas hold as numbers, and the partial factor an input stands for. The deflection and frequency entries rest on the elastic modulus alone, their limit is an entered project requirement.
fn constant_basis(entry: &str) -> Vec<String> {
    let ids: &[&str] = match entry {
        "C94-01" => &["ndp.en1994.gamma-v", "ndp.en1994.c-16.1", "ndp.en1994.c-17.1"],
        "C94-02" => &["ndp.en1993.gamma-m1", crate::catalogue::registry_rows::PATCH_RESISTANCE],
        "C94-03" => &["ndp.en1994.c-31.1"],
        "C94-04" | "C94-05" | "C94-09" => &["ndp.en1993.1-1.e-modulus"],
        "C94-06" => &[crate::catalogue::registry_rows::CRITICAL_TEMPERATURE],
        "C94-07" => &["ndp.en1994.gamma-c", "ndp.en1994.c-07.1"],
        "C94-08" => &["ndp.en1994.c-08.1"],
        "C94-10" => &["ndp.en1993.gamma-m1", "ndp.en1994.c-51.1", crate::catalogue::registry_rows::LTB_IMPERFECTION],
        "C94-11" => &["ndp.en1993.1-1.e-modulus", "ndp.en1994.c-05.1", "ndp.en1994.c-06.1"],
        "C94-12" => &["ndp.en1994.c-45.1"],
        "C94-13" | "C94-14" | "C94-15" | "C94-16" | "C94-17" | "C94-18" => &["ndp.en1994.c-46.1", "ndp.en1994.1-2.tables"],
        _ => &[],
    };
    let steel = if entry == "C94-06" { crate::catalogue::beam_fire::steel_reduction_ndp_ids() } else { Vec::new() };
    ids.iter().map(|id| (*id).to_owned()).chain(steel).collect()
}

/// 🕳️ Inputs whose zero lowers the demand or raises the resistance of every case that lists them.
const NEEDED: &[&str] = &["p_ed", "f_ed", "m_ed", "n_intro", "g_line", "q_line", "sigma_ed", "psi_vib", "phi_t", "eps_cs", "ys", "y_r", "fire_col_load_level", "fire_beam_load_level"];

/// 🫙️ Inputs whose label says what 0 means.
const ZERO_IS_NAMED: &[&str] = &["h_p", "fire_fill_ratio", "fire_fill_axis"];

/// 🕳️ The inputs of the case that are entered as 0 and pass `counts`.
fn zeros(e: &Entry, case: &DesignCase, counts: impl Fn(&str) -> bool) -> Vec<&'static InputSpec> {
    case_inputs::VOCABULARY.iter().filter(|spec| e.inputs.contains(&spec.key) && counts(spec.key) && case.values.numbers.get(spec.key) == Some(&0.0)).collect()
}

/// 🕳️ Asks whether the 0 of one input is meant.
fn zero_remedy(case: &DesignCase, spec: &InputSpec) -> Remedy {
    let action = LocalizedCopy::new(format!("Zero may be meant or forgotten: check the input {}.", spec.en), format!("Null kann gemeint oder vergessen sein, bitte prüfen: {}.", spec.de));
    Remedy::advisory(design_case::input_target(&case.id, spec), action)
}

/// 🕳️ Leaves the row open and names every input of 0.
fn open(check: CheckBuilder, case: &DesignCase, zeros: Vec<&'static InputSpec>) -> CheckBuilder {
    zeros.into_iter().fold(check, |check, spec| check.status(CheckStatus::UnverifiedBasis).remedy(zero_remedy(case, spec)))
}

fn to_results(e: &Entry, annex: AnnexChoice, case: &DesignCase, outcome: Outcome, read: &[&str]) -> Vec<CheckResult> {
    let constants = constant_basis(e.id);
    let basis: Vec<&str> = read.iter().copied().chain(constants.iter().map(String::as_str)).collect();
    let subject = SubjectRef::new(&case.id, format!("cases[id={}]", case.id), LocalizedCopy::new(&case.label_en, &case.label_de));
    let clause = ClauseId::new(e.part, e.clause.split('.').next().unwrap_or(e.clause), e.clause);
    let base = |key: &str, en: String, de: String| CheckResult::assess(format!("en1994.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), e.part, clause.clone(), subject.clone(), LocalizedCopy::new(en, de)).annex(annex);
    match outcome {
        Err(refusal) => {
            let mut row = refusal.row::<En1994Cases>(base("input", e.en.into(), e.de.into()), e.id, Some(&case.id));
            row.remedies.extend(zeros(e, case, |key| !ZERO_IS_NAMED.contains(&key) && !refusal.fields.iter().any(|field| field == key)).into_iter().map(|spec| zero_remedy(case, spec)));
            vec![row]
        }
        Ok(rows) => rows
            .into_iter()
            .map(|row| {
                let missing = if row.demand <= row.capacity { zeros(e, case, |key| NEEDED.contains(&key)) } else { Vec::new() };
                let check = base(row.key, format!("{} – {}", e.en, row.en), format!("{} – {}", e.de, row.de))
                    .explanation(row.steps)
                    .remedies_attached_by("evaluate_case")
                    .ndps(&basis)
                    .utilization(Quantity::new(row.kind, row.demand), Quantity::new(row.kind, row.capacity));
                let check = open(check, case, missing).build();
                if row.kind == QuantityKind::Temperature { crate::part_1_2::rated_in_celsius(check, UnitId::Celsius.from_si(row.demand), UnitId::Celsius.from_si(row.capacity)) } else { check }
            })
            .chain(NOT_MODELLED.iter().filter(|gap| gap.entry == e.id).map(|gap| base(gap.key, format!("{} – {}", e.en, gap.title.0), format!("{} – {}", e.de, gap.title.1)).not_applicable(LocalizedCopy::new(gap.reason.0, gap.reason.1)).build()))
            .collect(),
    }
}

/// 📚️ The EN 1994 catalogue as a [`CaseCatalogue`].
pub struct En1994Cases;

impl CaseCatalogue for En1994Cases {
    fn entries() -> Vec<CaseEntry> {
        ENTRIES.iter().map(case_entry).collect()
    }

    fn vocabulary() -> &'static [InputSpec] {
        case_inputs::VOCABULARY
    }

    fn evaluate(entry: &CaseEntry, annex: AnnexChoice, case: &DesignCase) -> Vec<CheckResult> {
        match ENTRIES.iter().find(|e| e.id == entry.id) {
            Some(e) => {
                let (outcome, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (e.eval)(&Inputs(case)));
                to_results(e, annex, case, outcome, &read)
            }
            None => Vec::new(),
        }
    }
}

/// 🧮 One design case through the shared bridge: input issues with remedies, then the catalogue results addressed to the case row with a sizing remedy on failure.
pub fn evaluate_design_case(case: &DesignCase, annex: AnnexChoice) -> Vec<CheckResult> {
    design_case::evaluate_case::<En1994Cases>(case, annex)
}

/// 📇️ The design cases of a document restricted to `scope` (one case row of `cases`, or all): every case through the shared bridge, in document order.
pub fn evaluate_design_cases(annex: AnnexChoice, cases: &[CaseRow], scope: Scope<'_>) -> CheckReport {
    let mut report = CheckReport::default();
    for (_, case) in cases.iter().enumerate().filter(|(index, _)| scope.admits("cases", *index)) {
        report.extend(evaluate_design_case(&DesignCase::from(case), annex));
    }
    report
}

/// 🌱 The full-catalogue demo cases: one seeded case for every catalogue entry, so that every id is reachable from a document. See [`evaluate_design_case`].
pub fn catalogue_demo_cases() -> Vec<CaseRow> {
    En1994Cases::entries().iter().map(|entry| CaseRow::from(&design_case::seed::<En1994Cases>(entry, &format!("case-{}", entry.id.to_ascii_lowercase())))).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
