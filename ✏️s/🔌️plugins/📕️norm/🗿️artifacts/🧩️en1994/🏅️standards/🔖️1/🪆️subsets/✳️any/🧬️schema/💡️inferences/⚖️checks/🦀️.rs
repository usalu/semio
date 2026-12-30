//! ⚖️ EN 1994 compliance checks: the clause-by-clause verification behind the compliance report.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::AnnexChoice;

//#region 🔖️ComplianceHelpers
pub use semio_s_artifact_norm_en1994_checks_catalogue as catalogue;

#[path = "../../../🧭️spec-trace/🦀️.rs"]
pub mod spec_trace;
/// 📐️ Pure EN 1994 compliance helpers — geometry-derived resistances and clause checks.
use semio_s_plugin_norm_compliance::LocalizedCopy;
use semio_s_artifact_norm_en1994_model::{ActionKind, CompositeBeam, CompositeColumn, CompositeSlab};

/// 🇪️🇺️ National-annex NDPs for EN 1994.
/// Steel stability γ_M1: EN 1994-1-1 §2.4.1.2 → EN 1993-1-1 (EN recommended 1,00; DIN EN 1993-1-1/NA 1,10).
/// Bridge steel fatigue γ_Mf: EN 1994-2 §6.8.2 → EN 1993-1-9 Table 3.1 (EN recommended damage-tolerant
/// γ_Mf = 1,15); DIN EN 1993-1-9/NA adopts safe-life γ_Mf = 1,35 for bridges.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnnexParams {
    pub choice: AnnexChoice,
    pub gamma_v: f64,
    pub gamma_c: f64,
    pub gamma_s: f64,
    pub gamma_m0: f64,
    pub gamma_m1: f64,
    pub gamma_mf: f64,
}

impl AnnexParams {
    /// 🔖️ Registry ids (`ndp.en1993.*`, `ndp.en1994.*`) of the partial factors; a check cites the ones of the standard parts it rests on (see [`Self::ndps_of`]).
    pub const GAMMA_V: &'static str = "ndp.en1994.gamma-v";
    pub const GAMMA_C: &'static str = "ndp.en1994.gamma-c";
    pub const GAMMA_S: &'static str = "ndp.en1994.gamma-s";
    pub const GAMMA_M0: &'static str = "ndp.en1993.gamma-m0";
    pub const GAMMA_M1: &'static str = "ndp.en1993.gamma-m1";
    pub const GAMMA_MF: &'static str = "ndp.en1994.gamma-mf";

    /// 🔖️ Partial factors a check of the standard part `base` (for example `1992`, `1993-1-5`, `1994-1-1`, `1994-2`) rests on: EN 1990 and EN 1991 checks none, EN 1992 γ_C and γ_S, EN 1993 γ_M0 and γ_M1, the bridge part also γ_Mf, the composite part all but γ_Mf.
    pub fn ndps_of(base: &str) -> &'static [&'static str] {
        if base.starts_with("1990") || base.starts_with("1991") {
            &[]
        } else if base.starts_with("1992") {
            &[Self::GAMMA_C, Self::GAMMA_S]
        } else if base.starts_with("1993") {
            &[Self::GAMMA_M0, Self::GAMMA_M1]
        } else if base.starts_with("1994-2") {
            &[Self::GAMMA_V, Self::GAMMA_C, Self::GAMMA_S, Self::GAMMA_M0, Self::GAMMA_M1, Self::GAMMA_MF]
        } else {
            &[Self::GAMMA_V, Self::GAMMA_C, Self::GAMMA_S, Self::GAMMA_M0, Self::GAMMA_M1]
        }
    }

    /// 📖️ EN-recommended NDPs per EN 1994-1-1 §2.4.1.2 / EN 1994-2, read from the shared registry.
    pub fn en() -> Self {
        Self::for_annex(AnnexChoice::En)
    }

    /// 🇩️🇪️ DIN EN 1994-1-1/NA values of the shared registry; steel stability uses DIN EN 1993-1-1/NA γ_M1 = 1,10 and bridge fatigue the safe-life γ_Mf.
    pub fn de() -> Self {
        Self::for_annex(AnnexChoice::De)
    }

    pub fn for_annex(annex: AnnexChoice) -> Self {
        let n = |id: &str| semio_s_plugin_norm_compliance::ndp_number(id, annex);
        semio_s_plugin_norm_compliance::record_ndp_reads(|| Self { choice: annex, gamma_v: n(Self::GAMMA_V), gamma_c: n(Self::GAMMA_C), gamma_s: n(Self::GAMMA_S), gamma_m0: n(Self::GAMMA_M0), gamma_m1: n(Self::GAMMA_M1), gamma_mf: n(Self::GAMMA_MF) }).0
    }
}

