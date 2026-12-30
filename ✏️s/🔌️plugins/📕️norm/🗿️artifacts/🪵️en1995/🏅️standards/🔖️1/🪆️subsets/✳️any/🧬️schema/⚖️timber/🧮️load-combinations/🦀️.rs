//! 🧮️ Load combinations of the EN 1995 timber checks: the action internals, the member and connection combination enumeration and the deflection. See [`super`].

use super::*;

/// ⚖️ Characteristic internals from loads or analysed forces.
#[derive(Clone, Copy, Debug, Default)]
pub struct ActionInternals {
    pub m_k_nm: f64,
    pub v_k_n: f64,
    pub n_k_n: f64,
    pub n_t_k_n: f64,
    pub f_c90_k_n: f64,
    pub q_line_n_per_m: f64,
    pub f_point_n: f64,
}

/// 🧮 Derive M/V/N from SupportType when loads are nonzero; else use analysed forces. The support pressure is the largest reaction: at the interior support of two equal spans the shear forces of both sides add up (10/8 q L + 11/8 F); a lifting load gives a negative reaction. A normal force entered next to a load acts in addition, because a transverse load gives none; a moment, shear or bearing force entered next to a load is not used (see [`superseded_forces`]).
pub fn action_internals(m: &TimberMember, a: &CharacteristicAction) -> ActionInternals {
    let q = a.q_line_n_per_m;
    let f = a.f_point_n;
    let l = m.span_m.max(0.0);
    let loads = q.abs() > 0.0 || f.abs() > 0.0;
    if loads {
        let column = m.role == MemberRole::Column;
        let (q_t, f_t) = if column { (q, 0.0) } else { (q, f) };
        let (mk, vk) = match m.support {
            SupportType::SimplySupported => (q_t * l * l / 8.0 + f_t * l / 4.0, q_t * l / 2.0 + f_t / 2.0),
            SupportType::Cantilever => (q_t * l * l / 2.0 + f_t * l, q_t * l + f_t),
            SupportType::ContinuousTwoSpan => (q_t * l * l / 8.0 + 3.0 * f_t * l / 16.0, 5.0 * q_t * l / 8.0 + 11.0 * f_t / 16.0),
        };
        let nk = a.n_k_n + if column { f } else { 0.0 };
        let fc90 = if m.support == SupportType::ContinuousTwoSpan { 2.0 * vk } else { vk };
        ActionInternals {
            m_k_nm: mk,
            v_k_n: vk,
            n_k_n: nk,
            n_t_k_n: a.n_t_k_n,
            f_c90_k_n: fc90,
            q_line_n_per_m: q,
            f_point_n: f_t,
        }
    } else {
        ActionInternals {
            m_k_nm: a.m_k_nm,
            v_k_n: a.v_k_n,
            n_k_n: a.n_k_n,
            n_t_k_n: a.n_t_k_n,
            f_c90_k_n: a.f_c90_k_n,
            q_line_n_per_m: 0.0,
            f_point_n: 0.0,
        }
    }
}

/// 🙈️ Whether an action carries a load and a moment, shear or bearing force larger than the one its load gives: the evaluation follows the load, so the larger entry stays without a verdict.
pub(super) fn superseded_forces(m: &TimberMember, a: &CharacteristicAction) -> bool {
    let own = action_internals(m, a);
    let beyond = |entered: f64, given: f64| entered.abs() > given.abs() * (1.0 + 1e-9);
    (a.q_line_n_per_m != 0.0 || a.f_point_n != 0.0) && (beyond(a.m_k_nm, own.m_k_nm) || beyond(a.v_k_n, own.v_k_n) || beyond(a.f_c90_k_n, own.f_c90_k_n))
}

pub(super) fn action_kind_family(kind: semio_s_artifact_norm_en1995_model::ActionKind) -> &'static str {
    use semio_s_artifact_norm_en1995_model::ActionKind as K;
    match kind {
        K::Permanent => "permanent",
        K::Accidental => "accidental",
        K::Snow => "snow",
        K::Wind => "wind",
        K::Imposed => "imposed",
    }
}

/// 📦 Limit-state combination kind (EN 1990 + DE NA eq 6.10 family).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboKind {
    Uls,
    SlsCharacteristic,
    SlsFrequent,
    SlsQuasiPermanent,
    Accidental,
}

impl ComboKind {
    /// 🛡️ Whether the effects of the combination are compared with a design resistance (EN 1990 6.4.3.2 and 6.4.3.3).
    pub fn ultimate(self) -> bool {
        matches!(self, Self::Uls | Self::Accidental)
    }
}

/// ⏳️ The part of the loads of a characteristic combination that creeps: `G + Σ ψ₂ Q` of the same actions (EN 1995-1-1 2.2.3(5)); `free` is the variable share of the line and the point load.
#[derive(Clone, Debug, Default)]
pub struct CreepLoad {
    pub line: f64,
    pub point: f64,
    pub free: (f64, f64),
    pub ndps: Vec<&'static str>,
}

