//! 📏️ EN 1999 clause parts: the national annex parameters, the EN 1990 combinations and the clause tables of EN 1999-1-1 to 1-5.

use semio_s_artifact_norm_en1999_model::{AluminiumConnection, AluminiumShell, ColdFormedSheet, FatigueCategory, FatigueDetail, PatchLoad, RingStiffener, SupportCondition};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult};

//#region 🔖️ComplianceHelpers
pub mod na_de {
    use semio_s_plugin_norm_compliance::{ndp_number, AnnexChoice};
    pub const E_PA: f64 = 70_000.0e6;
    pub const G_PA: f64 = 27_000.0e6;
    pub const NU: f64 = 0.3;
    pub const STEFAN_BOLTZMANN: f64 = 5.67e-8;

    /// 🇩🇪️ Partial factors, combination factors and serviceability limits of one annex choice, read from the shared NDP registry (`ndp.en1999.*`; EN 1999-1-1 §2.4, EN 1990 A1.2, §7.2).
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct AnnexParams {
        pub choice: AnnexChoice,
        pub gamma_m1: f64,
        pub gamma_m2: f64,
        pub gamma_mw: f64,
        pub gamma_m_fi: f64,
        pub gamma_g: f64,
        pub gamma_q: f64,
        pub xi: f64,
        pub gamma_mf: f64,
        pub gamma_ff: f64,
        pub deflection_ratio: f64,
        pub stress_ratio: f64,
    }

    impl AnnexParams {
        /// 🔖️ Registry ids of the parameters; a check cites exactly the ones its limits and resistances use.
        pub const GAMMA_M1: &'static str = "ndp.en1999.gamma-m1";
        pub const GAMMA_M2: &'static str = "ndp.en1999.gamma-m2";
        pub const GAMMA_MW: &'static str = "ndp.en1999.gamma-mw";
        pub const GAMMA_M_FI: &'static str = "ndp.en1999.gamma-m-fi";
        pub const GAMMA_MF: &'static str = "ndp.en1999.gamma-mf";
        pub const GAMMA_FF: &'static str = "ndp.en1999.gamma-ff";
        pub const DEFLECTION_RATIO: &'static str = "ndp.en1999.deflection-ratio";
        pub const STRESS_RATIO: &'static str = "ndp.en1999.stress-ratio";
        pub const GAMMA_G: &'static str = "ndp.en1999.gamma-g";
        pub const GAMMA_Q: &'static str = "ndp.en1999.gamma-q";
        pub const GAMMA_G_INF: &'static str = "ndp.en1990.gG_inf.str.A1";
        pub const XI: &'static str = "ndp.en1999.xi";

        pub fn en() -> Self {
            Self::for_choice(AnnexChoice::En)
        }
        /// 🇩🇪️ DIN EN 1999-1-1/NA values of the registry.
        pub fn de() -> Self {
            Self::for_choice(AnnexChoice::De)
        }
        pub fn for_choice(choice: AnnexChoice) -> Self {
            let n = |id: &str| ndp_number(id, choice);
            semio_s_plugin_norm_compliance::record_ndp_reads(|| Self { choice, gamma_m1: n(Self::GAMMA_M1), gamma_m2: n(Self::GAMMA_M2), gamma_mw: n(Self::GAMMA_MW), gamma_m_fi: n(Self::GAMMA_M_FI), gamma_g: n(Self::GAMMA_G), gamma_q: n(Self::GAMMA_Q), xi: n(Self::XI), gamma_mf: n(Self::GAMMA_MF), gamma_ff: n(Self::GAMMA_FF), deflection_ratio: n(Self::DEFLECTION_RATIO), stress_ratio: n(Self::STRESS_RATIO) }).0
        }
    }
}

pub mod part_en1990 {
    use crate::*;
    use semio_s_artifact_norm_en1999_model::{AluminiumMember, MemberAction};

    #[derive(Clone, Copy, Debug)]
    pub struct PsiRow { pub psi_0: f64, pub psi_1: f64, pub psi_2: f64 }