fn lc(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

pub mod part_en1990 {
    use crate::*;
    use crate::catalogue::continuous::{self, Load, Stiffness};
    use crate::catalogue::SpanPosition;
    use semio_s_artifact_norm_en1994_model::{ActionStage, CharacteristicAction, ColumnAction};

    /// 📋 Design effects of an EN 1990 combination, each with its own governing leading action: span moment `m_nm` (sagging) and support moment `m_hog_nm` (hogging), the moments `m_rev_nm` and `m_hog_rev_nm` of the opposite sign at the same places under net uplift (all four ≥ 0), the largest shear force magnitude and the signed axial force. `combinations` holds the (span moment, support moment, shear) of every single combination for interaction checks.
    #[derive(Clone, Debug)]
    pub struct DesignEffects {
        pub m_nm: f64,
        pub m_hog_nm: f64,
        pub m_rev_nm: f64,
        pub m_hog_rev_nm: f64,
        pub v_n: f64,
        pub n_n: f64,
        pub combinations: Vec<[f64; 3]>,
        pub label_en: String,
        pub label_de: String,
    }

    impl Default for DesignEffects {
        fn default() -> Self {
            Self { m_nm: 0.0, m_hog_nm: 0.0, m_rev_nm: 0.0, m_hog_rev_nm: 0.0, v_n: 0.0, n_n: 0.0, combinations: Vec::new(), label_en: String::new(), label_de: String::new() }
        }
    }

    /// ⚖️ The EN 1990 partial and combination factors of the annex and the reliability class of the document from the registry (`ActionFactors`): K_FI scales γ_G and γ_Q.
    pub fn factors(annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> semio_s_plugin_norm_compliance::ActionFactors {
        semio_s_plugin_norm_compliance::ActionFactors::new(annex, reliability_class, semio_s_plugin_norm_compliance::DesignSituation::Persistent)
    }

    /// 🎚️ ψ₀ / ψ₁ / ψ₂ of an action from the registry rows `ndp.en1990.psi.*` (Table A1.1, identical for the recommended values and DIN EN 1990/NA): snow and wind by kind, construction loads by `construction_load`, imposed actions by category letter A–H; an unknown category takes the storage row E, the least favourable one ([`psi_known`]); permanent actions carry (1, 1, 1).
    pub fn psi_factors(kind: ActionKind, category: &str) -> (f64, f64, f64) {
        let key = match kind {
            ActionKind::Permanent => return (1.0, 1.0, 1.0),
            ActionKind::Snow => "snow",
            ActionKind::Wind => "wind",
            ActionKind::Construction => "construction_load",
            ActionKind::Imposed => category,
            ActionKind::Fatigue => "office",
        };
        let row = |annex: AnnexChoice| semio_s_plugin_norm_compliance::action_factors::psi_row_of_key(annex, semio_s_plugin_norm_compliance::action_factors::canonical_category(key)).or_else(|| semio_s_plugin_norm_compliance::action_factors::psi_row_of_key(annex, "storage")).map_or((1.0, 1.0, 1.0), semio_s_plugin_norm_compliance::action_factors::PsiRow::as_tuple);
        let (en, de) = (row(AnnexChoice::En), row(AnnexChoice::De));
        debug_assert_eq!(en, de, "ψ rows of {key} differ between the annexes; pass the annex");
        en
    }

    /// 🏷️ Whether the ψ factors of an action come from its own registry row.
    pub fn psi_known(kind: ActionKind, category: &str) -> bool {
        kind != ActionKind::Imposed || semio_s_plugin_norm_compliance::action_factors::psi_row_of_key(AnnexChoice::En, semio_s_plugin_norm_compliance::action_factors::canonical_category(category)).is_some()
    }

    /// 🔢️ γ_G,sup of the annex (registry row `ndp.en1990.gG_sup.str.A1` times K_FI).
    pub fn gamma_g(annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> f64 {
        factors(annex, reliability_class).gamma_g_sup()
    }

    /// 🔢️ γ_Q of the annex (registry row `ndp.en1990.gQ.str.A1` times K_FI).
    pub fn gamma_q(annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> f64 {
        factors(annex, reliability_class).gamma_q_building()
    }

    /// 🔥 ψ_fi for fire combination EN 1990 Eq. (6.11b) — EN/DE recommended 0.9 for offices (ψ₁) reduced; use 0.5 for category B ψ₂-like fire.
    pub fn psi_fi(kind: ActionKind, category: &str) -> f64 {
        let (_p0, p1, p2) = psi_factors(kind, category);
        if kind == ActionKind::Permanent { 1.0 } else { p1.max(p2) }
    }

    /// 📍️ Position of a concentrated force as a fraction of the span from the first support: `x_m / span` clamped to the span, 0.5 (mid-span) when `x_m` is unset.
    pub fn point_fraction(action: &CharacteristicAction, span_m: f64) -> f64 {
        if action.x_m > 0.0 && span_m > 1e-9 { (action.x_m / span_m).clamp(0.0, 1.0) } else { 0.5 }
    }

    /// 📐️ Characteristic internals (span moment, support moment, shear, axial force) of one action on the designed span of a simple or continuous beam; concentrated forces act at their position `xM` (0 = mid-span). Continuous spans (`continuous_2_span` / `end_span`, `interior_span` with the neighbour `adjacent_m`, `cantilever` whose `span_m` is the cantilever length) are solved by the shared mechanics statics (`catalogue::continuous::action_internals`), the equal-span end span reproducing 9qL²/128 / 49qL²/512, M_B = qL²/8, V_B = 5qL/8 and 5PL/32 / 13PL/64, 3PL/16, 11P/16 for mid-span forces.
    pub fn action_internals(action: &CharacteristicAction, span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64) -> (f64, f64, f64, f64) {
        let Some(load) = action_load(action, span_m, spacing_m) else {
            return (0.0, 0.0, 0.0, 0.0);
        };
        let position = crate::catalogue::span_position(support);
        if position == SpanPosition::Simple {
            return (load.simple_sagging(span_m), 0.0, load.simple_shear(span_m), 0.0);
        }
        let sign = load.total(span_m).signum();
        let forces = continuous::action_internals(position, span_m, adjacent_m, load.scaled(sign), action.kind == semio_s_artifact_norm_en1994_model::ActionKind::Permanent, Stiffness::uniform(1.0));
        (sign * forces.sagging, sign * forces.hogging, sign * forces.shear, 0.0)
    }

    /// 🏋️ The line load or concentrated force of an action on the designed span, `None` for an action without load.
    fn action_load(action: &CharacteristicAction, span_m: f64, spacing_m: f64) -> Option<Load> {
        let q = action.q_area_pa * spacing_m;
        if q.abs() > 1e-12 {
            Some(Load::Udl(q))
        } else if action.f_k_n.abs() > 1.0 {
            Some(Load::Point(action.f_k_n, point_fraction(action, span_m)))
        } else {
            None
        }
    }

    /// 🪜️ Design internals (span moment, support moment, shear, axial force) of a permanent action in the fundamental combination: on continuous spans it is individual per span and takes γG,sup where unfavourable and γG,inf on the other spans (EN 1990 A1.3.1, shared `continuous::permanent_internals`); a simple span has one factor γG,sup.
    pub fn design_permanent_internals(action: &CharacteristicAction, span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> (f64, f64, f64, f64) {
        let position = crate::catalogue::span_position(support);
        let Some(load) = action_load(action, span_m, spacing_m) else {
            return (0.0, 0.0, 0.0, 0.0);
        };
        let fac = factors(annex, reliability_class);
        if position == SpanPosition::Simple {
            let g = fac.gamma_g_sup();
            return (g * load.simple_sagging(span_m), 0.0, g * load.simple_shear(span_m), 0.0);
        }
        let span_factors = semio_s_plugin_norm_mechanics::SpanFactors { gamma_g: fac.gamma_g_sup(), gamma_g_inf: fac.gamma_g_inf(), gamma_q: fac.gamma_q_building() };
        let sign = load.total(span_m).signum();
        let forces = continuous::permanent_internals(position, span_m, adjacent_m, load.scaled(sign), Stiffness::uniform(1.0), &span_factors);
        (sign * forces.sagging, sign * forces.hogging, sign * forces.shear, 0.0)
    }

    /// 🎛️ One variable load of a combination: the source it belongs to, its (ψ₀, ψ₁, ψ₂), whether they come from its own category, and its characteristic span moment, support moment, shear and axial force. Loads of one source are one action and lead together, but each of them may be left out.
    pub struct VariableAction<'a> {
        pub id: &'a str,
        pub source: String,
        pub psi: (f64, f64, f64),
        pub known: bool,
        pub effects: [f64; 4],
    }

    /// 🧱️ One permanent action of a combination: its factored effects where it is unfavourable (γ_G,sup) and where it relieves (γ_G,inf).
    pub struct PermanentAction {
        pub unfavourable: [f64; 4],
        pub relieving: [f64; 4],
    }

    /// 🌱️ Source of a variable load: imposed loads by category, snow, wind and construction loads by kind.
    pub fn action_source(kind: ActionKind, category: &str) -> String {
        if kind == ActionKind::Imposed { format!("{kind:?}/{}", semio_s_plugin_norm_compliance::action_factors::canonical_category(category)) } else { format!("{kind:?}") }
    }

    /// 🥇️ `None` (no variable action) and every distinct source once, as the possible leading actions.
    fn leading_sources<'a>(sources: impl Iterator<Item = &'a str>) -> Vec<Option<&'a str>> {
        let mut leads = vec![None];
        for source in sources {
            if !leads.contains(&Some(source)) {
                leads.push(Some(source));
            }
        }
        leads
    }

    /// 🏷️ The ids of the loads of a leading source, joined for the name of the combination.
    fn lead_name<'a>(lead: Option<&str>, loads: impl Iterator<Item = (&'a str, &'a str)>) -> Option<String> {
        lead.map(|source| loads.filter(|(_, s)| *s == source).map(|(id, _)| id).collect::<Vec<_>>().join(" + "))
    }

    /// ⚖️ (leading, accompanying) weight of a variable action in the combination `mode`.
    fn variable_weights(mode: &str, gamma_q: f64, psi: (f64, f64, f64)) -> (f64, f64) {
        match mode {
            "uls" | "uls_construction" => (gamma_q, gamma_q * psi.0),
            "sls_char" => (1.0, psi.0),
            "sls_qp" => (psi.2, psi.2),
            _ => (psi.1, psi.2),
        }
    }

    /// 🏷️ English and German name of a combination led by `lead`, or of the permanent actions alone.
    fn combination_names(mode: &str, stage: ActionStage, lead: Option<&str>) -> (String, String) {
        match (mode, lead) {
            ("uls" | "uls_construction", None) => (format!("ULS 6.10 ({stage}, G only)"), format!("GZT 6.10 ({}, nur G)", crate::german::stage(stage))),
            ("uls" | "uls_construction", Some(id)) => (format!("ULS Eq. 6.10 ({stage}, leading {id})"), format!("GZT Gl. 6.10 ({}, führend {id})", crate::german::stage(stage))),
            ("sls_char", None) => ("SLS characteristic".into(), "GZG charakteristisch".into()),
            ("sls_char", Some(id)) => (format!("SLS characteristic (leading {id})"), format!("GZG charakteristisch (führend {id})")),
            ("sls_freq", None) => ("SLS frequent".into(), "GZG häufig".into()),
            ("sls_freq", Some(id)) => (format!("SLS frequent ψ₁ (leading {id})"), format!("GZG häufig ψ₁ (führend {id})")),
            ("sls_qp", _) => ("SLS quasi-permanent".into(), "GZG quasi-ständig".into()),
            ("fire", None) => ("Fire Eq. 6.11b".into(), "Brand Gl. 6.11b".into()),
            ("fire", Some(id)) => (format!("Fire ψ₁,₁ (leading {id})"), format!("Brand ψ₁,₁ (führend {id})")),
            _ => (mode.into(), mode.into()),
        }
    }

    /// 🔀️ Totals of every combination `mode` in one direction (`sign` 1: largest, −1: smallest values), one per leading source. Per effect a permanent action takes its unfavourable or its relieving value, and a relieving variable load is left out, also an accompanying one.
    pub fn combination_totals(permanents: &[PermanentAction], variables: &[VariableAction<'_>], gamma_q: f64, mode: &str, sign: f64) -> Vec<(Option<String>, [f64; 4])> {
        let worst = |a: f64, b: f64| sign * (sign * a).max(sign * b);
        leading_sources(variables.iter().map(|a| a.source.as_str()))
            .into_iter()
            .map(|lead| {
                let total = std::array::from_fn(|k| {
                    let fixed: f64 = permanents.iter().map(|g| worst(g.unfavourable[k], g.relieving[k])).sum();
                    let moving: f64 = variables
                        .iter()
                        .filter(|_| lead.is_some())
                        .map(|a| {
                            let (leading, accompanying) = variable_weights(mode, gamma_q, a.psi);
                            worst(if lead == Some(a.source.as_str()) { leading } else { accompanying } * a.effects[k], 0.0)
                        })
                        .sum();
                    fixed + moving
                });
                (lead_name(lead, variables.iter().map(|a| (a.id, a.source.as_str()))), total)
            })
            .collect()
    }

    /// 📈️ The EN 1990 combination `mode` of the permanent and variable actions ([`combination_totals`]). Each effect takes its own largest value, because different leading actions can govern moment, shear and axial force. The combination with the largest total demand names the result.
    fn combined(permanents: &[PermanentAction], variables: &[VariableAction<'_>], gamma_q: f64, stage: ActionStage, mode: &str) -> DesignEffects {
        let [down, up] = [1.0, -1.0].map(|sign| combination_totals(permanents, variables, gamma_q, mode, sign));
        let peak: [f64; 4] = std::array::from_fn(|k| down.iter().map(|(_, e)| e[k]).fold(0.0, f64::max));
        let reversed: [f64; 4] = std::array::from_fn(|k| up.iter().map(|(_, e)| -e[k]).fold(0.0, f64::max));
        let demand = |e: &[f64; 4]| (0..4).map(|k| e[k].max(0.0) / peak[k].max(f64::MIN_POSITIVE)).sum::<f64>();
        let (_, lead) = down.iter().fold((0.0, None), |(best, lead), (id, e)| if demand(e) >= best { (demand(e), id.as_deref()) } else { (best, lead) });
        let (mut label_en, mut label_de) = combination_names(mode, stage, lead);
        let unknown: Vec<&str> = variables.iter().filter(|a| !a.known).map(|a| a.id).collect();
        if !unknown.is_empty() {
            label_en.push_str(&format!("; load category of {} unknown, ψ of storage areas (E) used", unknown.join(", ")));
            label_de.push_str(&format!("; Nutzungskategorie von {} unbekannt, ψ für Lagerflächen (E) verwendet", unknown.join(", ")));
        }
        DesignEffects {
            m_nm: peak[0],
            m_hog_nm: peak[1],
            m_rev_nm: reversed[0],
            m_hog_rev_nm: reversed[1],
            v_n: peak[2].max(reversed[2]),
            n_n: if reversed[3] > peak[3] { -reversed[3] } else { peak[3] },
            combinations: down.iter().map(|(_, e)| [e[0].max(0.0), e[1].max(0.0), e[2].max(0.0)]).collect(),
            label_en,
            label_de,
        }
    }

    /// 🔨️ Largest design force F_Ed [N] of the concentrated slab forces of one stage: forces closer together than `footprint_m` in both directions share one loaded area and are combined by EN 1990 Eq. 6.10; an uplift force relieves a downward one.
    pub fn concentrated_force_n(slab: &semio_s_artifact_norm_en1994_model::CompositeSlab, footprint_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> f64 {
        use semio_s_artifact_norm_en1994_model::{ActionKind, SlabAction};
        let (fac, g_q) = (factors(annex, reliability_class), gamma_q(annex, reliability_class));
        let at = |a: &SlabAction| (point_fraction(&CharacteristicAction::from(a), slab.span_m) * slab.span_m, a.y_m);
        let forces: Vec<&SlabAction> = slab.actions.iter().filter(|a| a.f_k_n.abs() > 1.0 && a.kind != ActionKind::Fatigue).collect();
        [ActionStage::Construction, ActionStage::Composite]
            .into_iter()
            .flat_map(|stage| {
                let staged: Vec<&SlabAction> = forces.iter().copied().filter(|a| a.stage == stage || a.stage == ActionStage::Any).collect();
                staged
                    .iter()
                    .map(|anchor| {
                        let (x, y) = at(anchor);
                        let area = staged.iter().filter(|a| (at(a).0 - x).abs() < footprint_m && (at(a).1 - y).abs() < footprint_m);
                        let (permanent, variable): (Vec<&SlabAction>, Vec<&SlabAction>) = area.copied().partition(|a| a.kind == ActionKind::Permanent);
                        let fixed: Vec<PermanentAction> = permanent.iter().map(|a| PermanentAction { unfavourable: [0.0, 0.0, 0.0, fac.gamma_g_sup() * a.f_k_n], relieving: [0.0, 0.0, 0.0, fac.gamma_g_inf() * a.f_k_n] }).collect();
                        let rows: Vec<VariableAction<'_>> = variable.iter().map(|a| VariableAction { id: &a.id, source: action_source(a.kind, &a.category), psi: psi_factors(a.kind, &a.category), known: psi_known(a.kind, &a.category), effects: [0.0, 0.0, 0.0, a.f_k_n] }).collect();
                        combined(&fixed, &rows, g_q, stage, "uls").n_n.abs()
                    })
                    .collect::<Vec<_>>()
            })
            .fold(0.0, f64::max)
    }

    /// 🧊️ Whether an action is an entered own weight of `category` that acts while the concrete is placed.
    fn is_placed_weight(a: &semio_s_artifact_norm_en1994_model::SlabAction, category: &str) -> bool {
        use semio_s_artifact_norm_en1994_model::ActionKind;
        a.category == category && a.kind == ActionKind::Permanent && matches!(a.stage, ActionStage::Construction | ActionStage::Any) && a.q_area_pa > 1e-12
    }

    /// 🧊️ Entered own weight [N/m²] of `category` (`wet_concrete`, `self_sheeting`) that acts while the concrete is placed.
    pub fn placed_weight_pa(slab: &semio_s_artifact_norm_en1994_model::CompositeSlab, category: &str) -> f64 {
        slab.actions.iter().filter(|a| is_placed_weight(a, category)).map(|a| a.q_area_pa).sum()
    }

    /// 👷️ Whether a variable area load acts while the concrete is placed.
    pub fn has_construction_load(slab: &semio_s_artifact_norm_en1994_model::CompositeSlab) -> bool {
        use semio_s_artifact_norm_en1994_model::ActionKind;
        slab.actions.iter().any(|a| !matches!(a.kind, ActionKind::Permanent | ActionKind::Fatigue) && (matches!(a.stage, ActionStage::Construction | ActionStage::Any) || a.kind == ActionKind::Construction) && a.q_area_pa.abs() > 1e-12)
    }

    /// 🏗️ Design moment [N·m/m] of the sheeting as formwork on a simple span (EN 1994-1-1 9.3.2): the own weight and the permanent construction-stage actions with γ_G, the construction loads with γ_Q, an assumed 0.75 kN/m² where no area load is entered; relieving permanent actions take γ_G,inf and relieving variable ones are left out. `own_pa` is the computed weight of wet concrete and sheeting. Entered rows of category `wet_concrete` are the computed wet concrete and count once.
    pub fn sheeting_construction_moment_nm_per_m(slab: &semio_s_artifact_norm_en1994_model::CompositeSlab, own_pa: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> f64 {
        use semio_s_artifact_norm_en1994_model::{ActionKind, SupportCondition};
        let simple = |a: &CharacteristicAction| action_internals(a, slab.span_m, 0.0, SupportCondition::SimplySupported, 1.0).0;
        let staged: Vec<CharacteristicAction> = slab.actions.iter().filter(|a| !is_placed_weight(a, "wet_concrete")).map(CharacteristicAction::from).filter(|a| a.kind != ActionKind::Fatigue && (matches!(a.stage, ActionStage::Construction | ActionStage::Any) || a.kind == ActionKind::Construction)).collect();
        let (permanent, variable): (Vec<_>, Vec<_>) = staged.into_iter().partition(|a| a.kind == ActionKind::Permanent);
        let floor = if has_construction_load(slab) { 0.0 } else { crate::catalogue::constants::ASSUMED_CONSTRUCTION_LOAD_PA * slab.span_m.powi(2) / 8.0 };
        let fac = factors(annex, reliability_class);
        let fixed = permanent.iter().map(simple).map(|m| (fac.gamma_g_sup() * m).max(fac.gamma_g_inf() * m)).sum::<f64>();
        fac.gamma_g_sup() * own_pa * slab.span_m.powi(2) / 8.0 + fixed + fac.gamma_q_building() * (floor + variable.iter().map(simple).map(|m| m.max(0.0)).sum::<f64>())
    }

    /// 🏛️ One EN 1990 combination of a column: axial force (compression positive) and moment that act together, with the permanent share of the axial force.
    #[derive(Clone, Debug)]
    pub struct ColumnForces {
        pub n_n: f64,
        pub m_nm: f64,
        pub n_permanent_n: f64,
        pub label_en: String,
        pub label_de: String,
    }

    /// 🧭️ Sums of the `parts` (axial force, moment, permanent axial force) that are extreme in the N–M plane: for every direction the parts pointing along it act, the others are left out. A convex resistance is always governed by one of these corners.
    fn corner_sums(parts: &[[f64; 3]]) -> Vec<[f64; 3]> {
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        let mut turns: Vec<f64> = parts.iter().filter(|p| p[0] != 0.0 || p[1] != 0.0).flat_map(|p| [p[1].atan2(p[0]) + FRAC_PI_2, p[1].atan2(p[0]) + FRAC_PI_2 + PI]).map(|t| t.rem_euclid(TAU)).collect();
        turns.sort_by(f64::total_cmp);
        turns.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
        let Some(first) = turns.first().copied() else { return vec![[0.0; 3]] };
        turns.push(first + TAU);
        turns
            .windows(2)
            .map(|w| {
                let (sin, cos) = (0.5 * (w[0] + w[1])).sin_cos();
                parts.iter().filter(|p| p[0] * cos + p[1] * sin > 0.0).fold([0.0; 3], |t, p| std::array::from_fn(|k| t[k] + p[k]))
            })
            .collect()
    }

    /// 🏛️ Every governing (N, M) pair of the composite stage in the combination `mode` (`uls`, `fire`): each source leads once ([`action_source`]); relieving variable loads are left out and permanent actions take γ_G,sup or γ_G,inf, so a small axial force with a large moment is covered.
    pub fn column_combinations(actions: &[ColumnAction], annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, mode: &str) -> Vec<ColumnForces> {
        use semio_s_artifact_norm_en1994_model::ActionKind;
        let fac = factors(annex, reliability_class);
        let (sup, inf) = if mode == "uls" { (fac.gamma_g_sup(), fac.gamma_g_inf()) } else { (1.0, 1.0) };
        let staged = || actions.iter().filter(|a| matches!(a.stage, ActionStage::Composite | ActionStage::Any));
        let permanent: Vec<&ColumnAction> = staged().filter(|a| a.kind == ActionKind::Permanent).collect();
        let variable: Vec<&ColumnAction> = staged().filter(|a| matches!(a.kind, ActionKind::Imposed | ActionKind::Snow | ActionKind::Wind | ActionKind::Construction)).collect();
        let base = permanent.iter().fold([0.0; 3], |t, a| [t[0] + inf * a.n_k_n, t[1] + inf * a.m_k_nm, t[2] + inf * a.n_k_n]);
        let extra: Vec<[f64; 3]> = permanent.iter().map(|a| [(sup - inf) * a.n_k_n, (sup - inf) * a.m_k_nm, (sup - inf) * a.n_k_n]).collect();
        let sources: Vec<String> = variable.iter().map(|a| action_source(a.kind, &a.category)).collect();
        leading_sources(sources.iter().map(String::as_str))
            .into_iter()
            .flat_map(|lead| {
                let moving = variable.iter().zip(&sources).filter(|_| lead.is_some()).map(|(a, source)| {
                    let (leading, accompanying) = variable_weights(mode, fac.gamma_q_building(), psi_factors(a.kind, &a.category));
                    let w = if lead == Some(source.as_str()) { leading } else { accompanying };
                    [w * a.n_k_n, w * a.m_k_nm, 0.0]
                });
                let parts: Vec<[f64; 3]> = extra.iter().copied().chain(moving).collect();
                let (label_en, label_de) = combination_names(mode, ActionStage::Composite, lead_name(lead, variable.iter().zip(&sources).map(|(a, source)| (a.id.as_str(), source.as_str()))).as_deref());
                corner_sums(&parts).into_iter().map(move |s| ColumnForces { n_n: base[0] + s[0], m_nm: base[1] + s[1], n_permanent_n: base[2] + s[2], label_en: label_en.clone(), label_de: label_de.clone() }).collect::<Vec<_>>()
            })
            .collect()
    }

    /// 🏛️ Largest axial force (signed) and largest moment magnitude of a column, each from its own combination; interaction checks use [`column_combinations`].
    fn accumulate_column(actions: &[ColumnAction], annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, mode: &str) -> DesignEffects {
        let all = column_combinations(actions, annex, reliability_class, mode);
        let peak = |of: fn(&ColumnForces) -> f64| all.iter().max_by(|a, b| of(a).abs().total_cmp(&of(b).abs()));
        let (axial, bending) = (peak(|c| c.n_n), peak(|c| c.m_nm));
        DesignEffects { n_n: axial.map_or(0.0, |c| c.n_n), m_nm: bending.map_or(0.0, |c| c.m_nm.abs()), label_en: axial.map_or_else(String::new, |c| c.label_en.clone()), label_de: axial.map_or_else(String::new, |c| c.label_de.clone()), ..Default::default() }
    }

    pub fn uls_column(actions: &[ColumnAction], annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate_column(actions, annex, reliability_class, "uls")
    }

    pub fn fire_column(actions: &[ColumnAction], annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate_column(actions, annex, reliability_class, "fire")
    }

    /// 📈️ Effects of the actions of one stage in the combination `mode`. A relieving concentrated force counts as zero, because its peak need not coincide with the governing section.
    fn accumulate(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, stage: semio_s_artifact_norm_en1994_model::ActionStage, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, mode: &str) -> DesignEffects {
        let g_q = gamma_q(annex, reliability_class);
        let staged: Vec<_> = actions.iter().filter(|a| a.stage == stage || a.stage == semio_s_artifact_norm_en1994_model::ActionStage::Any).collect();
        let permanents: Vec<_> = staged.iter().copied().filter(|a| a.kind == semio_s_artifact_norm_en1994_model::ActionKind::Permanent).collect();
        let variables: Vec<_> = staged.iter().copied().filter(|a| matches!(a.kind, semio_s_artifact_norm_en1994_model::ActionKind::Imposed | semio_s_artifact_norm_en1994_model::ActionKind::Snow | semio_s_artifact_norm_en1994_model::ActionKind::Wind | semio_s_artifact_norm_en1994_model::ActionKind::Construction)).collect();

        let ultimate = matches!(mode, "uls" | "uls_construction");
        let inf = if ultimate { factors(annex, reliability_class).gamma_g_inf() } else { 1.0 };
        let fixed: Vec<PermanentAction> = permanents
            .iter()
            .map(|a| {
                let plain: [f64; 4] = action_internals(a, span_m, adjacent_m, support, spacing_m).into();
                let unfavourable = if ultimate { design_permanent_internals(a, span_m, adjacent_m, support, spacing_m, annex, reliability_class).into() } else { plain };
                PermanentAction { unfavourable, relieving: if a.q_area_pa.abs() * spacing_m > 1e-12 { plain.map(|e| inf * e) } else { [0.0; 4] } }
            })
            .collect();
        let rows: Vec<VariableAction<'_>> = variables.iter().map(|a| VariableAction { id: &a.id, source: action_source(a.kind, &a.category), psi: psi_factors(a.kind, &a.category), known: psi_known(a.kind, &a.category), effects: action_internals(a, span_m, adjacent_m, support, spacing_m).into() }).collect();
        combined(&fixed, &rows, g_q, stage, mode)
    }

    pub fn uls_composite(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, semio_s_artifact_norm_en1994_model::ActionStage::Composite, annex, reliability_class, "uls")
    }
    pub fn uls_construction(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, semio_s_artifact_norm_en1994_model::ActionStage::Construction, annex, reliability_class, "uls_construction")
    }
    pub fn sls_characteristic(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, semio_s_artifact_norm_en1994_model::ActionStage::Composite, annex, reliability_class, "sls_char")
    }
    pub fn sls_frequent(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, semio_s_artifact_norm_en1994_model::ActionStage::Composite, annex, reliability_class, "sls_freq")
    }
    pub fn sls_quasi_permanent(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, semio_s_artifact_norm_en1994_model::ActionStage::Composite, annex, reliability_class, "sls_qp")
    }
    /// 🧮 Effects of one stage under an SLS or fire combination mode (`sls_char`, `sls_freq`, `sls_qp`, `fire`).
    pub fn stage_effects(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, stage: semio_s_artifact_norm_en1994_model::ActionStage, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, mode: &str) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, stage, annex, reliability_class, mode)
    }
    pub fn fire_combination(actions: &[CharacteristicAction], span_m: f64, adjacent_m: f64, support: semio_s_artifact_norm_en1994_model::SupportCondition, spacing_m: f64, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> DesignEffects {
        accumulate(actions, span_m, adjacent_m, support, spacing_m, semio_s_artifact_norm_en1994_model::ActionStage::Composite, annex, reliability_class, "fire")
    }
}