impl CreepLoad {
    /// 🌊️ The line and point load that deflect the member (see [`deflecting_load`]).
    pub fn deflecting(&self, support: SupportType) -> (f64, f64) {
        deflecting_load(support, (self.line, self.point), self.free)
    }
}

/// 🌊️ The line and point load on every span that give the largest span deflection. A variable action is free, so on two equal spans it acts on one of them: the loaded span deflects by `max x (1 - 2 x² + x³) / 24 - x (1 - x²) / 96 = 0.009151 q L⁴ / EI` and `0.015014 F L³ / EI` instead of the `1/185` and `1/100` of [`deflection_m`] for both spans loaded, hence the ratios 1.6930 and 1.5014 of the free share.
pub fn deflecting_load(support: SupportType, load: (f64, f64), free: (f64, f64)) -> (f64, f64) {
    match support {
        SupportType::ContinuousTwoSpan => (load.0 + (0.009_151 * 185.0 - 1.0) * free.0, load.1 + (0.015_014 * 100.0 - 1.0) * free.1),
        SupportType::SimplySupported | SupportType::Cantilever => load,
    }
}

/// 📦 Factored design internals for one load combination; `id` is its internal key and `name` what a reader sees, `free` is the variable share of the line and the point load, `ndps` names the registry rows of the factors the combination applies.
#[derive(Clone, Debug)]
pub struct LoadCombo {
    pub id: String,
    pub name: LocalizedCopy,
    pub kind: ComboKind,
    pub duration: LoadDuration,
    pub m_ed_nm: f64,
    pub v_ed_n: f64,
    pub n_ed_n: f64,
    pub n_t_ed_n: f64,
    pub f_c90_ed_n: f64,
    pub q_ed_line: f64,
    pub f_ed_point: f64,
    pub free: (f64, f64),
    pub creep: CreepLoad,
    pub ndps: Vec<&'static str>,
}

impl LoadCombo {
    /// 🗜️ The compressive normal force (N): `N` and the reverse of a negative tension.
    pub fn compression(&self) -> f64 {
        self.n_ed_n.max(0.0) + (-self.n_t_ed_n).max(0.0)
    }

    /// 🪢️ The tensile normal force (N): `N_t` and the reverse of a negative compression.
    pub fn tension(&self) -> f64 {
        self.n_t_ed_n.max(0.0) + (-self.n_ed_n).max(0.0)
    }

    /// 🌊️ The line and point load that deflect the member (see [`deflecting_load`]).
    pub fn deflecting(&self, support: SupportType) -> (f64, f64) {
        deflecting_load(support, (self.q_ed_line, self.f_ed_point), self.free)
    }
}

impl ActionInternals {
    fn components(&self) -> [f64; 7] {
        [self.m_k_nm, self.v_k_n, self.n_k_n, self.n_t_k_n, self.f_c90_k_n, self.q_line_n_per_m, self.f_point_n]
    }

    fn add(&mut self, other: &Self, factor: f64) {
        self.m_k_nm += factor * other.m_k_nm;
        self.v_k_n += factor * other.v_k_n;
        self.n_k_n += factor * other.n_k_n;
        self.n_t_k_n += factor * other.n_t_k_n;
        self.f_c90_k_n += factor * other.f_c90_k_n;
        self.q_line_n_per_m += factor * other.q_line_n_per_m;
        self.f_point_n += factor * other.f_point_n;
    }

    /// 🧾️ The effects a check reads on their own or in pairs, the resultant normal force (compression positive) last.
    fn effects(&self) -> [f64; 8] {
        let [a, b, c, d, e, f, g] = self.components();
        [a, b, c, d, e, f, g, self.n_k_n - self.n_t_k_n]
    }
}

