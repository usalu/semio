//! 🤝️ Shared EN 1994 compliance calculation helpers.
pub use semio_s_artifact_norm_en1994_checks::catalogue::registry_rows as rows;
pub use semio_s_artifact_norm_en1994_checks::{case_catalogue, catalogue as cat, names, part_1_1, part_1_2, part_2, part_column, part_en1990, part_slab, part_studs, AnnexParams};
pub use semio_s_artifact_norm_en1994_model::{CharacteristicAction, CompositeBeam, CompositeColumn, CompositeSlab, En1994Snapshot, SteelSection, Stud};
pub use semio_s_plugin_norm_compliance::incremental_evaluation::Scope;
pub use semio_s_plugin_norm_compliance::{AnnexChoice, CheckBuilder, CheckReport, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Quantity, QuantityKind, Remedy, SubjectRef, UnitId};
#[path = "../📥️inputs/🦀️.rs"] pub mod inputs;
#[path = "../🚧️model-limits/🦀️.rs"] pub mod model_limits;
#[path = "../🏛️columns/🦀️.rs"] pub mod columns;
pub fn lc(en: impl Into<String>, de: impl Into<String>) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

pub fn dim(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Dimensionless, v)
}
pub fn moment(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Moment, v)
}
pub fn force(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Force, v)
}
pub fn stress(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Stress, v)
}
pub fn length(v: f64) -> Quantity {
    Quantity::length_m(v)
}
pub fn area(v: f64) -> Quantity {
    Quantity::new(QuantityKind::Area, v)
}
pub use semio_s_plugin_norm_compliance::temperature_c;