pub mod part_1_1 {
    use crate::*;
    use crate::catalogue as cat;
    use semio_s_artifact_norm_en1994_model::SteelSection;

    /// 📐️ Effective width b_eff [m] per EN 1994-1-1 §5.4.1.2: `b0` is the distance between the outer connector rows, both half-widths equal half the beam spacing.
    pub fn effective_width_m(span_m: f64, b0_m: f64, beam_spacing_m: f64) -> f64 {
        cat::effective_width_m(span_m, b0_m, beam_spacing_m / 2.0, beam_spacing_m / 2.0, false)
    }

    /// 🧱 Plate model of a resolved steel section. Where the entered area or plastic modulus is below the one of the plates, all plates keep their thickness in the flanges and lose width, and the web loses thickness, by the smaller share.
    pub fn isection(steel: &SteelSection) -> cat::ISection {
        let share = steel.share_of_plates();
        let plates = plate_section(steel);
        if share >= 1.0 { plates } else { cat::ISection { b: share * plates.b, tw: share * plates.tw, a: 0.0, ..plates } }
    }

    /// 🧱 Plate model of a resolved steel section with its full plates, for forces a connection has to transfer.
    pub fn plate_section(steel: &SteelSection) -> cat::ISection {
        cat::ISection { h: steel.height_m, b: steel.width_m, tf: steel.tf_m, tw: steel.tw_m, a: steel.a_m2, i_y: steel.i_y_m4 }
    }

    /// 🧱 Concrete height above the ribs h_c [m] (at least 40 mm).
    pub fn concrete_height_m(beam: &CompositeBeam) -> f64 {
        (beam.slab_thickness_m - beam.sheeting.height_m).max(0.04)
    }

    /// 🧱 Stress-block resistance for a concrete force `nc_n` (cl. 6.2.1.3).
    pub fn stress_block(beam: &CompositeBeam, b_eff_m: f64, f_y_pa: f64, annex: AnnexChoice, nc_n: f64) -> cat::Plastic {
        let p = AnnexParams::for_annex(annex);
        cat::plastic_sagging(&isection(&beam.steel), f_y_pa / p.gamma_m0, beam.slab_thickness_m, b_eff_m, concrete_height_m(beam), cat::fcc_beam_pa(beam.concrete_f_ck_pa, p.gamma_c), nc_n)
    }