/// 🧭️ Which actions relieve: one pattern without relief, then every distinct pattern of any two effects. A direction in the plane of two effects splits the actions into adding and relieving ones, and the split changes only where the direction is normal to an action, so one direction between each pair of neighbouring normals finds all of them. They carry the largest and smallest value of every single effect and of every weighted sum of two, and with them the worst utilisation of an interaction that grows with both (EN 1990 6.4.3.1(4), decided per effect).
fn relief_patterns(rows: &[ActionRow]) -> Vec<Vec<bool>> {
    use std::f64::consts::{FRAC_PI_2, TAU};
    let effects: Vec<[f64; 8]> = rows.iter().map(|row| row.internals.effects()).collect();
    let peak = |k: usize| effects.iter().map(|e| e[k].abs()).fold(f64::MIN_POSITIVE, f64::max);
    let mut out = vec![vec![false; rows.len()]];
    for (a, b) in (0..8).flat_map(|a| (a + 1..8).map(move |b| (a, b))) {
        let points: Vec<(f64, f64)> = effects.iter().map(|e| (e[a] / peak(a), e[b] / peak(b))).collect();
        let mut normals: Vec<f64> = points.iter().filter(|p| **p != (0.0, 0.0)).flat_map(|(x, y)| [FRAC_PI_2, -FRAC_PI_2].map(|turn| (y.atan2(*x) + turn).rem_euclid(TAU))).collect();
        normals.sort_by(f64::total_cmp);
        for (k, from) in normals.iter().enumerate() {
            let to = normals.get(k + 1).copied().unwrap_or(normals[0] + TAU);
            if to - from > 1e-9 {
                let (y, x) = ((from + to) / 2.0).sin_cos();
                let pattern: Vec<bool> = points.iter().map(|p| p.0 * x + p.1 * y < 0.0).collect();
                if !out.contains(&pattern) {
                    out.push(pattern);
                }
            }
        }
    }
    out
}

/// 🪶️ The distinct sets of relieving actions among `optional`, the empty one first, over the patterns in which none of `acting` relieves.
fn reliefs(patterns: &[Vec<bool>], optional: &[usize], acting: &[usize]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for pattern in patterns.iter().filter(|p| acting.iter().all(|&i| !p[i])) {
        let relieved: Vec<usize> = optional.iter().copied().filter(|&i| pattern[i]).collect();
        if !out.contains(&relieved) {
            out.push(relieved);
        }
    }
    out
}

/// 🏷️ The internal key of a combination and its name in both languages; both grow by the same steps, so different keys have different names.
#[derive(Clone)]
struct Tag {
    id: String,
    name: LocalizedCopy,
}

impl Tag {
    fn new(id: impl Into<String>, en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { id: id.into(), name: LocalizedCopy::new(en, de) }
    }

    fn then(&self, id: &str, en: &str, de: &str) -> Self {
        Self::new(format!("{}{id}", self.id), format!("{}{en}", self.name.en), format!("{}{de}", self.name.de))
    }

    fn lead(&self, action: &ActionRow) -> Self {
        self.then(&format!(".lead.{}", action.id), &format!(", leading action {}", action.name.en), &format!(", Leiteinwirkung {}", action.name.de))
    }

    fn permanent(&self) -> Self {
        self.then(".g", ", permanent actions only", ", nur ständige Einwirkungen")
    }

    /// 🪶️ The `n`-th relief of the combination.
    fn relief(&self, n: usize) -> Self {
        match n {
            0 => self.clone(),
            1 => self.then(".fav", ", favourable actions reduced", ", günstige Einwirkungen abgemindert"),
            n => self.then(&format!(".fav{n}"), &format!(", favourable actions reduced (variant {n})"), &format!(", günstige Einwirkungen abgemindert (Variante {n})")),
        }
    }
}

/// 👪️ The role of an action in a combination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Permanent,
    Variable,
    Accidental,
}

/// 🧾️ One characteristic action with its own partial and combination factors and the registry rows they were read from.
pub struct ActionRow {
    pub id: String,
    pub name: LocalizedCopy,
    pub family: Family,
    pub duration: LoadDuration,
    pub gamma_q: f64,
    pub gamma_ndps: Vec<&'static str>,
    pub psi: (f64, f64, f64),
    pub psi_ndps: Vec<&'static str>,
    pub internals: ActionInternals,
}

impl ActionRow {
    fn new(factors: &semio_s_plugin_norm_compliance::ActionFactors, id: &str, kind: semio_s_artifact_norm_en1995_model::ActionKind, duration: LoadDuration, traffic: &str, psi: impl FnOnce() -> (f64, f64, f64), internals: ActionInternals) -> Self {
        let family = match action_kind_family(kind) {
            "permanent" => Family::Permanent,
            "accidental" => Family::Accidental,
            _ => Family::Variable,
        };
        let (gamma_q, gamma_ndps) = if family == Family::Variable { with_k_fi(factors, || factors.gamma_q(traffic)) } else { (1.0, Vec::new()) };
        let (psi, psi_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(psi);
        Self { id: id.to_string(), name: LocalizedCopy::new(format!("“{id}”"), format!("„{id}“")), family, duration, gamma_q, gamma_ndps, psi, psi_ndps, internals }
    }
}

/// 🛡️ A partial factor with the registry rows it rests on, K_FI of the reliability class included.
fn with_k_fi<T>(factors: &semio_s_plugin_norm_compliance::ActionFactors, read: impl FnOnce() -> T) -> (T, Vec<&'static str>) {
    semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        factors.reliability_class().k_fi(factors.annex());
        read()
    })
}

/// 📐️ The rule that weights the leading and the accompanying variable actions of one combination.
#[derive(Clone, Copy)]
enum Rule {
    Fundamental,
    Characteristic,
    Frequent,
    Accidental,
}

