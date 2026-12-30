//! 🧮️ The EN 1990 combination rule of the EN 1993 checks (Eq. 6.10, 6.11b and 6.14b; Eq. 6.10 is allowed with every annex and never below the pair 6.10a/b): the characteristic load cases of a member, a joint, a part or the frame are combined so that every effect gets its own governing combination. A relieving permanent action takes γ_G,inf, a relieving variable action is left out, every source leads once, one accidental action acts at a time with ψ₁ of the leading variable action. Checked against the language-neutral vectors of the norm registry (`📇️registry/🧮️combination-vectors`).

use super::*;
use semio_s_artifact_norm_en1993_model::{ActionKind, DesignAction};

type Cited = (f64, Vec<&'static str>);
type Part<'a> = Option<(f64, Vec<&'a [&'static str]>)>;

/// ⚖️ The class of an action in the combination rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionClass {
    Permanent,
    Variable,
    Accidental,
}

/// 🏋️ One characteristic action with its effects. Actions of one `source` are one action: its permanent parts share γ_G, its variable parts lead together but each part may be absent.
#[derive(Clone, Debug)]
pub struct CaseAction {
    pub id: String,
    pub source: String,
    pub class: ActionClass,
    pub psi: [Cited; 3],
    pub effects: Vec<f64>,
}

/// 🔢️ The partial factors of the fundamental combination with the registry ids they were read from.
#[derive(Clone, Debug)]
pub struct RuleFactors {
    pub permanent_sup: Cited,
    pub permanent_inf: Cited,
    pub variable: Cited,
}

/// 🧾️ One combination: the total factor of every action and the registry ids it rests on; `standard` marks the combinations without any relief.
#[derive(Clone, Debug)]
pub struct Combination {
    pub id: String,
    pub situation: &'static str,
    pub factors: Vec<f64>,
    pub standard: bool,
    pub ndps: Vec<&'static str>,
}

impl Combination {
    pub fn effects(&self, actions: &[CaseAction]) -> Vec<f64> {
        let width = actions.first().map_or(0, |a| a.effects.len());
        (0..width).map(|k| actions.iter().zip(&self.factors).map(|(a, f)| f * a.effects[k]).sum()).collect()
    }
}

fn units(actions: &[CaseAction]) -> Vec<Vec<usize>> {
    let mut units: Vec<Vec<usize>> = Vec::new();
    for (i, action) in actions.iter().enumerate() {
        let shared = action.class == ActionClass::Permanent;
        match units.iter_mut().find(|u| shared && actions[u[0]].class == ActionClass::Permanent && actions[u[0]].source == action.source) {
            Some(unit) => unit.push(i),
            None => units.push(vec![i]),
        }
    }
    units
}

fn unit_effects(actions: &[CaseAction], unit: &[usize]) -> Vec<f64> {
    (0..actions[unit[0]].effects.len()).map(|k| unit.iter().map(|&i| actions[i].effects[k]).sum()).collect()
}

fn relief_of(actions: &[CaseAction], units: &[Vec<usize>], relieved: impl Fn(usize) -> bool) -> Vec<bool> {
    let mut out = vec![false; actions.len()];
    units.iter().enumerate().filter(|(u, unit)| actions[unit[0]].class != ActionClass::Accidental && relieved(*u)).for_each(|(_, unit)| unit.iter().for_each(|&i| out[i] = true));
    out
}

/// 🧭️ The relief of every single effect in both directions: the actions that work against it.
pub fn directional_reliefs(actions: &[CaseAction]) -> Vec<Vec<bool>> {
    let units = units(actions);
    let sums: Vec<Vec<f64>> = units.iter().map(|u| unit_effects(actions, u)).collect();
    let mut out = vec![vec![false; actions.len()]];
    for k in 0..actions.first().map_or(0, |a| a.effects.len()) {
        for direction in [1.0, -1.0] {
            let relief = relief_of(actions, &units, |u| direction * sums[u][k] < 0.0);
            if !out.contains(&relief) {
                out.push(relief);
            }
        }
    }
    out
}

/// 🔢️ The number of opposing actions up to which every subset is tried; above it only the relief per effect.
pub const EXHAUSTIVE_ACTIONS: usize = 8;

fn opposing(sums: &[Vec<f64>]) -> Vec<usize> {
    (0..sums.len()).filter(|&u| sums.iter().any(|other| sums[u].iter().zip(other).any(|(a, b)| a * b < 0.0))).collect()
}

/// 🔀️ Every subset of the actions that work against another action in some effect, so interactions of several effects find their worst single combination; above [`EXHAUSTIVE_ACTIONS`] the relief per effect.
pub fn exhaustive_reliefs(actions: &[CaseAction]) -> Vec<Vec<bool>> {
    let units = units(actions);
    let sums: Vec<Vec<f64>> = units.iter().map(|u| unit_effects(actions, u)).collect();
    let free: Vec<usize> = opposing(&sums).into_iter().filter(|&u| actions[units[u][0]].class != ActionClass::Accidental).collect();
    if free.len() > EXHAUSTIVE_ACTIONS || sums.first().is_some_and(|s| s.len() == 1) {
        return directional_reliefs(actions);
    }
    (0..1_usize << free.len()).map(|mask| relief_of(actions, &units, |u| free.iter().position(|&f| f == u).is_some_and(|bit| mask >> bit & 1 == 1))).collect()
}

fn opposing_units(actions: &[CaseAction]) -> usize {
    let units = units(actions);
    let sums: Vec<Vec<f64>> = units.iter().map(|u| unit_effects(actions, u)).collect();
    opposing(&sums).into_iter().filter(|&u| actions[units[u][0]].class != ActionClass::Accidental).count()
}

/// 🔢️ The number of load cases of a member that work against another one in some effect when it exceeds [`EXHAUSTIVE_ACTIONS`], so its interactions rest on the relief per effect only.
pub fn unexhausted_opposition(document: &En1993Snapshot, member_id: &str) -> Option<usize> {
    let count = opposing_units(&case_actions(document, &member_effect_rows(document, member_id)));
    (count > EXHAUSTIVE_ACTIONS).then_some(count)
}

/// 🧮️ The combinations of the actions for the given reliefs (the first relief is empty): `uls` with the fundamental 6.10 and the accidental 6.11b, `sls` with the characteristic 6.14b.
pub fn combinations(actions: &[CaseAction], factors: &RuleFactors, reliefs: &[Vec<bool>]) -> Vec<Combination> {
    let mut out: Vec<Combination> = Vec::new();
    let mut push = |id: String, situation: &'static str, standard: bool, parts: Vec<Part<'_>>| {
        let row: Vec<f64> = parts.iter().map(|p| p.as_ref().map_or(0.0, |p| p.0)).collect();
        if out.iter().any(|c| c.situation == situation && c.factors == row) {
            return;
        }
        let mut ndps: Vec<&'static str> = parts.iter().flatten().flat_map(|p| p.1.iter().flat_map(|ids| ids.iter().copied())).collect();
        ndps.sort_unstable();
        ndps.dedup();
        out.push(Combination { id, situation, factors: row, standard, ndps });
    };
    for (r, relief) in reliefs.iter().enumerate() {
        let standard = r == 0;
        let present: Vec<usize> = (0..actions.len()).filter(|&i| actions[i].class == ActionClass::Variable && !relief[i]).collect();
        let mut leads: Vec<Option<usize>> = present.iter().enumerate().filter(|(at, i)| present[..*at].iter().all(|j| actions[*j].source != actions[**i].source)).map(|(_, i)| Some(*i)).collect();
        if leads.is_empty() {
            leads.push(None);
        }
        let named = |lead: Option<usize>| lead.map_or(String::new(), |i| format!("-{}", actions[i].id));
        let without: String = (0..actions.len()).filter(|&i| relief[i] && actions[i].class == ActionClass::Variable).map(|i| format!("-without-{}", actions[i].id)).collect();
        let inferior: String = (0..actions.len()).filter(|&i| relief[i] && actions[i].class == ActionClass::Permanent).map(|i| format!("-inf-{}", actions[i].id)).collect();
        for &lead in &leads {
            let leads_with = |i: usize| lead.is_some_and(|l| actions[l].source == actions[i].source);
            let parts = (0..actions.len())
                .map(|i| match actions[i].class {
                    ActionClass::Permanent if relief[i] => Some((factors.permanent_inf.0, vec![factors.permanent_inf.1.as_slice()])),
                    ActionClass::Permanent => Some((factors.permanent_sup.0, vec![factors.permanent_sup.1.as_slice()])),
                    ActionClass::Variable if relief[i] => None,
                    ActionClass::Variable if leads_with(i) => Some((factors.variable.0, vec![factors.variable.1.as_slice()])),
                    ActionClass::Variable => Some((factors.variable.0 * actions[i].psi[0].0, vec![factors.variable.1.as_slice(), actions[i].psi[0].1.as_slice()])),
                    ActionClass::Accidental => None,
                })
                .collect();
            let form = if lead.is_none() { "g" } else { "6.10" };
            push(format!("uls-{form}{}{inferior}{without}", named(lead)), "uls", standard, parts);
            let reduced_by = |psi_lead: Option<usize>, psi: usize, accidental: Option<usize>| -> Vec<Part<'_>> {
                (0..actions.len())
                    .map(|i| match actions[i].class {
                        ActionClass::Permanent => Some((1.0, Vec::new())),
                        ActionClass::Variable if relief[i] => None,
                        ActionClass::Variable if leads_with(i) => Some(psi_lead.map_or((1.0, Vec::new()), |k| (actions[i].psi[k].0, vec![actions[i].psi[k].1.as_slice()]))),
                        ActionClass::Variable => Some((actions[i].psi[psi].0, vec![actions[i].psi[psi].1.as_slice()])),
                        ActionClass::Accidental => (accidental == Some(i)).then(|| (1.0, Vec::new())),
                    })
                    .collect()
            };
            push(format!("sls-char{}{without}", named(lead)), "sls", standard, reduced_by(None, 0, None));
            for k in (0..actions.len()).filter(|&k| actions[k].class == ActionClass::Accidental) {
                push(format!("uls-6.11-{}{}{without}", actions[k].id, named(lead)), "uls", standard, reduced_by(Some(1), 2, Some(k)));
            }
        }
    }
    out
}