    /// 📐️ Steel plastic moment M_pl,a [N·m].
    pub fn steel_plastic_moment_nm(w_pl_y_m3: f64, f_y_pa: f64, gamma_m0: f64) -> f64 {
        w_pl_y_m3 * f_y_pa / gamma_m0
    }

    /// 📐️ Full composite plastic sagging moment M_pl,Rd [N·m] from the plastic stress blocks (cl. 6.2.1.2).
    pub fn full_plastic_moment_nm(beam: &CompositeBeam, b_eff_m: f64, f_y_pa: f64, annex: AnnexChoice) -> f64 {
        stress_block(beam, b_eff_m, f_y_pa, annex, f64::INFINITY).m_nm
    }

    /// 📐️ Full-connection concrete force N_cf = min(N_pl,a, 0.85·f_cd·b_eff·h_c) [N] of the full plates: a smaller entered area or modulus must not raise the degree of connection.
    pub fn n_cf_n(beam: &CompositeBeam, b_eff_m: f64, f_y_pa: f64, annex: AnnexChoice) -> f64 {
        let p = AnnexParams::for_annex(annex);
        cat::plastic_full(&plate_section(&beam.steel), f_y_pa / p.gamma_m0, beam.slab_thickness_m, b_eff_m, concrete_height_m(beam), cat::fcc_beam_pa(beam.concrete_f_ck_pa, p.gamma_c)).nc_n
    }

    /// 📐️ Partial-connection plastic moment by linear interpolation M_a + η·(M_pl,Rd − M_a) (§6.2.1.3).
    pub fn plastic_moment_partial_nm(m_pla_nm: f64, m_pl_rd_nm: f64, eta: f64) -> f64 {
        cat::plastic_linear(m_pla_nm, m_pl_rd_nm, eta)
    }

    /// 📐️ Stud α per EN 1994-1-1 §6.6.3.1(1).
    pub fn stud_alpha(h_sc_m: f64, d_m: f64) -> f64 {
        let ratio = h_sc_m / d_m;
        if ratio > 4.0 { 1.0 } else { 0.2 * (ratio + 1.0) }
    }

    /// 📐️ Representative headed stud design resistance P_Rd [N] per EN 1994-1-1 §6.6.3.1 and §6.6.4: the mean over the studs inside the designed span (0 without studs).
    pub fn connector_resistance_n(studs: &crate::part_studs::BeamStuds) -> f64 {
        studs.mean_resistance_n()
    }

    /// 📐️ Required studs per half span for full shear connection (0 without studs).
    pub fn n_f_req(beam: &CompositeBeam, studs: &crate::part_studs::BeamStuds, b_eff_m: f64, f_y_pa: f64, annex: AnnexChoice) -> u32 {
        let p_rd = connector_resistance_n(studs);
        if p_rd <= 1.0 { 0 } else { (n_cf_n(beam, b_eff_m, f_y_pa, annex) / p_rd).ceil() as u32 }
    }

    /// 📐️ Degree of shear connection η = n_f / n_f,req.
    pub fn shear_connection_degree(n_f: u32, n_f_req: u32) -> f64 {
        if n_f_req == 0 { 1.0 } else { n_f as f64 / n_f_req as f64 }
    }

    /// 📐️ Degree of shear connection from the persisted studs: min(1, resistance of the weaker half span beside the bar forces `supports` / N_c,f), the single source of η for checks and scene.
    pub fn declared_shear_connection_degree(studs: &crate::part_studs::BeamStuds, supports: &crate::part_studs::SupportForces, n_cf_n: f64) -> f64 {
        degree_from_capacity(studs.span_capacity_n(supports), n_cf_n)
    }

    /// 📐️ η = min(1, Σ P_Rd / N_c,f) for the connection capacity `capacity_n` of a half span.
    pub fn degree_from_capacity(capacity_n: f64, n_cf_n: f64) -> f64 {
        (capacity_n / n_cf_n.max(1.0)).min(1.0)
    }

    /// 📐️ η_min per EN 1994-1-1 §6.6.1.2 for equal flanges and ductile studs.
    pub fn min_shear_connection_degree(span_m: f64, f_y_pa: f64) -> f64 {
        cat::eta_min(span_m, f_y_pa, true)
    }

    /// 📐️ Vertical shear resistance of the steel section V_pl,a,Rd [N] (§6.2.2).
    pub fn vertical_shear_resistance_n(beam: &CompositeBeam, f_y_pa: f64, annex: AnnexChoice) -> f64 {
        let p = AnnexParams::for_annex(annex);
        beam.steel.a_v_m2 * (plate_yield_pa(&beam.steel, beam.steel.tw_m, f_y_pa) / 3.0_f64.sqrt()) / p.gamma_m0
    }

    /// 📐️ Welded section, which is every one that is not exactly a catalogue section: buckling curves c/d instead of a/b.
    pub fn is_welded(beam: &CompositeBeam) -> bool {
        SteelSection::from_catalogue(&beam.steel.designation) != Some(beam.steel.clone())
    }

    /// 📉️ The yield strength [Pa] of a resolved section for the entered one: above 40 mm the lower value of the thickest plate holds for the whole section (EN 1993-1-1, Table 3.1).
    pub fn section_yield_pa(steel: &SteelSection, entered_pa: f64) -> f64 {
        if steel.thickest_plate_m() > cat::YIELD_THICKNESS_M[0] + 1e-9 { cat::thick_yield_pa(entered_pa) } else { entered_pa }
    }

    /// 📈️ The strength [Pa] behind the limits of a plate `plate_m` thick in a section with [`section_yield_pa`] `f_y_pa`: a thin plate beside a thick one keeps the full strength of its grade, which makes its limits stricter.
    pub fn plate_yield_pa(steel: &SteelSection, plate_m: f64, f_y_pa: f64) -> f64 {
        let limit = cat::YIELD_THICKNESS_M[0] + 1e-9;
        if steel.thickest_plate_m() > limit && plate_m <= limit { cat::thin_yield_pa(f_y_pa) } else { f_y_pa }
    }

    fn plate_eps(steel: &SteelSection, plate_m: f64, f_y_pa: f64) -> f64 {
        (235e6 / plate_yield_pa(steel, plate_m, f_y_pa).max(1.0)).sqrt()
    }

    /// 📐️ Section modulus for the LTB reference moment: W_pl for class 1/2, W_el for class 3.
    pub fn ltb_modulus_m3(beam: &CompositeBeam, f_y_pa: f64) -> f64 {
        if section_class(&beam.steel, f_y_pa) <= 2 { beam.steel.w_pl_y_m3 } else { isection(&beam.steel).w_el() }
    }

    /// 📐️ Elastic critical moment of the bare steel beam over the LTB length and the resulting M_b,Rd [N·m] (construction stage).
    pub fn ltb_moment_resistance_nm(beam: &CompositeBeam, f_y_pa: f64, annex: AnnexChoice) -> f64 {
        let p = AnnexParams::for_annex(annex);
        let sec = isection(&beam.steel);
        let mcr = cat::mcr_bare(&sec, beam.ltb_length_m.max(0.05));
        let w = ltb_modulus_m3(beam, f_y_pa);
        let (_, chi) = cat::chi_lt(w * f_y_pa, mcr, sec.h / sec.b, is_welded(beam));
        chi * w * f_y_pa / p.gamma_m1
    }

    /// 📐️ Cracked transverse slab stiffness I_2 per metre from the transverse reinforcement (lever 0.8·d).
    pub fn slab_i2_m4_per_m(beam: &CompositeBeam) -> f64 {
        let d = (concrete_height_m(beam) - 0.03).max(0.02);
        beam.transverse_as_m2_per_m * (0.8 * d).powi(2)
    }

    /// 📐️ Inverted U-frame M_cr and M_b,Rd [N·m] for the hogging region (EN 1994-1-1 §6.4.2): returns (M_cr, λ_LT, χ_LT, M_b,Rd).
    pub fn ltb_hogging(beam: &CompositeBeam, f_y_pa: f64, annex: AnnexChoice) -> (f64, f64, f64, f64) {
        let p = AnnexParams::for_annex(annex);
        let sec = isection(&beam.steel);
        let ks = cat::uframe_ks(slab_i2_m4_per_m(beam), beam.spacing_m, &sec, 2.0);
        let mcr = cat::mcr_uframe(&sec, beam.ltb_length_m.max(0.05), ks);
        let w = ltb_modulus_m3(beam, f_y_pa);
        let (lam, chi) = cat::chi_lt(w * f_y_pa, mcr, sec.h / sec.b, is_welded(beam));
        (mcr, lam, chi, chi * w * f_y_pa / p.gamma_m1)
    }

    /// 📐️ Modular ratio n_L = E_a/E_cm·(1 + ψ_L·φ) with ψ_L = 1.1 for permanent actions (§5.4.2.2).
    pub fn modular_ratio_long_term(e_cm_pa: f64, phi: f64) -> f64 {
        cat::modular_ratio(e_cm_pa, cat::constants::PSI_L_PERMANENT, phi)
    }

    /// 📐️ EN 1994-1-1 §6.6.5.5 — minimum stud spacing factor × diameter.
    pub const STUD_SPACING_MIN_DIAMETER_FACTOR: f64 = 5.0;

    /// 📐️ Minimum / maximum longitudinal stud spacing [m] per EN 1994-1-1 §6.6.5.5 for studs of the shank diameter `diameter_m`.
    pub fn stud_spacing_limits_m(beam: &CompositeBeam, diameter_m: f64) -> (f64, f64) {
        let h_c = concrete_height_m(beam);
        let (factor, limit) = cat::stud_spacing_maximum();
        let s_max = (factor * h_c).min(limit);
        (STUD_SPACING_MIN_DIAMETER_FACTOR * diameter_m, s_max)
    }

    /// 📐️ Section class (1–4) of the steel flange and web (EN 1993-1-1 Table 5.2 + EN 1994-1-1 §5.5), the outstand c = (b − t_w) / 2 − r and the web depth c = h − 2 t_f − 2 r without the root fillets.
    pub fn section_class(steel: &SteelSection, f_y_pa: f64) -> u8 {
        let (eps_f, eps_w) = (plate_eps(steel, steel.tf_m, f_y_pa), plate_eps(steel, steel.tw_m, f_y_pa));
        let r = steel.root_radius_m();
        let c_flange = (steel.width_m / 2.0 - steel.tw_m / 2.0 - r).max(1e-6);
        let r_f = c_flange / steel.tf_m.max(1e-6);
        let class_f = if r_f <= 9.0 * eps_f { 1 } else if r_f <= 10.0 * eps_f { 2 } else if r_f <= 14.0 * eps_f { 3 } else { 4 };
        let r_w = (steel.h_w_m() - 2.0 * r).max(1e-6) / steel.tw_m.max(1e-6);
        let class_w = if r_w <= 72.0 * eps_w { 1 } else if r_w <= 83.0 * eps_w { 2 } else if r_w <= 124.0 * eps_w { 3 } else { 4 };
        class_f.max(class_w)
    }

    /// 📐️ Class (1–4) of the web over a support and the share α of its depth in compression: the pull `bars_n` of the slab bars moves the plastic axis up from the middle of the web (EN 1993-1-1 Table 5.2, web in bending and compression; class 3 with the elastic stresses of the cracked section).
    pub fn web_class_over_support(beam: &CompositeBeam, f_y_pa: f64, bars_n: f64) -> (u8, f64) {
        let steel = &beam.steel;
        let eps = plate_eps(steel, steel.tw_m, f_y_pa);
        let depth = (steel.h_w_m() - 2.0 * steel.root_radius_m()).max(1e-6);
        let web = steel.tw_m.max(1e-6);
        let (ratio, share) = (depth / web, (0.5 + bars_n.max(0.0) / (2.0 * web * f_y_pa.max(1.0) * depth)).min(1.0));
        let plastic = 13.0 * share - 1.0;
        if ratio <= 396.0 * eps / plastic {
            return (1, share);
        }
        if ratio <= 456.0 * eps / plastic {
            return (2, share);
        }
        let section = isection(steel);
        let axis = cat::cracked(&section, beam.slab_thickness_m, bars_n.max(0.0) * AnnexParams::for_annex(AnnexChoice::En).gamma_s / cat::constants::REBAR_FSK, cat::constants::HOGGING_REBAR_DEPTH_M).y_na;
        let edge = (steel.height_m - depth) / 2.0;
        let (top, bottom) = (beam.slab_thickness_m + edge, beam.slab_thickness_m + steel.height_m - edge);
        let psi = (top - axis) / (bottom - axis).max(1e-9);
        let elastic = if psi > -1.0 { 42.0 * eps / (0.67 + 0.33 * psi) } else { 62.0 * eps * (1.0 - psi) * (-psi).sqrt() };
        (if ratio <= elastic { 3 } else { 4 }, share)
    }