/// 🔖️ Registry rows a check family rests on beside its partial factors: clause readings, the rows of [`rows`] its formulas read and values the formulas still hold as numbers. None of them is confirmed, so no such row passes before its print is read.
const BASIS: &[(&str, &[&str])] = &[
    ("3.materials", &["ndp.en1994.c-01.1", rows::STUD_STRENGTH]),
    ("5.4.2.analysis", &["ndp.en1994.c-04.1"]),
    ("5.4.2.3.cracked", &["ndp.en1994.c-04.1", "ndp.en1994.c-07.1", "ndp.en1994.c-08.1"]),
    ("6.2.1.3.mrd", &["ndp.en1994.c-02.1", "ndp.en1994.c-03.1", "ndp.en1994.c-07.1", "ndp.en1994.c-12.1", rows::STUD_STRENGTH]),
    ("6.2.1.3.linear", &["ndp.en1994.c-03.1", "ndp.en1994.c-07.1", "ndp.en1994.c-13.1", rows::STUD_STRENGTH]),
    ("6.2.1.4.mkappa", &["ndp.en1994.c-03.1", "ndp.en1994.c-11.1", rows::STRAINS]),
    ("6.2.1.2.hogging", &["ndp.en1994.c-02.1", "ndp.en1994.c-03.1", "ndp.en1994.c-08.1"]),
    ("6.2.1.construction", &["ndp.en1994.c-02.1"]),
    ("6.2.1.reversal", &["ndp.en1994.c-02.1", "ndp.en1994.c-51.1", rows::LTB_IMPERFECTION]),
    ("6.2.2.vpl", &["ndp.en1994.c-22.1", rows::SHEAR_BUCKLING]),
    ("6.2.2.4.vm-sagging", &["ndp.en1994.c-07.1", "ndp.en1994.c-22.1", rows::SHEAR_BUCKLING]),
    ("6.2.2.4.vm", &["ndp.en1994.c-08.1", "ndp.en1994.c-22.1", rows::SHEAR_BUCKLING]),
    ("6.4.ltb", &["ndp.en1994.c-02.1", "ndp.en1994.c-51.1", rows::LTB_IMPERFECTION]),
    ("6.6.5.5.spacing", &["ndp.en1994.c-20.1", rows::STUD_SPACING]),
    ("6.6.5.detailing", &["ndp.en1994.c-20.1"]),
    ("6.6.3.1.prd", &["ndp.en1994.c-03.1", "ndp.en1994.c-07.1", "ndp.en1994.c-16.1", "ndp.en1994.c-17.1", rows::STUD_STRENGTH]),
    ("6.6.2.perstud", &["ndp.en1994.c-16.1", "ndp.en1994.c-17.1", "ndp.en1994.c-18.1", rows::STUD_STRENGTH]),
    ("6.6.1.2.etamin", &["ndp.en1994.c-15.1", rows::CONNECTION_DEGREE, rows::STUD_STRENGTH]),
    ("6.6.6.vlrd", &["ndp.en1994.c-18.1", "ndp.en1994.c-19.2"]),
    ("7.2.2.stress", &["ndp.en1994.c-05.1", "ndp.en1994.c-06.1", "ndp.en1994.c-41.1"]),
    ("7.3.1.deflection", &["ndp.en1994.c-05.1", "ndp.en1994.c-06.1", "ndp.en1994.c-40.1"]),
    ("7.3.1.deflection-variable", &["ndp.en1994.c-06.1", "ndp.en1994.c-40.1", rows::VARIABLE_DEFLECTION]),
    ("7.4.crack", &["ndp.en1994.c-42.1", rows::BAR_SPACING, rows::REBAR_STRESS]),
    ("7.4.3.tension-stiffening", &["ndp.en1994.c-41.1", rows::REBAR_STRESS]),
    ("2.lm1", &["ndp.en1994.c-07.1", "ndp.en1994.c-22.1", rows::SHEAR_BUCKLING, rows::TRAFFIC_LANES]),
    ("6.7.1.scope", &["ndp.en1994.c-25.1", rows::COLUMN_WALL]),
    ("6.7.3.npl", &["ndp.en1994.c-26.1", "ndp.en1994.c-27.1"]),
    ("6.7.3.mn", &["ndp.en1994.c-29.1", "ndp.en1994.c-30.1"]),
    ("6.7.4.introduction", &["ndp.en1994.c-31.1"]),
    ("9.7.2.mrd", &["ndp.en1994.c-34.1"]),
    ("9.7.3.mk", &["ndp.en1994.c-35.1"]),
    ("9.7.5.vrd", &["ndp.en1994.c-37.1", rows::SLAB_SHEAR]),
    ("9.7.6.punching", &["ndp.en1994.c-37.1", rows::SLAB_SHEAR]),
    ("9.8.sls", &["ndp.en1994.c-39.1", rows::SLAB_THICKNESS, rows::SLAB_TOP_REINFORCEMENT]),
    ("1-2.4.2.insulation", &["ndp.en1994.c-46.1"]),
    ("1-2.4.3.theta", &["ndp.en1994.c-45.1", rows::CRITICAL_TEMPERATURE]),
    ("1-2.4.3.mfi", &["ndp.en1994.c-45.1"]),
    ("2.6.8.2.delta-sigma", &["ndp.en1994.c-50.1", rows::FATIGUE_DETAILS]),
    ("2.6.8.3.stud", &["ndp.en1994.c-53.1", rows::STUD_FATIGUE, rows::STUD_STRENGTH]),
    ("6.4.patch", &[rows::PATCH_RESISTANCE]),
    ("9.3.sheeting", &[rows::SHEETING_DEFLECTION]),
    ("1-2.slab.insulation", &[rows::SLAB_INSULATION]),
];

/// 🔖️ The [`BASIS`] of the check `id` (`en1994.<family>.<member>`).
pub fn basis_of(id: &str) -> &'static [&'static str] {
    let rest = id.strip_prefix("en1994.").unwrap_or(id);
    BASIS.iter().find(|(family, _)| rest.strip_prefix(family).is_some_and(|member| member.starts_with('.'))).map_or(&[], |(_, ids)| *ids)
}

pub fn head(annex: AnnexChoice, id: String, base: &str, section: &str, subject: SubjectRef, en: &str, de: &str) -> CheckBuilder {
    let part = match annex {
        AnnexChoice::En => format!("EN {base}"),
        AnnexChoice::De => format!("DIN EN {base}"),
    };
    let basis = basis_of(&id);
    CheckResult::assess(id, part, ClauseId::new(format!("EN {base}"), format!("§{section}"), section), subject, lc(en, de)).annex(annex).ndps(AnnexParams::ndps_of(base)).ndps(basis).ndp_reads()
}