pub(crate) fn dominated(row: &[f64], by: &[f64]) -> bool {
    row.iter().zip(by).all(|(a, b)| *a == 0.0 || (a * b > 0.0 && a.abs() <= b.abs() * (1.0 + 1e-12)))
}

/// ✂️ Keeps every standard combination and of the others only those that no kept combination of the same situation covers in every effect with the same sign; every EN 1993 utilisation grows with the magnitude of its effects.
fn envelope(rows: Vec<(Combination, Vec<f64>)>) -> Vec<(Combination, Vec<f64>)> {
    let mut kept: Vec<(Combination, Vec<f64>)> = Vec::new();
    for (combination, values) in rows {
        if !combination.standard && kept.iter().any(|(k, v)| k.situation == combination.situation && dominated(&values, v)) {
            continue;
        }
        kept.retain(|(k, v)| k.standard || k.situation != combination.situation || !dominated(v, &values));
        kept.push((combination, values));
    }
    kept
}

fn factors_of(document: &En1993Snapshot) -> semio_s_plugin_norm_compliance::ActionFactors {
    semio_s_plugin_norm_compliance::ActionFactors::new(document.annex, document.reliability_class, semio_s_plugin_norm_compliance::DesignSituation::Persistent)
}

fn read(value: impl FnOnce() -> f64) -> Cited {
    semio_s_plugin_norm_compliance::record_ndp_reads(value)
}

