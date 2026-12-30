//! 🧮️ EN 1992 design effects: EN 1990 combination of member actions and the governing effect.

use super::*;
use semio_s_plugin_norm_compliance::{record_ndp_reads, ActionFactors, DesignSituation};

/// 📦 Design effects after EN 1990 combination (SI) at the section `place` = x / L of the member, with the factored line and mid-span (cantilever: tip) point load that cause them and the registry rows of the factors the combination multiplies; a sagging moment is positive.
#[derive(Clone, Debug)]
pub struct DesignEffects {
    pub m_ed: f64,
    pub n_ed: f64,
    pub v_ed: f64,
    pub t_ed: f64,
    pub v_ed_punch: f64,
    pub line: f64,
    pub point: f64,
    pub place: f64,
    pub combination_id: String,
    pub situation: String,
    pub reads: Vec<&'static str>,
}

impl DesignEffects {
    /// 🚨 Whether the combination is held against the accidental resistance factors (EN 1992-1-1 2.4.2.4, Table 2.1N).
    pub fn is_accidental(&self) -> bool {
        self.situation == "accidental"
    }

    /// 🙃 Whether the moment puts the top fibre in tension; moments below 1 mN·m count as none.
    pub fn is_hogging(&self) -> bool {
        self.m_ed < -1.0e-3
    }
}

/// 🗝️ The registry key `ndp.en1990.psi.<key>` of a ψ category; the accidental category has no row and carries (1, 1, 1).
pub fn psi_key(category: semio_s_artifact_norm_en1992_model::PsiCategory) -> &'static str {
    use semio_s_artifact_norm_en1992_model::PsiCategory as C;
    match category {
        C::Office | C::SelfWeight => "office",
        C::Residential => "residential",
        C::Congregation => "congregation",
        C::Shopping => "retail",
        C::Storage => "storage",
        C::Snow => "snow",
        C::SnowHigh => "snow_high",
        C::Wind => "wind",
        C::Temperature => "temperature",
        C::Accidental => "",
    }
}

/// 📊 ψ0, ψ1, ψ2 of a category from the registry rows of the annex of `factors`.
pub fn psi_factors(factors: &ActionFactors, category: semio_s_artifact_norm_en1992_model::PsiCategory) -> (f64, f64, f64) {
    factors.psi(psi_key(category)).as_tuple()
}

/// 📐 M, N, V, T, punching shear, line load and point load of one action or combination (SI).
type Eff = [f64; 7];

/// 🧾 A factor with the registry rows it is read from.
type Factor = (f64, Vec<&'static str>);

/// 📐 Moment (sagging positive) at `s` = x / L of an end span of a continuous member, one of two equal spans under full load: supported at 0, clamped at 1, under a line load `q` and a mid-span point load `p`.
pub fn end_span_moment(span: f64, q: f64, p: f64, s: f64) -> f64 {
    q * span * span * s * (3.0 - 4.0 * s) / 8.0 + p * span * (5.0 * s / 16.0 - (s - 0.5).max(0.0))
}

/// 📍 The section of the largest [`end_span_moment`] in the span: 3/8 under a line load, 1/2 under a point load, between them under both.
fn end_span_place(span: f64, q: f64, p: f64) -> f64 {
    let moment = |s: f64| end_span_moment(span, q, p, s).abs();
    [0.375, 0.375 + 5.0 * p / (16.0 * q * span), 0.5].into_iter().filter(|s| (0.375..=0.5).contains(s)).max_by(|a, b| moment(*a).total_cmp(&moment(*b))).unwrap_or(0.375)
}

/// 🧱 Whether the section `place` = x / L is the clamped support of a member with derived moments: the end of an end span, the start of every other member.
pub fn at_support(support: SupportCondition, place: f64) -> bool {
    place == if support == SupportCondition::Continuous { 1.0 } else { 0.0 }
}

/// 📏 Moment (sagging positive) and shear of a line load `q` and a point load `p` at the section `place`: mid-span of a simple span, the clamped end of a cantilever with the point load at its tip, the end or the middle of a span clamped at both ends (inner span of a continuous member), the inner support or the span section of an end span.
fn line_effects(support: SupportCondition, span: f64, q: f64, p: f64, place: f64) -> (f64, f64) {
    let l = span.max(1e-6);
    match support {
        SupportCondition::SimplySupported => (q * l * l / 8.0 + p * l / 4.0, q * l / 2.0 + p / 2.0),
        SupportCondition::Cantilever => (-q * l * l / 2.0 - p * l, q * l + p),
        SupportCondition::Continuous => (end_span_moment(l, q, p, place), if at_support(support, place) { 5.0 * q * l / 8.0 + 11.0 * p / 16.0 } else { 5.0 * p / 16.0 }),
        SupportCondition::Fixed if place > 0.0 => (q * l * l / 24.0 + p * l / 8.0, p / 2.0),
        SupportCondition::Fixed => (-q * l * l / 12.0 - p * l / 8.0, q * l / 2.0 + p / 2.0),
    }
}

/// 📍 The sections x / L of a member whose moments are checked: the support and the span of a member clamped or continuous at both ends with derived moments, one section otherwise.
fn places(member: &RcMember) -> &'static [f64] {
    let derived = !member.use_fem && (member.udl != 0.0 || member.actions.iter().any(|a| a.source != semio_s_artifact_norm_en1992_model::ActionSource::External));
    match member.support {
        SupportCondition::Fixed if derived => &[0.5, 0.0],
        SupportCondition::Continuous if derived => &[0.375, 1.0],
        SupportCondition::Cantilever => &[0.0],
        SupportCondition::SimplySupported | SupportCondition::Continuous | SupportCondition::Fixed => &[0.5],
    }
}