    /// 🎚️ One EN 1990 Table A1.1 combination factor ψ_`index` read from the shared registry (`ndp.en1990.psi.*`, identical for the recommended values and DIN EN 1990/NA).
    pub fn psi(category: semio_s_artifact_norm_en1999_model::ActionCategory, index: usize) -> f64 {
        use semio_s_artifact_norm_en1999_model::ActionCategory as C;
        let key = match category {
            C::Office | C::SelfWeight => "ndp.en1990.psi.office",
            C::Snow => "ndp.en1990.psi.snow",
            C::Wind => "ndp.en1990.psi.wind",
        };
        semio_s_plugin_norm_compliance::ndp_common(&format!("{key}.{index}"))
    }

    /// 🎚️ The three combination factors of one action category, see [`psi`].
    pub fn psi_row(category: semio_s_artifact_norm_en1999_model::ActionCategory) -> PsiRow {
        PsiRow { psi_0: psi(category, 0), psi_1: psi(category, 1), psi_2: psi(category, 2) }
    }

    /// ⚖️ Design effects of one combination; `ndps` are the registry rows of the action and combination factors it multiplied, cited by every check that uses the effects.
    #[derive(Clone, Debug)]
    pub struct GoverningEffects {
        pub action_id: String,
        pub combination: &'static str,
        pub relief: String,
        pub ndps: Vec<&'static str>,
        pub n_ed: f64,
        pub v_y_ed: f64,
        pub v_z_ed: f64,
        pub m_y_ed: f64,
        pub m_z_ed: f64,
        pub t_ed: f64,
        pub f_loc_ed: f64,
    }

    type Fx = (f64, f64, f64, f64, f64, f64, f64);

    fn span_factor(support: SupportCondition) -> (f64, f64) {
        match support {
            SupportCondition::Cantilever => (0.5, 1.0),
            SupportCondition::Continuous => (1.0 / 12.0, 0.5),
            SupportCondition::SimplySupported => (1.0 / 8.0, 0.5),
        }
    }

    /// 📐 Characteristic internal forces of one action: the line loads [N/m] spread over the span (support moment w·L²/12 of the fixed-ended `continuous` span, w·L²/2 of a cantilever, span moment w·L²/8 otherwise) plus the entered forces.
    pub fn characteristic_effects(member: &AluminiumMember, a: &MemberAction) -> Fx {
        let l = member.length.max(1e-6);
        let w = a.g_k_line + a.q_k_line;
        let (km, kv) = span_factor(member.support);
        (a.n_k, a.v_y_k, w * l * kv + a.v_z_k, w * l * l * km + a.m_y_k, a.m_z_k, a.torsion_k, a.local_load_k)
    }

    /// 📈️ Whether the line load of an action gives at least as much strong-axis moment as its entered moment, so its moment follows the shape of a uniform load.
    pub fn line_load_governs(member: &AluminiumMember, a: &MemberAction) -> bool {
        let line = (a.g_k_line + a.q_k_line) * member.length.powi(2) * span_factor(member.support).0;
        line != 0.0 && line.abs() >= a.m_y_k.abs()
    }

    fn scale(e: Fx, f: f64) -> Fx { (e.0 * f, e.1 * f, e.2 * f, e.3 * f, e.4 * f, e.5 * f, e.6 * f) }
    fn add(a: Fx, b: Fx) -> Fx { (a.0 + b.0, a.1 + b.1, a.2 + b.2, a.3 + b.3, a.4 + b.4, a.5 + b.5, a.6 + b.6) }