    /// 📐️ Shear buckling utilisation h_w/t_w ≤ 72·ε/η with η = 1.2 for f_y ≤ 460 MPa (§6.2.2.3).
    pub fn shear_buckling_util(steel: &SteelSection, f_y_pa: f64) -> f64 {
        let eps = plate_eps(steel, steel.tw_m, f_y_pa);
        let of = |name: &str| cat::registry_rows::value(cat::registry_rows::SHEAR_BUCKLING, name);
        let [usual, high_strength]: [f64; 2] = cat::registry_rows::values(cat::registry_rows::SHEAR_BUCKLING, "eta");
        let eta = if f_y_pa <= of("strength-limit") * 1e6 { usual } else { high_strength };
        (steel.h_w_m() / steel.tw_m.max(1e-6)) / (of("slenderness") * eps / eta)
    }

    /// 📐️ Plastic moment of the steel I-section from plate geometry [N·m].
    pub fn steel_mpl_from_plates_nm(steel: &SteelSection, f_y_pa: f64, gamma_m0: f64) -> f64 {
        isection(steel).w_pl() * f_y_pa / gamma_m0
    }

    /// 📐️ Sheeting construction-stage resistance per metre [N·m/m]: two idealised flanges A_p/2 at 0.9·h_p.
    pub fn sheeting_construction_mrd_nm_per_m(sheeting: &semio_s_artifact_norm_en1994_model::ProfiledSheeting, f_y_pa: f64) -> f64 {
        0.5 * sheeting.a_p_m2_per_m() * 0.9 * sheeting.height_m * f_y_pa
    }

    /// 📐️ Frequent SLS deflection limit [m]: EN 1990 Table A1.4 L/250; DIN EN 1990/NA L/300.
    pub fn deflection_limit_m(span_m: f64, annex: AnnexChoice) -> f64 {
        span_m / deflection_span_divisor(annex)
    }

    /// 📐️ Span divisor for [`deflection_limit_m`] (250 EN recommended, 300 DE NA).
    pub fn deflection_span_divisor(annex: AnnexChoice) -> f64 {
        semio_s_plugin_norm_compliance::ndp_number("ndp.en1994.deflection-divisor", annex)
    }
}

pub mod part_1_2 {
    use crate::*;
    use semio_s_artifact_norm_en1994_model::FireRating;

    /// 🔥️ Required board insulation [m] by sheeting profile and section-height class. No source of these values has been found (`ndp.en1994.1-2.tables`), so the check that reads them is never a verified pass.
    pub fn insulation_thickness_m(rating: FireRating, deck_profile: semio_s_artifact_norm_en1994_model::SheetingProfile, steel_height_m: f64, _annex: AnnexChoice) -> f64 {
        let (r30, r60, r90, r120) = if deck_profile == semio_s_artifact_norm_en1994_model::SheetingProfile::ReEntrant {
            if steel_height_m >= 0.400 {
                (12.0, 22.0, 33.0, 48.0)
            } else if steel_height_m >= 0.300 {
                (12.0, 20.0, 32.0, 45.0)
            } else {
                (10.0, 18.0, 28.0, 40.0)
            }
        } else if steel_height_m >= 0.400 {
            (12.0, 20.0, 32.0, 45.0)
        } else if steel_height_m >= 0.300 {
            (10.0, 18.0, 28.0, 40.0)
        } else {
            (10.0, 15.0, 25.0, 35.0)
        };
        let base_mm = match rating {
            FireRating::Unrated => 0.0,
            FireRating::R30 => r30,
            FireRating::R60 => r60,
            FireRating::R90 => r90,
            FireRating::R120 => r120,
        };
        base_mm / 1000.0
    }

    /// 🔥️ Section factor A_p/V [1/m] of a beam with the top flange covered by the slab (three-sided exposure, 2h + b).
    pub fn section_factor_m_inv(steel: &semio_s_artifact_norm_en1994_model::SteelSection) -> f64 {
        (2.0 * steel.height_m + steel.width_m) / steel.a_m2.max(1e-9)
    }

    /// 🔥️ Required fire duration [min] for the rating.
    pub fn rating_minutes(rating: FireRating) -> f64 {
        match rating {
            FireRating::Unrated => 0.0,
            FireRating::R30 => 30.0,
            FireRating::R60 => 60.0,
            FireRating::R90 => 90.0,
            FireRating::R120 => 120.0,
        }
    }

    /// 📏️ The thickest board [m] the steel temperature is calculated for ([`catalogue::LARGEST_PROTECTION_SHARE`]).
    pub fn thickest_board_m(section_factor_m_inv: f64) -> f64 {
        catalogue::thickest_protection_m(section_factor_m_inv, catalogue::constants::BOARD_C, catalogue::constants::BOARD_RHO)
    }

    /// 🔥️ Protected steel temperature θ_a [°C] after the rating duration (EN 1993-1-2 Eq. 4.27, board data of [`catalogue::constants`]).
    pub fn steel_temperature_c(rating: FireRating, section_factor_m_inv: f64, insulation_m: f64) -> f64 {
        catalogue::protected_steel_temperature_c(rating_minutes(rating) * 60.0, section_factor_m_inv, insulation_m.max(1e-4), catalogue::constants::BOARD_LAMBDA, catalogue::constants::BOARD_C, catalogue::constants::BOARD_RHO)
    }

    /// 🧩 Effective thickness h_eff = h_c + h_p·b_0/pitch of the profiled deck of the beam (dovetail ribs 1.25·b_0/pitch): the solid slab the temperature field is computed for; the same idealisation as the slab insulation check, the closed formula of EN 1994-1-2 4.3.2 is not transcribed (`ndp.en1994.1-2.heff`).
    pub fn effective_thickness_m(beam: &CompositeBeam) -> f64 {
        let hp = beam.sheeting.height_m.min(beam.slab_thickness_m);
        let fill = (beam.sheeting.rib_width_m / catalogue::constants::RIB_PITCH_M).min(1.0);
        let fill = if beam.sheeting.profile == semio_s_artifact_norm_en1994_model::SheetingProfile::ReEntrant { (1.25 * fill).min(1.0) } else { fill };
        part_1_1::concrete_height_m(beam) + hp * fill
    }

    /// 🔥️ The fire inputs of one composite beam, (γ_M,fi = 1.0): the resolved profile, the effective width of the sagging region, the board of thickness `insulation_m`; the single source of the `mfi` check and of the temperature field of the scene.
    pub fn beam_fire(beam: &CompositeBeam, steel_f_y_pa: f64, insulation_m: f64) -> catalogue::beam_fire::Beam {
        let rebar = catalogue::column_fire::RebarProduct::from(beam.reinforcement_product);
        let steel = semio_s_artifact_norm_en1994_model::SteelSection::resolve(&beam.steel);
        let half = beam.spacing_m / 2.0;
        catalogue::beam_fire::Beam {
            sec: part_1_1::isection(&steel),
            fyd: steel_f_y_pa,
            ys: beam.slab_thickness_m,
            thermal_m: effective_thickness_m(beam),
            beff: catalogue::effective_width_m(catalogue::equivalent_span_m(beam.support, beam.span_m, false), 0.0, half, half, false),
            hc: part_1_1::concrete_height_m(beam),
            fcc: catalogue::fcc_beam_pa(beam.concrete_f_ck_pa, 1.0),
            am_v: section_factor_m_inv(&steel),
            board_m: insulation_m.max(1e-4),
            rebar,
        }
    }

    /// 🔥️ Critical steel temperature θ_cr [°C] for load level η_fi (EN 1993-1-2 §4.2.4).
    pub fn critical_temperature_c(eta_fi: f64) -> f64 {
        catalogue::critical_temperature_c(eta_fi)
    }

    pub use semio_s_plugin_norm_compliance::{celsius_ratio, rated_in_celsius};
}

pub mod part_2 {
    use crate::*;
    use semio_s_artifact_norm_en1994_model::FatigueDetail;
    use crate::catalogue::registry_rows as rows;
    use semio_s_artifact_norm_en1994_checks_catalogue_fatigue as fatigue;

    /// 🌉️ Detail category Δσ_c [Pa] at 2×10⁶ cycles (EN 1993-1-9 / EN 1994-2).
    pub fn steel_detail_category_pa(detail: FatigueDetail) -> f64 {
        let name = match detail {
            FatigueDetail::StudWelded => "stud-welded",
            FatigueDetail::ShearConnector => "shear-connector",
            FatigueDetail::Reinforcement => "reinforcement",
            FatigueDetail::FlangeButtWeld => "flange-butt-weld",
        };
        rows::value(rows::FATIGUE_DETAILS, name) * 1e6
    }

    /// 🔩️ The governing detail of the steel section: a flange that carries studs is never better than the detail of a welded stud.
    pub fn detail_beside_studs(detail: FatigueDetail, studded: bool) -> FatigueDetail {
        if studded && steel_detail_category_pa(detail) > steel_detail_category_pa(FatigueDetail::StudWelded) { FatigueDetail::StudWelded } else { detail }
    }

    /// 🌉️ S–N curve of the steel detail category `detail` (m = 3 from 2×10⁶ cycles) with the annex γ_Mf.
    pub fn steel_curve(detail: FatigueDetail, annex: AnnexChoice) -> fatigue::Curve {
        fatigue::Curve { delta_c_pa: steel_detail_category_pa(detail), n_ref: rows::value(rows::FATIGUE_DETAILS, "cycles") * 1e6, m: rows::value(rows::FATIGUE_DETAILS, "slope"), gamma: AnnexParams::for_annex(annex).gamma_mf }
    }

    /// 🌉️ S–N curve of the headed stud in shear (Δτ_c = 90 MPa, m = 8) with the annex γ_Mf,s.
    pub fn stud_curve(annex: AnnexChoice) -> fatigue::Curve {
        let of = |name: &str| rows::value(rows::STUD_FATIGUE, name);
        fatigue::Curve { delta_c_pa: of("category") * 1e6, n_ref: of("cycles") * 1e6, m: of("slope"), gamma: AnnexParams::for_annex(annex).gamma_mf }
    }

    pub fn steel_fatigue_resistance_pa(detail: FatigueDetail, n_cycles: f64, annex: AnnexChoice) -> f64 {
        steel_curve(detail, annex).resistance_pa(n_cycles)
    }

    /// 🌉️ Stud shear fatigue Δτ_R [Pa] with annex γ_Mf,s (EN 1994-2 §6.8 / EN 1993-1-9).
    pub fn stud_fatigue_resistance_pa(n_cycles: f64, annex: AnnexChoice) -> f64 {
        stud_curve(annex).resistance_pa(n_cycles)
    }
}

pub mod part_column {
    use crate::*;
    use crate::catalogue as cat;

    /// 📐️ N–M interaction vertex (N [N], M [N·m]) — EN 1994-1-1 Fig. 6.19 points A, C, D, B in that order.
    #[derive(Clone, Copy, Debug)]
    pub struct NmPoint {
        pub n_n: f64,
        pub m_nm: f64,
    }