/// 🔖️ A factor of a permanent action without the registry id of its counterpart: the shared rule reads γ_G,sup and γ_G,inf together, a combination rests on the one it uses.
fn read_one_of_pair(value: impl FnOnce() -> f64, counterpart: &str) -> Cited {
    let (factor, mut ids) = read(value);
    ids.retain(|id| !id.contains(counterpart));
    (factor, ids)
}

/// 🔢️ The partial factors of the annex and the reliability class of the document; K_FI scales γ_G,sup and γ_Q only (EN 1990 B3.3).
pub fn rule_factors(document: &En1993Snapshot) -> RuleFactors {
    RuleFactors {
        permanent_sup: read_one_of_pair(|| factors_of(document).gamma_g_sup(), ".gG_inf."),
        permanent_inf: read_one_of_pair(|| factors_of(document).gamma_g_inf(), ".gG_sup."),
        variable: read(|| factors_of(document).gamma_q_building()),
    }
}

/// ⚖️ EN 1990 ψ₀/ψ₁/ψ₂ by action category (Table A1.1 and DIN EN 1990/NA Table NA.A.1.1); a category without a registered row counts in full.
pub fn psi_factors(category: &str, annex: AnnexChoice) -> (f64, f64, f64) {
    let [a, b, c] = psi_cited(category, annex);
    (a.0, b.0, c.0)
}