pub fn first_load_action(actions: &[CharacteristicAction]) -> Option<&CharacteristicAction> {
    actions.iter().find(|a| a.kind == semio_s_artifact_norm_en1994_model::ActionKind::Imposed && a.q_area_pa.abs() > 1e-9).or_else(|| actions.iter().find(|a| a.q_area_pa.abs() > 1e-9))
}

pub fn load_remedy(owner: &str, prefix: &str, label: LocalizedCopy, actions: &[CharacteristicAction], factor: f64, en: &str, de: &str) -> Option<Remedy> {
    let a = first_load_action(actions)?;
    let cur = a.q_area_pa.abs();
    Some(Remedy::at_most(SubjectRef::new(owner, format!("{prefix}.actions[id={}].qAreaPa", a.id), label), dim(cur), dim(cur * factor.clamp(0.0, 1.0)), lc(en, de)))
}

/// 🔩️ The remedy that chooses another section: the heavier catalogue sections with which `utilisation` of this row is within its limit, each evaluated with all of its own numbers, or advice where none is enough.
pub fn section_choice(beam: &CompositeBeam, action: LocalizedCopy, utilisation: impl Fn(&CompositeBeam) -> f64) -> Remedy {
    let subject = SubjectRef::new(beam.id.clone(), format!("beams[id={}].steel.designation", beam.id), lc(format!("Composite beam {}", names::short(&beam.id)), format!("Verbundträger {}", names::short(&beam.id))));
    let holds = |designation: &String| utilisation(&CompositeBeam { steel: beam.steel.renamed(designation), ..beam.clone() }) <= 1.0;
    let options: Vec<String> = beam.steel.heavier_options().into_iter().filter(holds).collect();
    if options.is_empty() {
        Remedy::advisory(subject, lc("No heavier section of the catalogue (HEB300 to HEB700) is enough alone. Enter a larger section, shorten the span or reduce the actions.", "Kein schwereres Profil des Katalogs (HEB300 bis HEB700) genügt allein. Größeren Querschnitt eingeben, Stützweite verkürzen oder Einwirkungen verringern."))
    } else {
        Remedy::one_of(subject, options, action)
    }
}

pub fn m_to_q(m_nm: f64, span_m: f64, continuous: bool) -> f64 {
    m_nm * if continuous { 16.0 } else { 8.0 } / (span_m * span_m).max(1e-9)
}

/// 📉️ The document with the yield strength that holds for `beam`: above 40 mm the lower one of its thickest plate (EN 1993-1-1, Table 3.1).
pub fn with_plate_strength<'a>(document: &'a En1994Snapshot, beam: &CompositeBeam) -> std::borrow::Cow<'a, En1994Snapshot> {
    let strength = part_1_1::section_yield_pa(&SteelSection::resolve(&beam.steel), document.steel_f_y_pa);
    if strength == document.steel_f_y_pa { std::borrow::Cow::Borrowed(document) } else { std::borrow::Cow::Owned(En1994Snapshot { steel_f_y_pa: strength, ..document.clone() }) }
}

/// 📏️ Names a plate above 80 mm, for which Table 3.1 of EN 1993-1-1 has no strength.
pub fn beyond_plates(thickness_m: f64) -> Option<LocalizedCopy> {
    let limit = cat::YIELD_THICKNESS_M[1];
    (thickness_m > limit + 1e-9).then(|| lc(
        format!("Outside the range of our model: the steel is {:.0} mm thick, and Table 3.1 of EN 1993-1-1 gives a yield strength up to {:.0} mm only.", thickness_m * 1e3, limit * 1e3),
        format!("Außerhalb des Bereichs unseres Modells: Der Stahl ist {:.0} mm dick, Tabelle 3.1 von EN 1993-1-1 nennt eine Streckgrenze aber nur bis {:.0} mm.", thickness_m * 1e3, limit * 1e3),
    ))
}