    fn sum<'a>(member: &AluminiumMember, actions: impl IntoIterator<Item = &'a MemberAction>) -> Fx {
        actions.into_iter().fold((0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0), |acc, a| add(acc, characteristic_effects(member, a)))
    }

    /// 🧭️ One choice of the acting loads of EN 1990 6.4.3: permanent actions that increase the effect, permanent actions that relieve it and the variable actions that act (a relieving variable action is left out).
    #[derive(Clone)]
    struct Arrangement<'a> {
        acting: Vec<&'a MemberAction>,
        relieving: Vec<&'a MemberAction>,
        variables: Vec<&'a MemberAction>,
        omitted: Vec<&'a MemberAction>,
    }

    impl Arrangement<'_> {
        fn relief(&self) -> String {
            let names = |rows: &[&MemberAction], mark: &str| rows.iter().map(|a| format!("{} {mark}", a.id)).collect::<Vec<_>>();
            let notes = [names(&self.relieving, "γ_G,inf"), names(&self.omitted, "× 0")].concat();
            if notes.is_empty() { String::new() } else { format!(" [{}]", notes.join(", ")) }
        }
    }

    const EXHAUSTIVE_ACTIONS: usize = 6;

    /// 🧭️ The arrangements of a member: every choice of increasing or relieving permanent actions and of acting or omitted variable ones, as in the shared combination vectors, so each effect and each interaction finds its worst case within one combination. Beyond [`EXHAUSTIVE_ACTIONS`] actions the choices are the one with all actions and those that follow the direction of each single effect.
    fn arrangements(member: &AluminiumMember) -> Vec<Arrangement<'_>> {
        use semio_s_artifact_norm_en1999_model::ActionKind as K;
        let actions: Vec<(&MemberAction, Fx)> = member.actions.iter().filter(|a| a.kind != K::Fire).map(|a| (a, characteristic_effects(member, a))).collect();
        let mut choices: Vec<Vec<usize>> = if actions.len() <= EXHAUSTIVE_ACTIONS {
            (0..1_usize << actions.len()).map(|mask| (0..actions.len()).filter(|i| mask >> i & 1 == 1).collect()).collect()
        } else {
            let component = |e: Fx| [e.0, e.1, e.2, e.3, e.4, e.5, e.6];
            std::iter::once(Vec::new()).chain((0..7).flat_map(|k| [1.0, -1.0].map(|direction| (k, direction))).map(|(k, direction)| (0..actions.len()).filter(|i| component(actions[*i].1)[k] * direction < 0.0).collect())).collect()
        };
        choices.sort();
        choices.dedup();
        choices
            .into_iter()
            .map(|relieved| {
                let pick = |permanent: bool, out: bool| actions.iter().enumerate().filter(|(i, (a, _))| (a.kind == K::Permanent) == permanent && relieved.contains(i) == out).map(|(_, (a, _))| *a).collect::<Vec<_>>();
                Arrangement { acting: pick(true, false), relieving: pick(true, true), variables: pick(false, false), omitted: pick(false, true) }
            })
            .collect()
    }

    /// 🔖️ The registry rows read by a set of combinations, for a check on their envelope.
    pub fn factor_ndps(combinations: &[GoverningEffects]) -> Vec<&'static str> {
        combinations.iter().flat_map(|g| g.ndps.iter().copied()).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
    }

    impl GoverningEffects {
        /// 🏷️ The combination with the actions it relieves or leaves out, for explanations.
        pub fn label(&self) -> String { format!("{}{}", self.combination, self.relief) }
    }

    fn effects(action_id: String, combination: &'static str, relief: String, e: Fx, ndps: Vec<&'static str>) -> GoverningEffects {
        GoverningEffects { action_id, combination, relief, ndps, n_ed: e.0, v_y_ed: e.1, v_z_ed: e.2, m_y_ed: e.3, m_z_ed: e.4, t_ed: e.5, f_loc_ed: e.6 }
    }

    fn permanent_id(member: &AluminiumMember) -> String {
        member.actions.iter().find(|a| a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Permanent).map_or_else(|| "G".into(), |a| a.id.clone())
    }

    /// ⚖️ EN 1990 (6.10a) and (6.10b) for every arrangement of [`arrangements`] and every leading variable action; a relieving permanent action takes γ_G,inf without K_FI and ξ. The checks keep the worst utilization over this set.
    pub fn uls_combinations(member: &AluminiumMember, params: &na_de::AnnexParams, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass) -> Vec<GoverningEffects> {
        uls_combinations_by(member, params, reliability_class, category_psi)
    }

    /// 🎚️ [`uls_combinations`] with the ψ values `weight(action, index)` in place of those of the action category.
    pub fn uls_combinations_by(member: &AluminiumMember, params: &na_de::AnnexParams, reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass, weight: impl Fn(&MemberAction, usize) -> f64) -> Vec<GoverningEffects> {
        use na_de::AnnexParams as P;
        use semio_s_plugin_norm_compliance::record_ndp_reads as record;
        let (k_fi, reliability) = record(|| reliability_class.k_fi(params.choice));
        let (gamma_g, gamma_q) = (params.gamma_g * k_fi, params.gamma_q * k_fi);
        let mut out = Vec::new();
        for arrangement in arrangements(member) {
            let g = sum(member, arrangement.acting.iter().copied());
            let (relieving, relieving_ndps) = record(|| if arrangement.relieving.is_empty() { sum(member, []) } else { scale(sum(member, arrangement.relieving.iter().copied()), semio_s_plugin_norm_compliance::ndp_number(P::GAMMA_G_INF, params.choice)) });
            let cited = |factors: &[&'static str]| if arrangement.acting.is_empty() { Vec::new() } else { factors.to_vec() };
            let variables = &arrangement.variables;
            if variables.is_empty() {
                let ndps = [cited(&[P::GAMMA_G]), if arrangement.acting.is_empty() { Vec::new() } else { reliability.clone() }, relieving_ndps].concat();
                out.push(effects(permanent_id(member), "uls-g", arrangement.relief(), add(scale(g, gamma_g), relieving), ndps));
                continue;
            }
            for (i, lead) in variables.iter().enumerate() {
                let lead_e = characteristic_effects(member, lead);
                let (companions, companion_ndps) = record(|| variables.iter().enumerate().filter(|(j, _)| *j != i).fold(relieving, |sum, (_, other)| add(sum, scale(characteristic_effects(member, other), gamma_q * weight(other, 0)))));
                let (psi_lead, lead_ndps) = record(|| weight(lead, 0));
                let common = [cited(&[P::GAMMA_G]), vec![P::GAMMA_Q], reliability.clone(), relieving_ndps.clone(), companion_ndps].concat();
                let a610 = add(add(scale(g, gamma_g), scale(lead_e, gamma_q * psi_lead)), companions);
                let b610 = add(add(scale(g, params.xi * gamma_g), scale(lead_e, gamma_q)), companions);
                out.push(effects(lead.id.clone(), "uls-610a", arrangement.relief(), a610, [common.clone(), lead_ndps].concat()));
                out.push(effects(lead.id.clone(), "uls-610b", arrangement.relief(), b610, [common, cited(&[P::XI])].concat()));
            }
        }
        out
    }

    fn category_psi(action: &MemberAction, index: usize) -> f64 { psi(action.category, index) }

    fn unfactored(member: &AluminiumMember) -> impl Iterator<Item = Arrangement<'_>> {
        arrangements(member).into_iter().filter(|a| a.relieving.is_empty())
    }

    /// 🔥 Accidental combinations of EN 1990 (6.11b) for fire: G + A_d + Σψ2·Q and, for each wind action as the leading one, with the ψ value the registry row `fire-leading-wind.psi-index` names (ψ1 of the German annex to EN 1991-1-2, taken for every annex as the larger value; recalled), the actions of kind `fire` being the indirect fire actions A_d and a relieving variable action left out.
    pub fn fire_combinations(member: &AluminiumMember) -> Vec<GoverningEffects> {
        fire_combinations_by(member, category_psi)
    }

    /// 🎚️ [`fire_combinations`] with the ψ values `weight(action, index)`.
    pub fn fire_combinations_by(member: &AluminiumMember, weight: impl Fn(&MemberAction, usize) -> f64) -> Vec<GoverningEffects> {
        let accidental = sum(member, member.actions.iter().filter(|a| a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Fire));
        unfactored(member)
            .flat_map(|arrangement| {
                let leads = arrangement.variables.iter().enumerate().filter(|(_, a)| a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Wind).map(|(i, _)| Some(i)).collect::<Vec<_>>();
                std::iter::once(None).chain(leads).map(move |lead| (arrangement.clone(), lead))
            })
            .map(|(arrangement, wind)| {
                let lead_id = wind.map(|i| arrangement.variables[i].id.clone()).unwrap_or_else(|| arrangement.variables.last().map_or_else(|| permanent_id(member), |a| a.id.clone()));
                let start = add(sum(member, arrangement.acting.iter().copied()), accidental);
                let (e, ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| arrangement.variables.iter().enumerate().fold(start, |sum, (i, a)| add(sum, scale(characteristic_effects(member, a), weight(a, if wind == Some(i) { semio_s_plugin_norm_compliance::ndp_common("ndp.en1999.fire-leading-wind.psi-index") as usize } else { 2 })))));
                effects(lead_id, "fire", arrangement.relief(), e, ndps)
            })
            .collect()
    }

    /// 🪟 EN 1990 serviceability combinations (`characteristic`, `frequent`, `quasiPermanent`) for every leading variable action; a relieving variable action is left out.
    pub fn sls_combinations(member: &AluminiumMember, kind: &str) -> Vec<GoverningEffects> {
        sls_combinations_by(member, kind, category_psi)
    }

    /// 🎚️ [`sls_combinations`] with the ψ values `weight(action, index)`.
    pub fn sls_combinations_by(member: &AluminiumMember, kind: &str, weight: impl Fn(&MemberAction, usize) -> f64) -> Vec<GoverningEffects> {
        let name: &'static str = match kind { "frequent" => "sls-freq", "quasiPermanent" => "sls-qp", _ => "sls-char" };
        let mut out = Vec::new();
        for arrangement in unfactored(member) {
            let g = sum(member, arrangement.acting.iter().copied());
            let variables = &arrangement.variables;
            if variables.is_empty() {
                out.push(effects(permanent_id(member), name, arrangement.relief(), g, Vec::new()));
            }
            for (i, lead) in variables.iter().enumerate() {
                let (e, ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
                    let lead_e = characteristic_effects(member, lead);
                    let leading = match kind {
                        "frequent" => scale(lead_e, weight(lead, 1)),
                        "quasiPermanent" => scale(lead_e, weight(lead, 2)),
                        _ => lead_e,
                    };
                    let companion = match kind { "frequent" | "quasiPermanent" => 2, _ => 0 };
                    variables.iter().enumerate().filter(|(j, _)| *j != i).fold(add(g, leading), |sum, (_, other)| add(sum, scale(characteristic_effects(member, other), weight(other, companion))))
                });
                out.push(effects(lead.id.clone(), name, arrangement.relief(), e, ndps));
            }
        }
        out
    }

    /// 🪟 Governing line load [N/m] of the EN 1990 characteristic combination (6.14b) and the registry rows of its ψ0: the permanent line loads with the variable ones that act in the same direction, one of them leading; a relieving variable load is left out.
    pub fn characteristic_line_load(actions: &[MemberAction]) -> (f64, Vec<&'static str>) {
        use semio_s_artifact_norm_en1999_model::ActionKind as K;
        let line = |a: &MemberAction| a.g_k_line + a.q_k_line;
        let permanent: f64 = actions.iter().filter(|a| a.kind == K::Permanent).map(line).sum();
        let mut governing = (permanent, Vec::new());
        for direction in [1.0, -1.0] {
            let acting: Vec<&MemberAction> = actions.iter().filter(|a| !matches!(a.kind, K::Permanent | K::Fire) && direction * line(a) > 0.0).collect();
            for (i, lead) in acting.iter().enumerate() {
                let candidate = semio_s_plugin_norm_compliance::record_ndp_reads(|| acting.iter().enumerate().filter(|(j, _)| *j != i).fold(permanent + line(lead), |sum, (_, a)| sum + psi(a.category, 0) * line(a)));
                if candidate.0.abs() > governing.0.abs() { governing = candidate; }
            }
        }
        governing
    }

    /// 🧰 A synthetic simply supported member that carries the actions of a connection, sheet or shell through the member combinations.
    pub fn proxy_member(id: &str, material_id: &str, length: f64, actions: &[MemberAction]) -> AluminiumMember {
        let l = length.max(1e-6);
        AluminiumMember {
            id: id.to_owned(),
            section_id: String::new(),
            material_id: material_id.to_owned(),
            length: l,
            support: SupportCondition::SimplySupported,
            buckling_length_y: l,
            buckling_length_z: l,
            buckling_length_t: l,
            ltb_length: l,
            c1: 1.0,
            restrained_ltb: true,
            bearing_length: 0.0,
            transverse_weld: false,
            transverse_weld_offset: 0.0,
            actions: actions.to_vec(),
        }
    }

    pub fn connection_proxy(conn: &AluminiumConnection) -> AluminiumMember {
        proxy_member(&conn.id, &conn.material_id, 1.0, &conn.actions)
    }

    pub fn sheet_proxy(sheet: &ColdFormedSheet) -> AluminiumMember {
        proxy_member(&sheet.id, &sheet.material_id, sheet.span, &sheet.actions)
    }

    /// 🫙 The shell as a member whose forces are membrane stresses [Pa]; line loads have no meaning on them and are left out.
    pub fn shell_proxy(shell: &AluminiumShell) -> AluminiumMember {
        let stresses: Vec<MemberAction> = shell.actions.iter().map(|a| MemberAction { g_k_line: 0.0, q_k_line: 0.0, ..a.clone() }).collect();
        proxy_member(&shell.id, &shell.material_id, shell.length, &stresses)
    }
}