fn psi_cited(category: &str, annex: AnnexChoice) -> [Cited; 3] {
    let key = match category {
        "shopping" => "retail",
        other => semio_s_plugin_norm_compliance::action_factors::canonical_category(other),
    };
    let known = !key.is_empty() && semio_s_plugin_norm_compliance::record_ndp_reads(|| semio_s_plugin_norm_compliance::action_factors::psi_row_of_key(annex, key)).0.is_some();
    let row = if known { format!("ndp.en1990.psi.{key}") } else { "ndp.en1993.psi-self".to_owned() };
    [0, 1, 2].map(|index| read(|| semio_s_plugin_norm_compliance::ndp_number(&format!("{row}.{index}"), annex)))
}

/// 🏋️ The actions behind effect rows keyed by load case: the rows of one load case add up; imposed loads of one category are one source, every other load case is its own.
pub fn case_actions(document: &En1993Snapshot, rows: &[(String, Vec<f64>)]) -> Vec<CaseAction> {
    let mut out: Vec<CaseAction> = Vec::new();
    for (id, effects) in rows {
        if let Some(known) = out.iter_mut().find(|a| a.id == *id) {
            known.effects.iter_mut().zip(effects).for_each(|(sum, e)| *sum += e);
            continue;
        }
        let Some(case) = document.load_cases.iter().find(|c| c.id == *id) else { continue };
        let class = match case.kind {
            ActionKind::Permanent => ActionClass::Permanent,
            ActionKind::Accidental => ActionClass::Accidental,
            ActionKind::Imposed | ActionKind::Wind | ActionKind::Snow => ActionClass::Variable,
        };
        let source = if case.kind == ActionKind::Imposed { format!("imposed:{}", case.category) } else { format!("case:{}", case.id) };
        out.push(CaseAction { id: id.clone(), source, class, psi: if class == ActionClass::Variable { psi_cited(&case.category, document.annex) } else { Default::default() }, effects: effects.clone() });
    }
    out
}

/// 🧮️ The design values of one combination, in the order of the effect rows it was formed from.
#[derive(Clone, Debug)]
pub struct CombinedRow {
    pub combination_id: String,
    pub situation: String,
    pub values: Vec<f64>,
    pub ndps: Vec<&'static str>,
}