    /// 📏️ An entered section value of a column beside the value of the sharp-edged section with its outer dimensions, and the tolerated excess.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct SectionValue {
        pub field: &'static str,
        pub entered: f64,
        pub from_dimensions: f64,
        pub tolerance: f64,
    }

    impl SectionValue {
        /// ⚖️ Whether the entry is more favourable than the outer dimensions allow.
        pub fn is_overruled(&self) -> bool {
            self.entered > self.from_dimensions * (1.0 + self.tolerance)
        }

        /// 🧮️ The value the resistance uses: the smaller of the entry and the value of the dimensions.
        pub fn governing(&self) -> f64 {
            self.entered.min(self.from_dimensions)
        }
    }

    /// 🌀️ The amplification of a column without second-order equilibrium.
    pub const NO_EQUILIBRIUM: f64 = 1.0e6;
    /// 🧵️ The largest share of the concrete area that counts as longitudinal reinforcement.
    const MOST_BARS: f64 = 0.06;
    /// 🕸️ The largest reinforcement ratio of a filled section on curve a (Table 6.5, not compared with the printed standard).
    const MOST_BARS_OF_CURVE_A: f64 = 0.03;
    const HOLLOW_TOLERANCE: f64 = 0.01;
    const FILLET_TOLERANCE: f64 = 0.1;

    /// 📏️ Steel area, concrete area and second moment of the steel section against the outer dimensions: the square tube of a filled column (10 % more is tolerated for the root fillets of an encased I-section, 1 % otherwise). An encased column without its section leaves has only the outer size to compare the concrete with.
    pub fn section_values(col: &CompositeColumn) -> [SectionValue; 3] {
        let outer = col.outer_size_m.max(0.0);
        let (steel, concrete, second, tolerance) = match (col.kind, true_geometry(col)) {
            (semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled, _) => {
                let inner = (outer - 2.0 * col.wall_thickness_m).max(0.0);
                (outer * outer - inner * inner, inner * inner, (outer.powi(4) - inner.powi(4)) / 12.0, HOLLOW_TOLERANCE)
            }
            (_, Some(g)) => (g.steel_area(), g.concrete_gross(), g.steel_second_moment(), FILLET_TOLERANCE),
            (_, None) => (f64::INFINITY, (outer * outer - col.steel_a_m2).max(0.0), f64::INFINITY, HOLLOW_TOLERANCE),
        };
        [
            SectionValue { field: "steelAM2", entered: col.steel_a_m2, from_dimensions: steel, tolerance },
            SectionValue { field: "concreteAM2", entered: col.concrete_a_m2, from_dimensions: concrete, tolerance: HOLLOW_TOLERANCE },
            SectionValue { field: "iM4", entered: col.i_m4, from_dimensions: second, tolerance },
        ]
    }

    /// 📏️ Axis distance [m] of the longitudinal bars from the surface: the entry, or the own assumption where it is 0.
    pub fn rebar_axis_m(col: &CompositeColumn) -> f64 {
        if col.rebar_cover_m > 1e-6 { col.rebar_cover_m } else { cat::constants::COLUMN_REBAR_EDGE_M }
    }

    fn steel_area_m2(col: &CompositeColumn) -> f64 {
        section_values(col)[0].governing()
    }

    fn concrete_area_m2(col: &CompositeColumn) -> f64 {
        section_values(col)[1].governing()
    }

    /// 🧭️ The axis about which a column buckles; the entered moment acts about the strong one.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Axis {
        Strong,
        Weak,
    }

    /// 🧭️ Both axes of buckling.
    pub const AXES: [Axis; 2] = [Axis::Strong, Axis::Weak];

    /// 📐️ Second moment of the steel section [m⁴]: the entry about the strong axis, the dimensions of the I-section about the weak one. A hollow section has the same value about both, and so has an I-section without dimensions, whose rows stay open.
    fn second_moment_m4(col: &CompositeColumn, axis: Axis) -> f64 {
        let entered = section_values(col)[2].governing();
        match (axis, true_geometry(col)) {
            (Axis::Weak, Some(g)) => g.steel_second_moment_weak() * (steel_area_m2(col) / g.steel_area().max(1e-12)).min(1.0),
            _ => entered,
        }
    }

    /// 🏛️ Equivalent-tube section: steel ring thickness from the stored steel area, 0.85·f_cd for encased kinds.
    pub fn section(col: &CompositeColumn, annex: AnnexChoice) -> cat::ColSection {
        let p = AnnexParams::for_annex(annex);
        let b = col.outer_size_m.max(1e-3);
        let t = ((b - (b * b - steel_area_m2(col)).max(0.0).sqrt()) / 2.0).clamp(1e-4, b / 4.0);
        let factor = if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled { 1.0 } else { cat::constants::CONCRETE_BEAM_FACTOR };
        cat::ColSection { b, t, as_m2: counted_bars_m2(col), yr: (b / 2.0 - rebar_axis_m(col)).max(0.0), fyd: col.steel_f_y_pa / p.gamma_m0, fcd: factor * col.concrete_f_ck_pa / p.gamma_c, fsd: col.reinforcement_f_yk_pa / p.gamma_s }
    }

    /// 🧵️ The longitudinal bars that count [m²]: at most 6 % of the concrete area (§6.7.3.1(3), recalled), which is the entry but never more than the outline.
    pub fn counted_bars_m2(col: &CompositeColumn) -> f64 {
        col.reinforcement_as_m2.min(MOST_BARS * col.concrete_a_m2.min(col.outer_size_m.powi(2)).max(0.0))
    }

    /// 📐️ N_pl,Rd [N] from the stored areas (§6.7.3.2): filled A_a·f_yd + A_c·f_cd + A_s·f_sd; encased kinds with 0.85·f_cd.
    pub fn n_pl_rd_n(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        let s = section(col, annex);
        steel_area_m2(col) * s.fyd + concrete_area_m2(col) * s.fcd + counted_bars_m2(col) * s.fsd
    }

    /// 📐️ N_pl,Rk [N] with all partial factors 1.0.
    pub fn n_pl_rk_n(col: &CompositeColumn) -> f64 {
        let factor = if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled { 1.0 } else { cat::constants::CONCRETE_BEAM_FACTOR };
        steel_area_m2(col) * col.steel_f_y_pa + factor * concrete_area_m2(col) * col.concrete_f_ck_pa + counted_bars_m2(col) * col.reinforcement_f_yk_pa
    }

    /// 🔗️ The surface on which steel and concrete of a column touch (EN 1994-1-1, 6.7.4.3): its perimeter, its row of Table 6.6 and its name.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Contact {
        pub perimeter_m: f64,
        pub kind: cat::InterfaceKind,
        pub en: &'static str,
        pub de: &'static str,
    }

    /// 🔗️ The contact surface of `col`: the inside of a filled tube, the outline of an encased I-section, and of a partially encased one the inner flange faces alone, since its web carries nothing. An encased section without entered dimensions counts as a square bar of the same area, which has less surface than any I-section.
    pub fn contact(col: &CompositeColumn) -> Contact {
        use cat::InterfaceKind::{ConcreteEncased, FilledRectangular, PartiallyEncasedFlange};
        use semio_s_artifact_norm_en1994_model::ColumnKind;
        match (col.kind, true_geometry(col)) {
            (ColumnKind::ConcreteFilled, _) => Contact { perimeter_m: 4.0 * (col.outer_size_m - 2.0 * col.wall_thickness_m).max(0.0), kind: FilledRectangular, en: "inside of the square tube", de: "Innenseite des quadratischen Rohrs" },
            (ColumnKind::PartiallyEncased, Some(g)) => Contact { perimeter_m: 2.0 * (g.b - g.tw).max(0.0), kind: PartiallyEncasedFlange, en: "inner faces of the flanges", de: "Innenseiten der Flansche" },
            (_, Some(g)) => Contact { perimeter_m: 2.0 * g.h + 4.0 * g.b - 2.0 * g.tw, kind: ConcreteEncased, en: "outline of the I-section", de: "Umriss des I-Profils" },
            (kind, None) => Contact { perimeter_m: 4.0 * steel_area_m2(col).max(0.0).sqrt(), kind: if kind == ColumnKind::PartiallyEncased { PartiallyEncasedFlange } else { ConcreteEncased }, en: "square bar with the area of the steel section", de: "quadratischer Stab mit der Fläche des Stahlprofils" },
        }
    }

    /// 📐️ Steel contribution ratio δ = A_a·f_yd/N_pl,Rd (§6.7.1(4)).
    pub fn steel_contribution(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        steel_area_m2(col) * section(col, annex).fyd / n_pl_rd_n(col, annex).max(1.0)
    }

    /// 🧱️ The steel plate of a column that can buckle locally: the field of its thickness, its slenderness and its name in the registry row of Table 6.3.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct SlenderPlate {
        pub field: &'static str,
        pub slenderness: f64,
        pub name: &'static str,
    }

    /// 🧱️ The wall of a filled section, or the flange of an encased I-section; `None` where the concrete holds the flanges. Without the dimensions of the I-section the outer size over the entered wall stands in, which is never less slender than the flange with that thickness.
    pub fn slender_plate(col: &CompositeColumn) -> Option<SlenderPlate> {
        let name = match col.kind {
            semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled => "filled",
            semio_s_artifact_norm_en1994_model::ColumnKind::PartiallyEncased => "partially-encased",
            _ => "otherwise",
        };
        match true_geometry(col) {
            Some(g) if g.flanges_are_covered() => None,
            Some(g) => Some(SlenderPlate { field: "sectionTfM", slenderness: g.b / g.tf, name }),
            None => Some(SlenderPlate { field: "wallThicknessM", slenderness: col.outer_size_m / col.wall_thickness_m.max(1e-6), name }),
        }
    }

    /// 📐️ Local buckling utilisation of Table 6.3: h/t ≤ 52·ε (filled), b/t_f ≤ 44·ε (partially encased), 40·ε for a fully encased flange with too little cover; 0 where the concrete holds the flanges.
    pub fn local_buckling_util(col: &CompositeColumn) -> f64 {
        let thin = true_geometry(col).is_some_and(|g| g.tf <= cat::YIELD_THICKNESS_M[0] + 1e-9);
        let strength = if thin { grade_yield_pa(col) } else { col.steel_f_y_pa };
        let eps = (235e6 / strength.max(1.0)).sqrt();
        slender_plate(col).map_or(0.0, |plate| plate.slenderness / (cat::registry_rows::value(cat::registry_rows::COLUMN_WALL, plate.name) * eps).max(1e-6))
    }

    /// 📐️ N_pm,Rd — concrete contribution (§6.7.3.2).
    pub fn n_pm_rd_n(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        concrete_area_m2(col) * section(col, annex).fcd
    }

    /// 🏛️ True encased or partially encased I-section geometry when the section leaves are set (review finding 31b).
    pub fn true_geometry(col: &CompositeColumn) -> Option<cat::encased::EncasedI> {
        let set = col.section_height_m > 1e-6 && col.section_width_m > 1e-6 && col.section_tw_m > 1e-6 && col.section_tf_m > 1e-6;
        let kind = match col.kind {
            semio_s_artifact_norm_en1994_model::ColumnKind::Encased => cat::encased::Encasement::Full,
            semio_s_artifact_norm_en1994_model::ColumnKind::PartiallyEncased => cat::encased::Encasement::BetweenFlanges,
            _ => return None,
        };
        set.then(|| cat::encased::EncasedI { kind, b_c: col.outer_size_m, h_c: col.outer_size_m, h: col.section_height_m, b: col.section_width_m, tw: col.section_tw_m, tf: col.section_tf_m, as_m2: counted_bars_m2(col), cover: rebar_axis_m(col) })
    }

    /// 🏛️ The I-section that resists: where the entered steel area is below the one of the dimensions, flanges lose width and the web thickness by that share.
    pub fn resisting_geometry(col: &CompositeColumn) -> Option<cat::encased::EncasedI> {
        true_geometry(col).map(|g| {
            let share = (steel_area_m2(col) / g.steel_area().max(1e-12)).clamp(0.0, 1.0);
            cat::encased::EncasedI { b: share * g.b, tw: share * g.tw, ..g }
        })
    }

    /// 📏️ The thickest steel plate of a column [m]: flange or web of an I-section, otherwise the wall.
    pub fn thickest_plate_m(col: &CompositeColumn) -> f64 {
        true_geometry(col).map_or(col.wall_thickness_m, |g| g.tf.max(g.tw))
    }

    /// 📉️ The column with the yield strength of its thickest plate: above 40 mm the lower one of EN 1993-1-1, Table 3.1.
    pub fn with_plate_strength(col: &CompositeColumn) -> std::borrow::Cow<'_, CompositeColumn> {
        let strength = if thickest_plate_m(col) > cat::YIELD_THICKNESS_M[0] + 1e-9 { cat::thick_yield_pa(col.steel_f_y_pa) } else { col.steel_f_y_pa };
        if strength == col.steel_f_y_pa { std::borrow::Cow::Borrowed(col) } else { std::borrow::Cow::Owned(CompositeColumn { steel_f_y_pa: strength, ..col.clone() }) }
    }

    /// 📈️ The strength [Pa] of the grade behind [`with_plate_strength`].
    pub fn grade_yield_pa(col: &CompositeColumn) -> f64 {
        if thickest_plate_m(col) > cat::YIELD_THICKNESS_M[0] + 1e-9 { cat::thin_yield_pa(col.steel_f_y_pa) } else { col.steel_f_y_pa }
    }

    fn strengths(col: &CompositeColumn, annex: AnnexChoice) -> cat::encased::Strengths {
        let s = section(col, annex);
        cat::encased::Strengths { fyd: s.fyd, fcd: s.fcd, fsd: s.fsd }
    }

    fn polygon_abs(col: &CompositeColumn, annex: AnnexChoice) -> [(f64, f64); 4] {
        let s = section(col, annex);
        match resisting_geometry(col) {
            Some(g) => cat::encased::interaction_polygon(&g, &strengths(col, annex)),
            None => {
                let poly = cat::interaction_polygon(&s);
                let k = n_pl_rd_n(col, annex) / poly[0].0.max(1.0);
                poly.map(|(n, m)| (n * k, m))
            }
        }
    }

    /// 📐️ Interaction polygon A, C, D, B (Fig. 6.19) in absolute N [N] and M [N·m]: from the true section when its leaves are set, else the equivalent tube with the axial coordinates scaled to the stored areas.
    pub fn interaction_polygon(col: &CompositeColumn, annex: AnnexChoice) -> [NmPoint; 4] {
        polygon_abs(col, annex).map(|(n_n, m_nm)| NmPoint { n_n, m_nm })
    }

    /// 🌡️ Strain-compatibility reference curve `(N, M)` on the same axial scale as the polygon (the stored areas), never part of a verdict.
    pub fn strain_curve(col: &CompositeColumn, annex: AnnexChoice, points: usize) -> Vec<NmPoint> {
        let s = section(col, annex);
        let (strips, scale) = match resisting_geometry(col) {
            Some(g) => (g.strips(&cat::encased::Strengths { fyd: s.fyd, fcd: s.fcd, fsd: s.fsd }), 1.0),
            None => (cat::strain_curve::Strips::tube(&s), n_pl_rd_n(col, annex) / cat::interaction_polygon(&s)[0].0.max(1.0)),
        };
        strips.curve(points).into_iter().map(|(n, m)| NmPoint { n_n: n * scale, m_nm: m }).collect()
    }

    /// 📐️ M_pl,Rd at N = 0 (point B).
    pub fn m_pl_rd_nm(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        interaction_polygon(col, annex)[3].m_nm
    }

    /// 📐️ M_max,Rd (point D).
    pub fn m_max_rd_nm(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        interaction_polygon(col, annex)[2].m_nm
    }

    /// 📐️ α_M = 0.9 for S235..S355, 0.8 for S420/S460.
    pub fn alpha_m(steel_f_y_pa: f64) -> f64 {
        cat::alpha_m(steel_f_y_pa)
    }

    /// 📐️ μ_d(N_Ed) from the polygon.
    pub fn mu_d(col: &CompositeColumn, annex: AnnexChoice, n_ed_n: f64) -> f64 {
        cat::mu_d(&polygon_abs(col, annex), n_ed_n.max(0.0))
    }

    /// 📐️ Available M_Rd = α_M·μ_d·M_pl,Rd at axial force N_Ed.
    pub fn moment_resistance_at_n(col: &CompositeColumn, annex: AnnexChoice, n_ed_n: f64) -> f64 {
        alpha_m(col.steel_f_y_pa) * mu_d(col, annex, n_ed_n) * m_pl_rd_nm(col, annex)
    }

    /// 📐️ N_t,Rd [N] under net tension: steel section and reinforcement, no concrete.
    pub fn tension_resistance_n(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        let s = section(col, annex);
        steel_area_m2(col) * s.fyd + col.reinforcement_as_m2 * s.fsd
    }

    /// 🏹️ Bending about the weak axis from the initial bow alone, with the resistance at N_Ed and the utilisation together with the entered moment about the strong axis (§6.7.3.7).
    #[derive(Clone, Copy, Debug)]
    pub struct WeakBending {
        pub m_ed_nm: f64,
        pub m_rd_nm: f64,
        pub utilisation: f64,
    }

    /// 🏛️ One combination of a column with its member resistance: the governing axis of buckling with its slenderness, χ and N_Rd (N_t,Rd in tension), initial bow, second-order factor `k` and amplified moment about the strong axis, the bending about the weak axis of an I-section, and the axial and interaction utilisations.
    #[derive(Clone, Debug)]
    pub struct ColumnState {
        pub forces: crate::part_en1990::ColumnForces,
        pub axis: Axis,
        pub ncr_n: f64,
        pub lambda: f64,
        pub chi: f64,
        pub n_rd_n: f64,
        pub bow_m: f64,
        pub k: f64,
        pub m_ed_nm: f64,
        pub weak: Option<WeakBending>,
        pub axial: f64,
        pub interaction: f64,
    }

    /// 🧮️ [`ColumnState`] of one combination: creep reduces E_cm by the permanent share of this combination, and N_Ed ≥ N_cr,eff has no second-order equilibrium.
    pub fn state(col: &CompositeColumn, annex: AnnexChoice, forces: &crate::part_en1990::ColumnForces) -> ColumnState {
        let ecm = cat::ecm_pa(col.concrete_f_ck_pa);
        let threshold = if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled { 0.8 } else { 0.5 };
        let compression = forces.n_n.max(0.0);
        let creeping = |axis: Axis| if compression > 0.0 && slenderness(col, annex, axis, ecm) > threshold { cat::ecm_eff(ecm, forces.n_permanent_n.abs(), compression, cat::constants::CREEP_PHI) } else { ecm };
        let [strong, weak] = AXES.map(|axis| {
            let lambda = slenderness(col, annex, axis, creeping(axis));
            (axis, lambda, cat::chi_column(lambda, alpha_curve(buckling_curve(col, axis))))
        });
        let (axis, lambda, chi) = if weak.2 < strong.2 { weak } else { strong };
        let ncr_n = n_cr_n(col, annex, axis, creeping(axis));
        let n_rd_n = if forces.n_n < 0.0 { tension_resistance_n(col, annex) } else { chi * n_pl_rd_n(col, annex) };
        let amplification = |axis: Axis| {
            let ei = 0.9 * cat::ei_eff(second_moment_m4(col, axis), i_rebar_m4(col, annex, axis), i_concrete_m4(col, annex, axis), creeping(axis), 0.5);
            let ncr_eff = std::f64::consts::PI.powi(2) * ei / col.length_m.max(0.1).powi(2);
            if compression >= ncr_eff { NO_EQUILIBRIUM } else { cat::second_order_k(compression, ncr_eff, 1.0) }
        };
        let (bow_m, k) = (initial_bow_m(col, Axis::Strong), amplification(Axis::Strong));
        let m_ed_nm = k * (forces.m_nm.abs() + compression * bow_m);
        let bent = interaction_utilization(col, annex, forces.n_n, m_ed_nm);
        let weak = resisting_geometry(col).filter(|_| compression > 0.0).map(|g| {
            let polygon = cat::encased::interaction_polygon_weak(&g, &strengths(col, annex));
            let (m_ed_nm, m_rd_nm) = (amplification(Axis::Weak) * compression * initial_bow_m(col, Axis::Weak), alpha_m(col.steel_f_y_pa) * cat::mu_d(&polygon, compression) * polygon[3].1);
            let (across, along) = (m_ed_nm / m_rd_nm.max(1.0), k * forces.m_nm.abs() / moment_resistance_at_n(col, annex, compression).max(1.0));
            WeakBending { m_ed_nm, m_rd_nm, utilisation: across.max(along).max(alpha_m(col.steel_f_y_pa) * (across + along)) }
        });
        let interaction = weak.map_or(bent, |w| w.utilisation.max(bent)).min(NO_EQUILIBRIUM);
        ColumnState { forces: forces.clone(), axis, ncr_n, lambda, chi, n_rd_n, bow_m, k, m_ed_nm, weak, axial: forces.n_n.abs() / n_rd_n.max(1.0), interaction }
    }

    /// ⚖️ The combinations that govern the axial resistance and the M–N interaction; both checks see every combination, never a mix of peaks.
    pub fn governing(col: &CompositeColumn, annex: AnnexChoice, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> (ColumnState, ColumnState) {
        let states: Vec<ColumnState> = crate::part_en1990::column_combinations(&col.actions, annex, reliability_class, "uls").iter().map(|c| state(col, annex, c)).collect();
        let worst = |of: fn(&ColumnState) -> f64| states.iter().skip(1).fold(states[0].clone(), |best, s| if of(s) > of(&best) { s.clone() } else { best });
        (worst(|s| s.axial), worst(|s| s.interaction))
    }

    /// 📐️ Utilisation M_Ed/(α_M·μ_d·M_pl,Rd) of §6.7.3.6 (axial force beyond N_pl,Rd counts as full utilisation); under net tension the linear sum |N_Ed|/N_t,Rd + M_Ed/(α_M·M_pl,Rd).
    pub fn interaction_utilization(col: &CompositeColumn, annex: AnnexChoice, n_ed_n: f64, m_ed_nm: f64) -> f64 {
        let m_ed = m_ed_nm.abs();
        if n_ed_n < 0.0 {
            return -n_ed_n / tension_resistance_n(col, annex).max(1.0) + m_ed / (alpha_m(col.steel_f_y_pa) * m_pl_rd_nm(col, annex)).max(1.0);
        }
        let m_rd = moment_resistance_at_n(col, annex, n_ed_n);
        if m_ed < 1.0 { return n_ed_n.max(0.0) / n_pl_rd_n(col, annex).max(1.0); }
        if m_rd < 1.0 { return f64::INFINITY.min(1.0e6); }
        m_ed / m_rd
    }

    fn about(axis: Axis, (strong, weak): (f64, f64)) -> f64 {
        if axis == Axis::Strong { strong } else { weak }
    }

    /// 📐️ Second moment of the concrete part I_c [m⁴].
    fn i_concrete_m4(col: &CompositeColumn, annex: AnnexChoice, axis: Axis) -> f64 {
        let s = section(col, annex);
        if col.kind == semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled {
            return (s.b - 2.0 * s.t).powi(4) / 12.0;
        }
        let outline = true_geometry(col).map_or(s.b.powi(4) / 12.0, |g| about(axis, g.outline_second_moments()));
        (outline - second_moment_m4(col, axis)).max(1e-9)
    }

    /// 📐️ Second moment of the reinforcement I_s [m⁴], the bars in the corners.
    fn i_rebar_m4(col: &CompositeColumn, annex: AnnexChoice, axis: Axis) -> f64 {
        let level = true_geometry(col).map_or_else(|| section(col, annex).yr, |g| about(axis, g.bar_levels()));
        counted_bars_m2(col) * level * level
    }

    fn stiffness_nm2(col: &CompositeColumn, annex: AnnexChoice, axis: Axis, ecm: f64) -> f64 {
        cat::ei_eff(second_moment_m4(col, axis), i_rebar_m4(col, annex, axis), i_concrete_m4(col, annex, axis), ecm, 0.6)
    }

    /// 📐️ The smaller effective stiffness (EI)_eff (§6.7.3.4(2)) of both axes with concrete modulus `ecm`.
    pub fn ei_eff_nmm2(col: &CompositeColumn, annex: AnnexChoice, ecm: f64) -> f64 {
        let [strong, weak] = AXES.map(|axis| stiffness_nm2(col, annex, axis, ecm));
        strong.min(weak)
    }

    /// 📐️ N_cr [N] about `axis` with buckling length L and concrete modulus `ecm`.
    fn n_cr_n(col: &CompositeColumn, annex: AnnexChoice, axis: Axis, ecm: f64) -> f64 {
        std::f64::consts::PI.powi(2) * stiffness_nm2(col, annex, axis, ecm) / col.length_m.max(0.1).powi(2)
    }

    fn slenderness(col: &CompositeColumn, annex: AnnexChoice, axis: Axis, ecm: f64) -> f64 {
        (n_pl_rk_n(col) / n_cr_n(col, annex, axis, ecm).max(1.0)).sqrt()
    }

    /// 🧭️ The axis with the smaller reduction factor without creep.
    pub fn governing_axis(col: &CompositeColumn, annex: AnnexChoice) -> Axis {
        let [strong, weak] = AXES.map(|axis| chi_about(col, annex, axis));
        if weak < strong { Axis::Weak } else { Axis::Strong }
    }

    /// 📐️ Relative slenderness λ̄ = √(N_pl,Rk/N_cr) about the governing axis.
    pub fn relative_slenderness(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        slenderness(col, annex, governing_axis(col, annex), cat::ecm_pa(col.concrete_f_ck_pa))
    }

    /// 📈️ The buckling curve about `axis`: the entry, never more favourable than a for a filled section with up to 3 % and b with more reinforcement, b about the strong and c about the weak axis of an I-section (Table 6.5, not compared with the printed standard).
    pub fn buckling_curve(col: &CompositeColumn, axis: Axis) -> &'static str {
        let entered = col.buckling_curve.as_str();
        let floor = match (col.kind, axis) {
            (semio_s_artifact_norm_en1994_model::ColumnKind::ConcreteFilled, _) => if col.reinforcement_as_m2 > MOST_BARS_OF_CURVE_A * concrete_area_m2(col) { "b" } else { "a" },
            (_, Axis::Strong) => "b",
            (_, Axis::Weak) => "c",
        };
        if alpha_curve(floor) > alpha_curve(entered) { floor } else { entered }
    }

    /// 🏹️ Initial bow e_0 [m] of the member about `axis` as a share of the length by the buckling curve (Table 6.5, not compared with the printed standard; curve d is not in it and takes the own assumption L/100).
    pub fn initial_bow_m(col: &CompositeColumn, axis: Axis) -> f64 {
        let share = match buckling_curve(col, axis) {
            "a" => 300.0,
            "b" => 200.0,
            "c" => 150.0,
            _ => 100.0,
        };
        col.length_m.max(0.1) / share
    }

    /// 📐️ Imperfection α of the buckling curve (Table 6.5).
    pub fn alpha_curve(curve: &str) -> f64 {
        match curve {
            "a" => 0.21,
            "b" => 0.34,
            "c" => 0.49,
            _ => 0.76,
        }
    }

    fn chi_about(col: &CompositeColumn, annex: AnnexChoice, axis: Axis) -> f64 {
        cat::chi_column(slenderness(col, annex, axis, cat::ecm_pa(col.concrete_f_ck_pa)), alpha_curve(buckling_curve(col, axis)))
    }

    /// 📐️ Reduction factor χ (§6.7.3.5) about the governing axis.
    pub fn chi(col: &CompositeColumn, annex: AnnexChoice) -> f64 {
        chi_about(col, annex, governing_axis(col, annex))
    }
}