/// ⚖️ One factored action of a combination: row, factor and the registry rows of the factor.
type Term = (usize, f64, Vec<&'static str>);

impl Rule {
    fn kind(self) -> ComboKind {
        match self {
            Self::Fundamental => ComboKind::Uls,
            Self::Characteristic => ComboKind::SlsCharacteristic,
            Self::Frequent => ComboKind::SlsFrequent,
            Self::Accidental => ComboKind::Accidental,
        }
    }

    fn leading(self, at: usize, row: &ActionRow) -> Term {
        match self {
            Self::Fundamental => (at, row.gamma_q, row.gamma_ndps.clone()),
            Self::Characteristic | Self::Accidental => (at, 1.0, Vec::new()),
            Self::Frequent => (at, row.psi.1, row.psi_ndps.clone()),
        }
    }

    fn accompanying(self, at: usize, row: &ActionRow) -> Term {
        match self {
            Self::Fundamental => (at, row.gamma_q * row.psi.0, [row.gamma_ndps.clone(), row.psi_ndps.clone()].concat()),
            Self::Characteristic => (at, row.psi.0, row.psi_ndps.clone()),
            Self::Frequent | Self::Accidental => (at, row.psi.2, row.psi_ndps.clone()),
        }
    }

    /// 🥇️ The leading variable action next to an accidental one: the frequent value ψ₁ Q (EN 1990 6.11b, Table A1.3).
    fn beside(self, at: usize, row: &ActionRow) -> Term {
        (at, row.psi.1, row.psi_ndps.clone())
    }
}

fn combo_of(rows: &[ActionRow], tag: Tag, kind: ComboKind, duration: LoadDuration, terms: &[Term]) -> LoadCombo {
    let mut i = ActionInternals::default();
    let mut ndps: Vec<&'static str> = Vec::new();
    let mut free = (0.0, 0.0);
    for (at, factor, reads) in terms {
        let row = &rows[*at];
        i.add(&row.internals, *factor);
        if row.family == Family::Variable {
            free = (free.0 + factor * row.internals.q_line_n_per_m, free.1 + factor * row.internals.f_point_n);
        }
        ndps.extend(reads);
    }
    let mut creep = CreepLoad::default();
    if kind == ComboKind::SlsCharacteristic {
        for (at, _, _) in terms {
            let row = &rows[*at];
            let share = if row.family == Family::Permanent { 1.0 } else { row.psi.2 };
            creep.line += share * row.internals.q_line_n_per_m;
            creep.point += share * row.internals.f_point_n;
            if row.family == Family::Variable {
                creep.free = (creep.free.0 + share * row.internals.q_line_n_per_m, creep.free.1 + share * row.internals.f_point_n);
            }
            creep.ndps.extend(&row.psi_ndps);
        }
    }
    for reads in [&mut ndps, &mut creep.ndps] {
        reads.sort_unstable();
        reads.dedup();
    }
    LoadCombo { id: tag.id, name: tag.name, kind, duration, m_ed_nm: i.m_k_nm, v_ed_n: i.v_k_n, n_ed_n: i.n_k_n, n_t_ed_n: i.n_t_k_n, f_c90_ed_n: i.f_c90_k_n, q_ed_line: i.q_line_n_per_m, f_ed_point: i.f_point_n, free, creep, ndps }
}

/// 🔀 The combinations of EN 1990 for a set of actions: fundamental (6.10, or the pair 6.10a and 6.10b with `ab`), characteristic, frequent, quasi-permanent and accidental (6.11b, one accidental action at a time with ψ₁ of the leading and ψ₂ of the other variable actions). Every load-duration class gets its own combination of the actions that last at least as long (`uls.dur.…`), so that the k_mod of the shortest action never hides a longer combination (EN 1995-1-1 3.1.3(2)). Where actions oppose each other, a further combination per relief pattern (`….fav`, `….fav2`, see [`relief_patterns`]) takes γ_G,inf for a relieving permanent action and leaves a relieving variable action out (EN 1990 6.4.3.1(4), Table A1.2(B)). Checked against the vectors of EN 1990 in `📇️registry/🧮️combination-vectors`.
pub fn combine_rows(rows: &[ActionRow], factors: &semio_s_plugin_norm_compliance::ActionFactors, ab: bool) -> Vec<LoadCombo> {
    let mut out = Vec::new();
    if rows.is_empty() {
        return out;
    }
    let of = |family: Family| (0..rows.len()).filter(|&i| rows[i].family == family).collect::<Vec<usize>>();
    let (perm, var, acc) = (of(Family::Permanent), of(Family::Variable), of(Family::Accidental));
    let (sup, sup_ndps) = with_k_fi(factors, || factors.gamma_g_sup());
    let (inf, inf_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| factors.gamma_g_inf());
    let (lead_sup, lead_ndps) = if ab { with_k_fi(factors, || factors.gamma_g_sup_610b()) } else { (sup, sup_ndps.clone()) };
    let shortest = |set: &[usize]| set.iter().map(|&i| rows[i].duration).max().unwrap_or(LoadDuration::Medium);
    let patterns = relief_patterns(rows);
    let permanent = |factor: f64, reads: &[&'static str]| perm.iter().map(|&i| (i, factor, reads.to_vec())).collect::<Vec<Term>>();
    let favourable = |own: Vec<Term>, relieved: &[usize]| own.into_iter().map(|term| if relieved.contains(&term.0) { (term.0, inf, inf_ndps.clone()) } else { term }).collect::<Vec<Term>>();
    let led = |out: &mut Vec<LoadCombo>, tag: Tag, rule: Rule, duration: LoadDuration, lead: usize, main: Option<usize>, set: &[usize]| {
        let with = |v: usize| if main == Some(v) { rule.beside(v, &rows[v]) } else { rule.accompanying(v, &rows[v]) };
        let fundamental = matches!(rule, Rule::Fundamental);
        let others: Vec<usize> = set.iter().copied().filter(|&v| v != lead).collect();
        let optional: Vec<usize> = perm.iter().filter(|_| fundamental).chain(&others).copied().collect();
        let acting: Vec<usize> = if matches!(rule, Rule::Accidental) { main.into_iter().collect() } else { vec![lead] };
        for (n, relieved) in reliefs(&patterns, &optional, &acting).iter().enumerate() {
            let own = if fundamental { favourable(permanent(lead_sup, &lead_ndps), relieved) } else { permanent(1.0, &[]) };
            let terms: Vec<Term> = own.into_iter().chain([rule.leading(lead, &rows[lead])]).chain(others.iter().filter(|v| !relieved.contains(v)).map(|&v| with(v))).collect();
            out.push(combo_of(rows, tag.relief(n), rule.kind(), duration, &terms));
        }
    };
    let bare = var.is_empty() || patterns.iter().any(|p| var.iter().all(|&v| p[v]));
    let everything: Vec<usize> = perm.iter().chain(&var).copied().collect();
    let duration = shortest(&everything);

    let reduced = |out: &mut Vec<LoadCombo>, tag: Tag, duration: LoadDuration, set: &[usize]| {
        let optional: Vec<usize> = perm.iter().chain(set).copied().collect();
        for (n, relieved) in reliefs(&patterns, &optional, &[]).iter().enumerate() {
            let terms: Vec<Term> = favourable(permanent(sup, &sup_ndps), relieved).into_iter().chain(set.iter().filter(|v| !relieved.contains(v)).map(|&v| Rule::Fundamental.accompanying(v, &rows[v]))).collect();
            out.push(combo_of(rows, tag.relief(n), ComboKind::Uls, duration, &terms));
        }
    };
    if ab && !var.is_empty() {
        reduced(&mut out, Tag::new("uls.6.10a", "ULS 6.10a", "GZT 6.10a"), duration, &var);
    }
    let equation = if ab { "6.10b" } else { "6.10" };
    let fundamental = Tag::new(format!("uls.{equation}"), format!("ULS {equation}"), format!("GZT {equation}"));
    for &lead in &var {
        led(&mut out, fundamental.lead(&rows[lead]), Rule::Fundamental, duration, lead, None, &var);
    }
    let mut durations: Vec<LoadDuration> = everything.iter().map(|&i| rows[i].duration).filter(|&d| perm.iter().all(|&g| rows[g].duration <= d)).collect();
    durations.sort();
    durations.dedup();
    for d in durations {
        let lasting: Vec<usize> = var.iter().copied().filter(|&v| rows[v].duration <= d).collect();
        let class = input_choice_label("duration", duration_name(d));
        let long = Tag::new(format!("uls.dur.{d:?}"), format!("ULS, only actions of duration “{}” or longer", class.en), format!("GZT, nur Einwirkungen der Dauer „{}“ oder länger", class.de));
        if lasting.is_empty() && !var.is_empty() {
            reduced(&mut out, long.permanent(), d, &[]);
        }
        if lasting.len() < var.len() {
            if ab && !lasting.is_empty() {
                reduced(&mut out, long.then(".6.10a", ", 6.10a", ", 6.10a"), d, &lasting);
            }
            for &lead in &lasting {
                led(&mut out, long.lead(&rows[lead]), Rule::Fundamental, d, lead, None, &lasting);
            }
        }
    }
    if bare {
        reduced(&mut out, Tag::new("uls", "ULS", "GZT").permanent(), shortest(&perm), &[]);
    }

    for rule in [Rule::Characteristic, Rule::Frequent] {
        let state = if matches!(rule, Rule::Characteristic) { Tag::new("sls.char", "SLS characteristic", "GZG charakteristisch") } else { Tag::new("sls.freq", "SLS frequent", "GZG häufig") };
        for &lead in &var {
            led(&mut out, state.lead(&rows[lead]), rule, duration, lead, None, &var);
        }
        if bare {
            out.push(combo_of(rows, state.permanent(), rule.kind(), shortest(&perm), &permanent(1.0, &[])));
        }
    }
    let lasting = Tag::new("sls.qp", "SLS quasi-permanent", "GZG quasi-ständig");
    let lasting = if var.is_empty() { lasting.permanent() } else { lasting };
    for (n, relieved) in reliefs(&patterns, &var, &[]).iter().enumerate() {
        let quasi: Vec<Term> = permanent(1.0, &[]).into_iter().chain(var.iter().filter(|v| !relieved.contains(v)).map(|&v| Rule::Accidental.accompanying(v, &rows[v]))).collect();
        out.push(combo_of(rows, lasting.relief(n), ComboKind::SlsQuasiPermanent, duration, &quasi));
    }

    for &action in &acc {
        let struck = Tag::new(format!("accidental.{}", rows[action].id), format!("Accidental action {}", rows[action].name.en), format!("Außergewöhnliche Einwirkung {}", rows[action].name.de));
        for &main in &var {
            led(&mut out, struck.lead(&rows[main]), Rule::Accidental, LoadDuration::Instantaneous, action, Some(main), &var);
        }
        if bare {
            led(&mut out, struck.clone(), Rule::Accidental, LoadDuration::Instantaneous, action, None, &[]);
        }
    }
    out
}

/// 📏️ The width in metres of the deck whose crowd a footbridge girder carries: the entered one, without it the width of the girder.
pub(super) fn crowd_width_m(m: &TimberMember) -> f64 {
    if positive(m.bridge_deck_width_m) { m.bridge_deck_width_m } else { m.b_m.max(0.05) }
}

/// 🚶️ The characteristic crowd line load (N/m) of a footbridge girder: 800 N per person on the [`crowd_width_m`].
pub(super) fn crowd_line_n_per_m(m: &TimberMember) -> f64 {
    m.bridge_crowd_per_m2.max(0.0) * 800.0 * crowd_width_m(m)
}

/// 🧲️ Standard gravity (m/s²) that turns a mass into its weight.
const GRAVITY: f64 = 9.81;

/// ⚖️ A permanent action `self-weight` of a line load (N/m) and a point load (N).
fn weight_action(line: f64, point: f64) -> CharacteristicAction {
    use semio_s_artifact_norm_en1995_model::{ActionKind, ImposedCategory, LoadDurationClass};
    CharacteristicAction { id: "self-weight".into(), kind: ActionKind::Permanent, category: ImposedCategory::NotImposed, load_duration: LoadDurationClass::Permanent, q_line_n_per_m: line, f_point_n: point, m_k_nm: 0.0, v_k_n: 0.0, n_k_n: 0.0, n_t_k_n: 0.0, f_c90_k_n: 0.0 }
}

/// ⚖️ The part of the weight of a member (N/m, for a column N on its height) that its permanent actions do not carry: `massKgPerM`, or ρ_k b h without a mass, times 9.81 m/s²; `None` when they cover it. Permanent actions given as analysed forces carry the share of the weight that their moment and shear force (for a column their normal force) reach; analysed forces of a variable action carry none (EN 1990 4.1.2(5)).
pub fn missing_self_weight(m: &TimberMember) -> Option<f64> {
    if m.span_m <= 0.0 {
        return None;
    }
    let density = || semio_s_plugin_norm_compliance::record_ndp_reads(|| properties_for_class(m.strength_class.id())).0.map_or(0.0, |p| p.rho_k * area_m2(m));
    let weight = GRAVITY * if m.mass_kg_per_m > 0.0 { m.mass_kg_per_m } else { density() };
    let permanent = || m.actions.iter().filter(|a| action_kind_family(a.kind) == "permanent");
    let analysed = |force: fn(&CharacteristicAction) -> f64| permanent().filter(|a| a.q_line_n_per_m == 0.0 && a.f_point_n == 0.0).map(force).sum::<f64>().max(0.0);
    let missing = if m.role == MemberRole::Column {
        weight * m.span_m - permanent().map(|a| a.f_point_n).sum::<f64>() - permanent().map(|a| a.n_k_n).sum::<f64>().max(0.0)
    } else {
        let own = action_internals(m, &weight_action(weight, 0.0));
        let carried = (analysed(|a| a.m_k_nm) / own.m_k_nm).min(analysed(|a| a.v_k_n) / own.v_k_n).min(1.0);
        weight * (1.0 - carried) - permanent().map(|a| a.q_line_n_per_m).sum::<f64>()
    };
    (missing > 1e-3).then_some(missing)
}

/// ⚖️ The permanent action that carries the [`missing_self_weight`].
fn self_weight(m: &TimberMember) -> Option<CharacteristicAction> {
    let missing = missing_self_weight(m)?;
    Some(if m.role == MemberRole::Column { weight_action(0.0, missing) } else { weight_action(missing, 0.0) })
}

/// 🔀 The combinations of the actions of a member and of its own weight (see [`combine_rows`] and [`missing_self_weight`]); a footbridge girder carries its crowd load as a further variable action and takes the partial factors of EN 1990 Annex A2.
pub fn enumerate_combos(m: &TimberMember, params: &AnnexParams) -> Vec<LoadCombo> {
    let (rows, factors) = member_rows(m, params);
    combine_rows(&rows, &factors, params.uls_ab)
}

fn member_rows(m: &TimberMember, params: &AnnexParams) -> (Vec<ActionRow>, semio_s_plugin_norm_compliance::ActionFactors) {
    use semio_s_artifact_norm_en1995_model::{ActionKind, ImposedCategory, LoadDurationClass};
    let bridge = m.role == MemberRole::Bridge;
    let factors = if bridge { params.factors.domain(semio_s_plugin_norm_compliance::action_factors::Domain::Bridge) } else { params.factors };
    let own = self_weight(m);
    let mut rows: Vec<ActionRow> = m.actions.iter().chain(&own).map(|a| ActionRow::new(&factors, &a.id, a.kind, load_duration_of(a.load_duration), "", || psi_factors(&factors, a.kind, a.category), action_internals(m, a))).collect();
    let q_crowd = crowd_line_n_per_m(m);
    if bridge && q_crowd > 0.0 {
        let crowd = CharacteristicAction { id: "crowd".into(), kind: ActionKind::Imposed, category: ImposedCategory::NotImposed, load_duration: LoadDurationClass::Medium, q_line_n_per_m: q_crowd, f_point_n: 0.0, m_k_nm: 0.0, v_k_n: 0.0, n_k_n: 0.0, n_t_k_n: 0.0, f_c90_k_n: 0.0 };
        rows.push(ActionRow { name: LocalizedCopy::new("crowd load", "Personenlast"), ..ActionRow::new(&factors, &crowd.id, crowd.kind, load_duration_of(crowd.load_duration), "footbridge_crowd", || factors.psi("footbridge_crowd").as_tuple(), action_internals(m, &crowd)) });
    }
    (rows, factors)
}

/// 🪂️ The smallest design reaction (N, negative when a support lifts) of the persistent, transient and accidental situations by the rule of EN 1990 for this one effect: a permanent action that presses takes γ_G,inf, a variable action that presses is left out and the variable action that lifts most leads. The end support of two spans is judged with a free variable action on the neighbouring span (-q L / 16 - 3 F / 32); the reaction of a column is its normal force.
pub fn least_reaction_n(m: &TimberMember, params: &AnnexParams) -> f64 {
    let (rows, factors) = member_rows(m, params);
    let column = m.role == MemberRole::Column;
    let two_spans = m.support == SupportType::ContinuousTwoSpan && !column;
    let at_end = |i: &ActionInternals, own: (f64, f64), other: (f64, f64)| (own.0 * i.q_line_n_per_m * m.span_m + own.1 * i.f_point_n, other.0 * i.q_line_n_per_m * m.span_m + other.1 * i.f_point_n);
    let shared = |row: &ActionRow| if column { row.internals.n_k_n - row.internals.n_t_k_n } else { row.internals.f_c90_k_n };
    let end = |row: &ActionRow| {
        let (own, other) = at_end(&row.internals, (7.0 / 16.0, 13.0 / 32.0), (-1.0 / 16.0, -3.0 / 32.0));
        if row.family == Family::Variable { own.min(0.0) + other.min(0.0) } else { own + other }
    };
    let least = |share: &dyn Fn(&ActionRow) -> f64| {
        let of = |family: Family| rows.iter().filter(move |row| row.family == family).map(move |row| (row, share(row)));
        let led = |lead: &dyn Fn(&ActionRow) -> f64, rest: &dyn Fn(&ActionRow) -> f64| {
            let lifting: Vec<(&ActionRow, f64)> = of(Family::Variable).filter(|(_, r)| *r < 0.0).collect();
            let base: f64 = lifting.iter().map(|(row, r)| rest(row) * r).sum();
            base + lifting.iter().map(|(row, r)| (lead(row) - rest(row)) * r).fold(0.0, f64::min)
        };
        let fundamental = of(Family::Permanent).map(|(_, r)| r * factors.gamma_g(r > 0.0)).sum::<f64>() + led(&|row| row.gamma_q, &|row| row.gamma_q * row.psi.0);
        let struck = of(Family::Accidental).map(|(_, r)| r).fold(None, |s: Option<f64>, r| Some(s.map_or(r, |s| s.min(r))));
        struck.map_or(fundamental, |hit| fundamental.min(of(Family::Permanent).map(|(_, r)| r).sum::<f64>() + hit + led(&|row| row.psi.1, &|row| row.psi.2)))
    };
    if two_spans { least(&shared).min(least(&end)) } else { least(&shared) }
}

/// 🔀 The combinations of the forces of a connection (see [`combine_rows`]); the force is the normal force `n_ed_n` of each combination.
pub fn enumerate_connection_combos(c: &TimberConnection, params: &AnnexParams) -> Vec<LoadCombo> {
    let factors = params.factors;
    let rows: Vec<ActionRow> = c.actions.iter().map(|a| ActionRow::new(&factors, &a.id, a.kind, load_duration_of(a.load_duration), "", || psi_factors(&factors, a.kind, a.category), ActionInternals { n_k_n: a.f_k_n, ..ActionInternals::default() })).collect();
    combine_rows(&rows, &factors, params.uls_ab)
}

/// 🌊️ The peak deflections (m) of one characteristic combination: the permanent part, the variable part and the final value `w_inst + k_def w(G + Σ ψ₂ Q)` of EN 1995-1-1 2.2.3(5).
#[derive(Clone, Debug)]
pub struct CharacteristicDeflection {
    pub w_g: f64,
    pub w_q: f64,
    pub w_creep: f64,
    pub w_fin: f64,
    pub combo: LoadCombo,
}

/// 🌊️ The deflections of every loaded characteristic combination; the worst one governs each serviceability check, whichever load it carries.
pub fn characteristic_deflections(m: &TimberMember, props: &TimberProperties, combos: &[LoadCombo], kdef: f64) -> Vec<CharacteristicDeflection> {
    let (qg, fg) = permanent_loads(m);
    let w_g = deflection_m(m, props, qg, fg);
    combos
        .iter()
        .filter(|c| c.kind == ComboKind::SlsCharacteristic && m.span_m > 0.0 && (c.q_ed_line != 0.0 || c.f_ed_point != 0.0))
        .map(|c| {
            let ((q, f), (q_slow, f_slow)) = (c.deflecting(m.support), c.creep.deflecting(m.support));
            let w_inst = deflection_m(m, props, q, f);
            let w_creep = kdef * deflection_m(m, props, q_slow, f_slow);
            CharacteristicDeflection { w_g, w_q: w_inst - w_g, w_creep, w_fin: w_inst + w_creep, combo: c.clone() }
        })
        .collect()
}

/// ⚖️ The characteristic permanent line load (N/m) and point load (N) across a member, its own weight included; the point load of a column acts along its axis and bends nothing.
pub fn permanent_loads(m: &TimberMember) -> (f64, f64) {
    m.actions.iter().chain(&self_weight(m)).filter(|a| action_kind_family(a.kind) == "permanent").map(|a| action_internals(m, a)).fold((0.0, 0.0), |s, i| (s.0 + i.q_line_n_per_m, s.1 + i.f_point_n))
}

/// 🌊️ The peak deflections in metres of a member under a line load of 1 N/m and a point load of 1 N per span, bending with E_0,mean and shear with G_mean and κ = 1.2 of a rectangle (EN 1995-1-1 2.2.3). Between supports the shear part follows the moments of the simple beam; on two spans its peak is added to the one of bending, a little on the safe side.
pub(super) fn unit_deflections_m(m: &TimberMember, props: &TimberProperties) -> (f64, f64) {
    let (ei, ga, l) = (props.e_0_mean * i_m4(m), props.g_mean * area_m2(m) / 1.2, m.span_m);
    if ei <= 0.0 || ga <= 0.0 || l <= 0.0 {
        return (0.0, 0.0);
    }
    let (bent, sheared) = match m.support {
        SupportType::SimplySupported => ((5.0 / 384.0, 1.0 / 48.0), (1.0 / 8.0, 1.0 / 4.0)),
        SupportType::Cantilever => ((1.0 / 8.0, 1.0 / 3.0), (1.0 / 2.0, 1.0)),
        SupportType::ContinuousTwoSpan => ((1.0 / 185.0, 1.0 / 100.0), (1.0 / 8.0, 1.0 / 4.0)),
    };
    (bent.0 * l.powi(4) / ei + sheared.0 * l * l / ga, bent.1 * l.powi(3) / ei + sheared.1 * l / ga)
}

/// 🌊️ The peak deflection in metres of a member under the line load `q` (N/m) and the point load `f` (N), see [`unit_deflections_m`].
pub fn deflection_m(m: &TimberMember, props: &TimberProperties, q: f64, f: f64) -> f64 {
    let (line, point) = unit_deflections_m(m, props);
    q * line + f * point
}