/// 🧮️ The governing combinations of effect rows keyed by load case; no row at all without a combined effect.
pub fn combine_rows(document: &En1993Snapshot, rows: &[(String, Vec<f64>)]) -> Vec<CombinedRow> {
    let actions = case_actions(document, rows);
    let combined = combinations(&actions, &rule_factors(document), &exhaustive_reliefs(&actions));
    let valued = combined.into_iter().map(|c| (c.effects(&actions), c)).map(|(values, c)| (c, values));
    let relevant = valued.filter(|(c, values)| values.iter().any(|v| *v != 0.0) || (c.standard && (c.situation == "sls" || !c.id.starts_with("uls-g"))));
    envelope(relevant.collect()).into_iter().map(|(c, values)| CombinedRow { combination_id: c.id, situation: c.situation.into(), values, ndps: c.ndps }).collect()
}

/// 🧮 Combined scalar design effect from characteristic forces linked to load cases.
#[derive(Clone, Debug)]
pub struct CombinedScalar {
    pub combination_id: String,
    pub situation: String,
    pub value: f64,
    pub ndps: Vec<&'static str>,
}

pub fn combine_scalar_forces(document: &En1993Snapshot, forces: &[(String, f64)]) -> Vec<CombinedScalar> {
    let rows: Vec<(String, Vec<f64>)> = forces.iter().map(|(id, force)| (id.clone(), vec![*force])).collect();
    combine_rows(document, &rows).into_iter().map(|r| CombinedScalar { combination_id: r.combination_id, situation: r.situation, value: r.values.first().copied().unwrap_or(0.0), ndps: r.ndps }).collect()
}

/// 🎯️ The largest design force of one direction as a magnitude, with the combination and the registry ids behind it; zero and `—` when no combination acts in that direction.
#[derive(Clone, Debug)]
pub struct Peak {
    pub value: f64,
    pub combination_id: String,
    pub ndps: Vec<&'static str>,
}

/// 🎯️ The ultimate peak of `demand` over the scalar combinations; `demand` is the signed force of the wanted direction or its magnitude.
pub fn peak_scalar(effects: &[CombinedScalar], demand: impl Fn(f64) -> f64) -> Peak {
    let governing = effects.iter().filter(|e| e.situation == "uls" && demand(e.value) > 0.0).fold(None::<&CombinedScalar>, |best, e| if best.is_none_or(|b| demand(e.value) > demand(b.value)) { Some(e) } else { best });
    governing.map_or_else(|| Peak { value: 0.0, combination_id: "—".into(), ndps: Vec::new() }, |e| Peak { value: demand(e.value), combination_id: e.combination_id.clone(), ndps: e.ndps.clone() })
}

/// ↔️ The governing direction of a scalar force with different resistances: the peak with the larger utilisation and whether it is the negative direction.
pub fn governing_direction(effects: &[CombinedScalar], positive_rd: f64, negative_rd: f64) -> (Peak, bool) {
    let (positive, negative) = (peak_scalar(effects, |v| v), peak_scalar(effects, |v| -v));
    if negative.value * positive_rd > positive.value * negative_rd { (negative, true) } else { (positive, false) }
}

/// 🧮 Combined design effects for one member (EN 1990 §6.4.3 + DE NA ψ).
#[derive(Clone, Debug)]
pub struct CombinedEffects {
    pub combination_id: String,
    pub situation: String,
    pub action: DesignAction,
    pub ndps: Vec<&'static str>,
}

/// 🧮 The design effects of a member: its explicit member actions combined by EN 1990, or, for a `FrameDerived` member force basis, the frame envelope of [`frame_derived_effects`].
pub fn combine_member_actions(document: &En1993Snapshot, member_id: &str) -> Vec<CombinedEffects> {
    frame_derived_effects(document, member_id).unwrap_or_else(|| combine_explicit_member_actions(document, member_id))
}

/// 📋️ The characteristic effect rows `[N, V_y, V_z, M_y, M_z, T]` of a member keyed by load case.
pub fn member_effect_rows(document: &En1993Snapshot, member_id: &str) -> Vec<(String, Vec<f64>)> {
    document.member_actions.iter().filter(|a| a.member_id == member_id).map(|a| (a.load_case_id.clone(), vec![a.action.n, a.action.vy, a.action.vz, a.action.my, a.action.mz, a.action.t])).collect()
}