pub mod part_slab {
    use crate::*;
    use crate::catalogue as cat;
    use semio_s_artifact_norm_en1994_model::CharacteristicAction;

    /// 🧩 Composite slab section per metre: sheeting plastic axis and centroid at half the profile depth.
    pub fn section(slab: &CompositeSlab, annex: AnnexChoice) -> cat::SlabSection {
        let p = AnnexParams::for_annex(annex);
        let hp = slab.sheeting.height_m;
        cat::SlabSection { h: slab.concrete_thickness_m, hp, ap: sheeting_area_m2_per_m(slab), ep: hp / 2.0, e: hp / 2.0, fyp_d: cat::constants::SHEETING_FYP / cat::constants::gamma_ap(), fcd: slab.f_ck_pa / p.gamma_c }
    }

    /// 🧩 Sheeting steel area per metre A_p [m²/m].
    pub fn sheeting_area_m2_per_m(slab: &CompositeSlab) -> f64 {
        slab.sheeting.a_p_m2_per_m()
    }

    /// 🧩 Sheeting-only plastic moment M_pa = A_p·f_yp,d·0.9·h_p/2 [N·m/m].
    pub fn m_pa_nm_per_m(slab: &CompositeSlab) -> f64 {
        0.5 * sheeting_area_m2_per_m(slab) * 0.9 * slab.sheeting.height_m * cat::constants::SHEETING_FYP / cat::constants::gamma_ap()
    }