#[path = "🏷️choice-names/🦀️.rs"]
mod choice_names;
pub use choice_names::*;

#[path = "🏷️field-names/🦀️.rs"]
mod field_names;
pub use field_names::*;

#[path = "🔩️alloys-and-sections/🦀️.rs"]
pub mod part_1_1;

#[path = "🔥️fire/🦀️.rs"]
pub mod part_1_2;

#[path = "🔄️fatigue/🦀️.rs"]
pub mod part_1_3;

#[path = "🧩️joints/🦀️.rs"]
pub mod joints;

#[path = "🫙️thin-wall/🦀️.rs"]
pub mod part_1_4_1_5;

#[path = "🦴️web-stiffener/🦀️.rs"]
pub mod web_stiffener;

/// 🗜️ Keeps the load and fire reductions of a failing combination that is not the governing one: every at-most value of the kept check falls to the smallest any failing combination asks for, so applying them clears all combinations.
fn tighten(kept: &mut CheckResult, other: &CheckResult) {
    use semio_s_plugin_norm_compliance::{CheckStatus, Remedy, RemedyBound};
    if kept.status != CheckStatus::Fail || other.status != CheckStatus::Fail { return; }
    let reduces = |r: &Remedy| r.applicable && r.bound == RemedyBound::AtMost && (r.target.path.contains(".actions[id=") || r.target.path.starts_with("fireScenarios["));
    for remedy in other.remedies.iter().filter(|r| reduces(r)) {
        match kept.remedies.iter_mut().find(|k| reduces(k) && k.target.path == remedy.target.path && k.options.is_empty() == remedy.options.is_empty()) {
            Some(k) => if remedy.required.value.abs() < k.required.value.abs() { k.required = remedy.required.clone(); },
            None => kept.remedies.push(remedy.clone()),
        }
    }
    let mut joint: Vec<String> = Vec::new();
    for r in kept.remedies.iter().filter(|r| reduces(r) && !r.options.is_empty()) {
        if !joint.contains(&r.target.path) { joint.push(r.target.path.clone()); }
    }
    for r in kept.remedies.iter_mut().filter(|r| reduces(r) && !r.options.is_empty()) { r.options = joint.clone(); }
}

/// 🩹 Keeps, per check id, the governing result ([`CheckResult::verdict_cmp`]) over the evaluated combinations (first-seen order).
pub fn worst_by_id(sets: Vec<Vec<CheckResult>>) -> Vec<CheckResult> {
    let mut out: Vec<CheckResult> = Vec::new();
    let mut index: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for set in sets {
        for c in set {
            match index.get(&c.id) {
                Some(&i) => {
                    if c.verdict_cmp(&out[i]).is_gt() {
                        let other = std::mem::replace(&mut out[i], c);
                        tighten(&mut out[i], &other);
                    } else {
                        tighten(&mut out[i], &c);
                    }
                }
                None => {
                    index.insert(c.id.clone(), out.len());
                    out.push(c);
                }
            }
        }
    }
    out
}
//#endregion 🔖️ComplianceHelpers