fn combine_explicit_member_actions(document: &En1993Snapshot, member_id: &str) -> Vec<CombinedEffects> {
    let at = |r: &CombinedRow, k: usize| r.values.get(k).copied().unwrap_or(0.0);
    combine_rows(document, &member_effect_rows(document, member_id))
        .into_iter()
        .map(|r| CombinedEffects { action: DesignAction { n: at(&r, 0), vy: at(&r, 1), vz: at(&r, 2), my: at(&r, 3), mz: at(&r, 4), t: at(&r, 5) }, combination_id: r.combination_id, situation: r.situation, ndps: r.ndps })
        .collect()
}

pub fn uls_rows(effects: &[CombinedEffects]) -> Vec<&CombinedEffects> {
    effects.iter().filter(|e| e.situation == "uls").collect()
}

/// 🧾 The registry ids the ultimate rows rest on, for the citation of a check that uses their peak.
pub fn uls_ndps(effects: &[CombinedEffects]) -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = uls_rows(effects).iter().flat_map(|row| row.ndps.iter().copied()).collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// 🎯 The row of situation `sit` with the largest `demand`, the effect or the utilisation of the check that asks; the first of equal rows.
pub fn governing_row<'a>(effects: &'a [CombinedEffects], sit: &str, demand: impl Fn(&CombinedEffects) -> f64) -> Option<&'a CombinedEffects> {
    effects.iter().filter(|e| e.situation == sit).fold(None, |best: Option<&CombinedEffects>, e| if best.is_none_or(|b| demand(e) > demand(b)) { Some(e) } else { best })
}

/// 🔥️ The reduction η_fi from the ultimate design effect to the fire situation (simplification of EN 1993-1-2 2.4.2(3)): 0.65, or 0.7 as soon as a storage load (category E) acts on the member or its frame.
pub fn fire_load_reduction(document: &En1993Snapshot, member_id: &str) -> f64 {
    let derived = document.frame_member_bases.iter().any(|b| b.member_id == member_id && b.basis == semio_s_artifact_norm_en1993_model::MemberForceBasis::FrameDerived);
    let own = document.member_actions.iter().filter(|a| a.member_id == member_id).map(|a| a.load_case_id.as_str());
    let framed = document.frame_actions.iter().filter(|_| derived).map(|a| a.load_case_id.as_str());
    let storage = own.chain(framed).any(|id| document.load_cases.iter().any(|c| c.id == id && c.kind == ActionKind::Imposed && semio_s_plugin_norm_compliance::action_factors::canonical_category(&c.category) == "storage"));
    semio_s_plugin_norm_compliance::ndp_number(if storage { "ndp.en1993.1-2.eta-fi.storage" } else { "ndp.en1993.1-2.eta-fi.general" }, document.annex)
}

/// 🤝 Shear and tension (magnitudes, N) of a joint from ONE ultimate combination with its registry ids; a compressed joint has the tension 0.
pub struct JointForces {
    pub shear: f64,
    pub tension: f64,
    /// 🧲 The axial force as a magnitude in either direction, for welds and plates that carry compression too.
    pub axial: f64,
    pub combination_id: String,
    pub ndps: Vec<&'static str>,
}

/// 🤝 The shear and tension pairs of a joint, one per ultimate combination of its characteristic load-case rows.
pub fn joint_force_pairs(document: &En1993Snapshot, joint: &semio_s_artifact_norm_en1993_model::SteelJoint) -> Vec<JointForces> {
    let rows: Vec<(String, Vec<f64>)> = joint.actions.iter().map(|a| (a.load_case_id.clone(), vec![a.shear, a.tension])).collect();
    combine_rows(document, &rows).into_iter().filter(|r| r.situation == "uls").map(|r| JointForces { shear: r.values[0].abs(), tension: r.values[1].max(0.0), axial: r.values[1].abs(), combination_id: r.combination_id, ndps: r.ndps }).collect()
}