/// 🏋️ The characteristic effects of `action` at `place`; a moment given for a member with two checked sections acts where it has the sign of the section (hogging at the support, sagging in the span), so it never relieves the other one.
fn characteristic_effects(member: &RcMember, action: &LoadCaseActions, place: f64) -> Eff {
    use semio_s_artifact_norm_en1992_model::{ActionKind, ActionSource};
    if action.source == ActionSource::External || member.use_fem {
        let elsewhere = places(member).len() > 1 && (action.m_k < 0.0) != at_support(member.support, place);
        return [if elsewhere { 0.0 } else { action.m_k }, action.n_k, action.v_k, action.t_k, action.v_k_punch, 0.0, 0.0];
    }
    let q = if matches!(action.kind, ActionKind::Permanent | ActionKind::Prestress) { action.g_k_line } else { action.q_k_line };
    let (m, v) = line_effects(member.support, member.span, q, action.point_force, place);
    [m, action.n_k, v, action.t_k, action.v_k_punch, q, action.point_force]
}

/// 🏋️ The characteristic effects of a member or an anchor by the kind of their action; every permanent row is one source (EN 1990 Table A1.2(B), Note 3).
#[derive(Clone, Debug, Default)]
pub struct CharacteristicActions<'a> {
    permanents: Vec<(&'a str, Eff)>,
    prestress: Eff,
    variables: Vec<(&'a LoadCaseActions, Eff)>,
    accidentals: Vec<(&'a LoadCaseActions, Eff)>,
}

impl<'a> CharacteristicActions<'a> {
    /// 🧺 Sorts `actions` by kind with the characteristic `effect` of each.
    pub fn of(actions: &'a [LoadCaseActions], effect: impl Fn(&LoadCaseActions) -> Eff) -> Self {
        use semio_s_artifact_norm_en1992_model::ActionKind as K;
        actions.iter().fold(Self::default(), |mut sorted, action| {
            let e = effect(action);
            match action.kind {
                K::Permanent => sorted.permanents.push((&action.id, e)),
                K::Prestress => sorted.prestress = plus(sorted.prestress, e),
                K::Accidental => sorted.accidentals.push((action, e)),
                K::Imposed | K::Snow | K::Wind => sorted.variables.push((action, e)),
            }
            sorted
        })
    }
}

/// 🧭 Whether two variable actions come from one source and lead together: imposed loads of one category, all snow or all wind.
fn same_source(a: &LoadCaseActions, b: &LoadCaseActions) -> bool {
    a.kind == b.kind && (a.kind != semio_s_artifact_norm_en1992_model::ActionKind::Imposed || a.category == b.category)
}

/// 🧺 The sets of actions that are adverse together for some effect, the empty set first and the set of all last.
fn adverse_sets(effects: &[Eff]) -> Vec<Vec<usize>> {
    let n = effects.len();
    if n <= EXHAUSTIVE_ACTIONS {
        return (0..1usize << n).map(|set| (0..n).filter(|j| set >> j & 1 == 1).collect()).collect();
    }
    let scale: Eff = std::array::from_fn(|k| effects.iter().map(|e| e[k].abs()).fold(0.0, f64::max).max(1e-12));
    let signs = &[-1.0, 0.0, 1.0];
    let coupled = signs.iter().flat_map(|m| signs.iter().flat_map(move |n| signs.iter().map(move |v| [*m, *n, *v, 0.0, 0.0, 0.0, 0.0])));
    let single = [3, 4].into_iter().flat_map(|k| [1.0, -1.0].map(|sign| std::array::from_fn(|i| if i == k { sign } else { 0.0 })));
    let all: Vec<usize> = (0..n).collect();
    let mut sets = coupled.chain(single).fold(vec![Vec::new()], |mut sets: Vec<Vec<usize>>, direction: Eff| {
        let set: Vec<usize> = (0..n).filter(|j| (0..scale.len()).map(|k| direction[k] * effects[*j][k] / scale[k]).sum::<f64>() > 0.0).collect();
        if set != all && !sets.contains(&set) {
            sets.push(set);
        }
        sets
    });
    sets.push(all);
    sets
}

/// 🔢 Up to this number of permanent or of variable actions every subset of them is combined; above it the subsets that are unfavourable for one direction of the M-N-V space, for T or for the punching shear.
const EXHAUSTIVE_ACTIONS: usize = 4;

fn plus(a: Eff, b: Eff) -> Eff {
    std::array::from_fn(|k| a[k] + b[k])
}

fn product(a: &Factor, b: &Factor) -> Factor {
    (a.0 * b.0, a.1.iter().chain(&b.1).copied().collect())
}

fn combined(terms: &[(&Factor, Eff)], id: String, situation: &str) -> DesignEffects {
    let mut reads = Vec::new();
    let mut e: Eff = [0.0; 7];
    for ((factor, ids), effect) in terms.iter().filter(|(_, effect)| effect.iter().any(|v| *v != 0.0)) {
        e = std::array::from_fn(|k| e[k] + factor * effect[k]);
        reads.extend(ids.iter().copied().filter(|id| !reads.contains(id)).collect::<Vec<_>>());
    }
    DesignEffects { m_ed: e[0], n_ed: e[1], v_ed: e[2], t_ed: e[3], v_ed_punch: e[4], line: e[5], point: e[6], place: 0.0, combination_id: id, situation: situation.into(), reads }
}

/// ⚖️ EN 1990 combinations of characteristic actions. Ultimate, Eq. 6.10 (6.4.3.2): every permanent action with γ_G,sup or γ_G,inf on its own, prestress with either γ_P, the leading variable source with γ_Q and the others with γ_Q ψ_0. Accidental, Eq. 6.11b (6.4.3.3): ψ_1 for the leading and ψ_2 for the other variable actions. Serviceability, Eq. 6.14b, 6.15b and 6.16b (6.5.3): characteristic, frequent and quasi-permanent. In all of them a variable action acts only where it is unfavourable, so every set of them (see [`EXHAUSTIVE_ACTIONS`]) is combined with each of its sources leading; Eq. 6.10b lies between the two permanent factors and never governs.
pub fn combine(actions: &CharacteristicActions, factors: &ActionFactors) -> Vec<DesignEffects> {
    combine_with(actions, factors, &|a| psi_factors(factors, a.category))
}

/// ⚖️ [`combine`] with the ψ_0, ψ_1 and ψ_2 that `psi_of` gives for each variable action.
pub fn combine_with(actions: &CharacteristicActions, factors: &ActionFactors, psi_of: &dyn Fn(&LoadCaseActions) -> (f64, f64, f64)) -> Vec<DesignEffects> {
    let factors = &factors.in_situation(DesignSituation::Persistent);
    let read = |row: &str, run: &dyn Fn() -> f64| -> Factor {
        let (value, ids) = record_ndp_reads(run);
        (value, ids.into_iter().filter(|id| id.contains(row)).collect())
    };
    let k_fi = (1.0, record_ndp_reads(|| factors.reliability_class().k_fi(factors.annex())).1);
    let one: Factor = (1.0, Vec::new());
    let gamma_g = [product(&read(".gG_sup.", &|| factors.gamma_g_sup()), &k_fi), read(".gG_inf.", &|| factors.gamma_g_inf())];
    let gamma_p = [read(".gP_sup", &|| factors.gamma_p(false)), read(".gP_inf", &|| factors.gamma_p(true))];
    let gamma_q = product(&read(".gQ.", &|| factors.gamma_q_building()), &k_fi);
    let psi: Vec<[Factor; 3]> = actions.variables.iter().map(|(a, _)| [read(".0", &|| psi_of(a).0), read(".1", &|| psi_of(a).1), read(".2", &|| psi_of(a).2)]).collect();
    let accompanying: Vec<Factor> = psi.iter().map(|p| product(&gamma_q, &p[0])).collect();
    let all: Vec<usize> = (0..actions.variables.len()).collect();
    let p = actions.prestress;
    let g = actions.permanents.iter().fold([0.0; 7], |sum, (_, e)| plus(sum, *e));
    let leads = |j: usize, lead: Option<usize>| lead.is_some_and(|l| same_source(actions.variables[j].0, actions.variables[l].0));
    let acting = |set: &[usize], lead: Option<usize>, first: &dyn Fn(usize) -> Factor, rest: &dyn Fn(usize) -> Factor| -> Vec<(Factor, Eff)> { set.iter().map(|j| (if leads(*j, lead) { first(*j) } else { rest(*j) }, actions.variables[*j].1)).collect() };
    let total = |base: &[(&Factor, Eff)], variables: &[(Factor, Eff)], id: String, situation: &str| combined(&base.iter().copied().chain(variables.iter().map(|(f, e)| (f, *e))).collect::<Vec<_>>(), id, situation);
    let name = |prefix: &str, set: &[usize], lead: Option<usize>| -> String {
        let lead = if lead.is_some() { format!("-{}", set.iter().filter(|j| leads(**j, lead)).map(|j| actions.variables[*j].0.id.as_str()).collect::<Vec<_>>().join("+")) } else { String::new() };
        let without: String = all.iter().filter(|j| !set.is_empty() && !set.contains(j)).map(|j| format!("-without-{}", actions.variables[*j].0.id)).collect();
        format!("{prefix}{lead}{without}")
    };
    let sets = adverse_sets(&actions.variables.iter().map(|(_, e)| *e).collect::<Vec<_>>());
    let led: Vec<(&Vec<usize>, Option<usize>)> = sets.iter().flat_map(|set| if set.is_empty() { vec![(set, None)] } else { set.iter().filter(|j| !set.iter().take_while(|i| i != j).any(|i| leads(*i, Some(**j)))).map(|j| (set, Some(*j))).collect() }).collect();
    let own: Vec<(&str, Eff)> = actions.permanents.iter().filter(|(_, e)| e.iter().any(|v| *v != 0.0)).copied().collect();
    let prestressed: &[(usize, &str)] = if p.iter().any(|v| *v != 0.0) { &[(0, ""), (1, "-Pfav")] } else { &[(0, "")] };
    let mut out = Vec::new();
    for adverse in adverse_sets(&own.iter().map(|(_, e)| *e).collect::<Vec<_>>()).iter().rev() {
        let relieving: String = if adverse.is_empty() { String::new() } else { own.iter().enumerate().filter(|(j, _)| !adverse.contains(j)).map(|(_, (id, _))| format!("-{id}")).collect() };
        let favourable = if adverse.len() == own.len() { String::new() } else { format!("-fav{relieving}") };
        for (k, suffix) in prestressed {
            for (set, lead) in &led {
                let variables = acting(set, *lead, &|_| gamma_q.clone(), &|j| accompanying[j].clone());
                let base: Vec<(&Factor, Eff)> = own.iter().enumerate().map(|(j, (_, e))| (&gamma_g[usize::from(!adverse.contains(&j))], *e)).chain([(&gamma_p[*k], p)]).collect();
                let prefix = if lead.is_none() { format!("ULS-6.10-G{favourable}{suffix}") } else { format!("ULS-6.10{favourable}{suffix}") };
                out.push(total(&base, &variables, name(&prefix, set, *lead), "uls"));
            }
        }
    }
    let service = [(&one, g), (&one, p)];
    let alone = |prefix: &str, set: &[usize]| name(&if set.is_empty() && !all.is_empty() { format!("{prefix}-G") } else { prefix.into() }, set, None);
    for (set, lead) in &led {
        let label = |prefix: &str| if lead.is_none() { alone(prefix, set) } else { name(prefix, set, *lead) };
        out.push(total(&service, &acting(set, *lead, &|_| one.clone(), &|j| psi[j][0].clone()), label("SLS-char"), "sls_char"));
        if !all.is_empty() {
            out.push(total(&service, &acting(set, *lead, &|j| psi[j][1].clone(), &|j| psi[j][2].clone()), label("SLS-freq"), "sls_freq"));
        }
    }
    for set in &sets {
        out.push(total(&service, &acting(set, None, &|j| psi[j][2].clone(), &|j| psi[j][2].clone()), alone("SLS-qp", set), "sls_qp"));
    }
    for (action, effect) in &actions.accidentals {
        for (set, lead) in &led {
            let variables = acting(set, *lead, &|j| psi[j][1].clone(), &|j| psi[j][2].clone());
            out.push(total(&[(&one, g), (&one, p), (&one, *effect)], &variables, name(&format!("ACC-6.11-{}", action.id), set, *lead), "accidental"));
        }
    }
    out
}

/// ⚖️ The EN 1990 combinations of a member (see [`combine`]) with its own line load `udl` among the permanent actions, at every section of [`places`]; the span section of an end span moves with the loads of each combination to its largest moment.
pub fn combine_member_actions(member: &RcMember, factors: &ActionFactors) -> Vec<DesignEffects> {
    let places = places(member);
    let at = |place: f64| {
        let mut actions = CharacteristicActions::of(&member.actions, |a| characteristic_effects(member, a, place));
        if member.udl != 0.0 && !member.use_fem {
            let (m, v) = line_effects(member.support, member.span, member.udl, 0.0, place);
            actions.permanents.push(("udl", [m, 0.0, v, 0.0, 0.0, member.udl, 0.0]));
        }
        let in_span = places.len() > 1 && !at_support(member.support, place);
        let suffix = if in_span { "-span" } else { "" };
        combine(&actions, factors).into_iter().map(move |e| {
            let (from, to) = if in_span && member.support == SupportCondition::Continuous { (place, end_span_place(member.span, e.line, e.point)) } else { (place, place) };
            let moved = end_span_moment(member.span, e.line, e.point, to) - end_span_moment(member.span, e.line, e.point, from);
            DesignEffects { place: to, m_ed: e.m_ed + moved, combination_id: format!("{}{suffix}", e.combination_id), ..e }
        })
    };
    places.iter().flat_map(|place| at(*place)).collect()
}

/// 🎯 Governing combination of a serviceability situation by the largest |M_Ed|.
pub fn governing<'a>(effects: &'a [DesignEffects], sit: &str) -> Option<&'a DesignEffects> {
    governing_by(effects, sit, |e| e.m_ed.abs())
}