    /// 🧩 The distances of the point forces of the slab from their nearer support; a force without a position stands at mid-span.
    fn point_distances_m(slab: &CompositeSlab) -> impl Iterator<Item = f64> + '_ {
        slab.actions.iter().filter(|a| a.f_k_n.abs() > 1.0 && a.kind != semio_s_artifact_norm_en1994_model::ActionKind::Fatigue).map(|a| {
            let share = crate::part_en1990::point_fraction(&CharacteristicAction::from(a), slab.span_m);
            share.min(1.0 - share).max(0.0) * slab.span_m
        })
    }

    /// 📏️ The width [m] of the strip that carries a point force at `share` of the span: b_m = footprint + 2·h_c, for bending and longitudinal shear b_m + 2·L_p·(1 − L_p/L) (1.33 instead of 2 in continuous slabs), for vertical shear b_m + L_p·(1 − L_p/L), L_p to the nearer support (§9.4.3(3)–(5), recalled, not compared with the printed standard).
    pub fn strip_width_m(slab: &CompositeSlab, share: f64, vertical_shear: bool) -> f64 {
        let near = share.min(1.0 - share).max(0.0) * slab.span_m.max(0.0);
        let spread = near * (1.0 - share.min(1.0 - share).max(0.0));
        let factor = if vertical_shear { 1.0 } else if reinforcement_on_top(slab) { 1.33 } else { 2.0 };
        cat::constants::PUNCHING_FOOTPRINT_M + 2.0 * (slab.concrete_thickness_m - slab.sheeting.height_m).max(0.04) + factor * spread
    }

    /// 🔨️ The actions per metre of slab: a point force counts per metre of the strip that carries it where that is narrower than 1 m, and in full on 1 m where it is wider.
    pub fn actions_per_metre(slab: &CompositeSlab, vertical_shear: bool) -> Vec<CharacteristicAction> {
        let per_metre = |mut action: CharacteristicAction| {
            action.f_k_n /= strip_width_m(slab, crate::part_en1990::point_fraction(&action, slab.span_m), vertical_shear).min(1.0);
            action
        };
        slab.statics_actions().into_iter().map(per_metre).collect()
    }

    /// 🧩 Shear span L_s: L/4 under uniform load, and with point forces the distance of the farthest one from its nearer support where that is longer (§9.7.3(5)); a longer shear span lowers the m–k resistance.
    pub fn shear_span_m(slab: &CompositeSlab) -> f64 {
        point_distances_m(slab).fold(slab.span_m / 4.0, f64::max)
    }

    /// 🧩 The length from the support over which the sheeting is anchored at the governing section: half the span, or less where a point force stands nearer to a support and takes the largest moment there.
    pub fn bond_length_m(slab: &CompositeSlab) -> f64 {
        point_distances_m(slab).fold(slab.span_m / 2.0, f64::min)
    }

    /// 🧩 m–k resistance V_l,Rd [N/m] (§9.7.3(4)).
    pub fn longitudinal_shear_mk_n_per_m(slab: &CompositeSlab) -> f64 {
        let s = section(slab, AnnexChoice::En);
        cat::slab_mk(s.dp(), s.ap, shear_span_m(slab), slab.m_factor * 1e6, slab.k_factor * 1e6, cat::constants::gamma_vs())
    }

    /// 🧩 Equivalent bond force N_c at section L_x [N/m] from the m–k test values (partial connection, §9.7.2).
    pub fn bond_force_n_per_m(slab: &CompositeSlab, annex: AnnexChoice, lx_m: f64) -> f64 {
        if slab.sheeting.ribs_parallel_to_beam { return 0.0; }
        let s = section(slab, annex);
        let z = cat::slab_bending(&s, m_pa_nm_per_m(slab), f64::INFINITY).2;
        cat::slab_tau_u(longitudinal_shear_mk_n_per_m(slab), z) * lx_m
    }

    /// 🧩 Whether the reinforcement A_s is the top layer over supports: every slab with a support moment. In a simply supported slab it is the bottom layer. The same bars never count at both faces.
    pub fn reinforcement_on_top(slab: &CompositeSlab) -> bool {
        slab.support != semio_s_artifact_norm_en1994_model::SupportCondition::SimplySupported
    }

    /// 🧩 Resistance to tension at the slab top [N·m/m]: the top reinforcement at d = h − 30 mm against the concrete ribs in compression, or the sheeting alone when no top reinforcement exists.
    pub fn hogging_resistance_nm_per_m(slab: &CompositeSlab, annex: AnnexChoice) -> f64 {
        if !reinforcement_on_top(slab) {
            return m_pa_nm_per_m(slab);
        }
        let d = (slab.concrete_thickness_m - 0.03).max(0.05);
        let block = 0.85 * section(slab, annex).fcd * rib_width_sum_m_per_m(slab).max(1e-6);
        let tension = (slab.as_m2_per_m * cat::constants::REBAR_FSK / AnnexParams::for_annex(annex).gamma_s).min(block * d);
        tension * (d - tension / (2.0 * block))
    }

    /// 🧩 (m_Ed, m_Rd, whether the support or uplift region governs) of the slab bending check: tension at the bottom against the sagging resistance, tension at the top against [`hogging_resistance_nm_per_m`].
    pub fn governing_bending(slab: &CompositeSlab, annex: AnnexChoice, effects: &crate::part_en1990::DesignEffects) -> (f64, f64, bool) {
        let bottom = (effects.m_nm.max(effects.m_hog_rev_nm), bending_resistance_nm_per_m(slab, annex));
        let top = (effects.m_hog_nm.max(effects.m_rev_nm), hogging_resistance_nm_per_m(slab, annex));
        if top.0 * bottom.1 > bottom.0 * top.1 { (top.0, top.1, true) } else { (bottom.0, bottom.1, false) }
    }

    /// 🧩 Sagging resistance m_Rd [N·m/m] at mid-span with partial connection and, in a simply supported slab, the bar reinforcement acting at depth d.
    pub fn bending_resistance_nm_per_m(slab: &CompositeSlab, annex: AnnexChoice) -> f64 {
        let p = AnnexParams::for_annex(annex);
        let s = section(slab, annex);
        let nc = bond_force_n_per_m(slab, annex, bond_length_m(slab));
        if reinforcement_on_top(slab) {
            return cat::slab_bending(&s, m_pa_nm_per_m(slab), nc).0;
        }
        let d = (slab.concrete_thickness_m - 0.03).max(0.05);
        let f_sd = cat::constants::REBAR_FSK / p.gamma_s;
        cat::slab_bending_with_bars(&s, m_pa_nm_per_m(slab), nc, slab.as_m2_per_m * f_sd, d).0
    }

    /// 🧩 Rib width sum b_o per metre from the rib width and the assumed pitch.
    pub fn rib_width_sum_m_per_m(slab: &CompositeSlab) -> f64 {
        (slab.sheeting.rib_width_m / cat::constants::RIB_PITCH_M).min(1.0)
    }

    /// 🧩 Share of the rib depth filled with concrete: b_0/pitch for trapezoidal, 1.25·b_0/pitch (dovetail) for re-entrant sheeting.
    pub fn rib_fill_fraction(slab: &CompositeSlab) -> f64 {
        let f = rib_width_sum_m_per_m(slab);
        if slab.sheeting.profile == semio_s_artifact_norm_en1994_model::SheetingProfile::ReEntrant { (1.25 * f).min(1.0) } else { f }
    }

    /// 🧩 Vertical shear resistance V_v,Rd [N/m] (§9.7.5).
    pub fn vertical_shear_resistance_n_per_m(slab: &CompositeSlab, annex: AnnexChoice) -> f64 {
        let p = AnnexParams::for_annex(annex);
        let s = section(slab, annex);
        cat::slab_vertical_shear(rib_width_sum_m_per_m(slab), s.dp(), s.ap, slab.f_ck_pa, p.gamma_c)
    }
}
//#endregion 🔖️ComplianceHelpers

//#region 🧪️ComplianceTests
#[cfg(test)]
#[path = "../../🧪️tests/⚖️compliance/🦀️.rs"]
mod compliance_tests;

#[cfg(any(test, feature = "oracle-wiring"))]
#[path = "🧪️tests/🎯️oracle-wiring/🦀️.rs"]
pub mod oracle_wiring;
//#endregion 🧪️ComplianceTests

#[path = "📇️catalogue/🦀️.rs"]
pub mod case_catalogue;

#[path = "🇩🇪️german/🦀️.rs"]
pub mod german;
#[path = "🏷️names/🦀️.rs"]
pub mod names;

#[path = "🔩️studs/🦀️.rs"]
pub mod part_studs;