/// 🎯 Governing combination of a situation by an arbitrary key such as |T_Ed| or a utilisation; `key` runs once per combination, ties go to the last.
pub fn governing_by<'a>(effects: &'a [DesignEffects], sit: &str, key: impl FnMut(&DesignEffects) -> f64) -> Option<&'a DesignEffects> {
    highest(effects.iter().filter(|e| e.situation == sit), key)
}

/// 🎯 Governing combination of the ultimate and the accidental situations by a utilisation that holds each against the resistance factors of its own situation.
pub fn governing_design(effects: &[DesignEffects], key: impl FnMut(&DesignEffects) -> f64) -> Option<&DesignEffects> {
    highest(effects.iter().filter(|e| matches!(e.situation.as_str(), "uls" | "accidental")), key)
}

/// 🧹 The combinations of a situation that can govern a response growing with the moment at a given normal force: one with the same section and normal force and with moment and loads of the same sign but not above those of another is dropped, of equal ones the last stays.
pub fn undominated<'a>(effects: &'a [DesignEffects], sit: &str) -> Vec<&'a DesignEffects> {
    let own: Vec<&DesignEffects> = effects.iter().filter(|e| e.situation == sit).collect();
    let reaches = |a: f64, b: f64| b == 0.0 || (a * b > 0.0 && a.abs() >= b.abs());
    let covers = |a: &DesignEffects, b: &DesignEffects| a.place == b.place && a.n_ed == b.n_ed && reaches(a.m_ed, b.m_ed) && reaches(a.line, b.line) && reaches(a.point, b.point);
    own.iter().enumerate().filter(|(i, e)| !own.iter().enumerate().any(|(j, f)| *i != j && covers(f, e) && (j > *i || !covers(e, f)))).map(|(_, e)| *e).collect()
}

fn highest<'a>(effects: impl Iterator<Item = &'a DesignEffects>, mut key: impl FnMut(&DesignEffects) -> f64) -> Option<&'a DesignEffects> {
    effects.map(|e| (key(e), e)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, e)| e)
}
