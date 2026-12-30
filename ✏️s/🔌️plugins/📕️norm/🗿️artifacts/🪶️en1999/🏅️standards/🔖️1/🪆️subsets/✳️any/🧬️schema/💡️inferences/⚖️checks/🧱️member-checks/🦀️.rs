//! 🧱️ EN 1999 member checks: classification, cross-section resistance, member stability, plated webs and serviceability of one aluminium member.

use super::*;
use super::part_1_1::{EffCtx, SectionClass};
use super::part_en1990::GoverningEffects;
use semio_s_plugin_norm_compliance::Station;

const STATIONS: usize = 10;

/// 📈️ `M(s)/max|M|` of the member under its governing action: a uniform load (`udl`, see [`part_en1990::line_load_governs`]) or an entered moment (mid-span point load, tip load of a cantilever) on the declared support (simple span, fixed-fixed `continuous`, `cantilever` fixed at `s = 0`).
fn moment_shape(member: &AluminiumMember, udl: bool, s: f64) -> f64 {
    let m = s.min(1.0 - s);
    match (member.support, udl) {
        (SupportCondition::SimplySupported, true) => 4.0 * s * (1.0 - s),
        (SupportCondition::SimplySupported, false) => 2.0 * m,
        (SupportCondition::Cantilever, true) => (1.0 - s).powi(2),
        (SupportCondition::Cantilever, false) => 1.0 - s,
        (SupportCondition::Continuous, true) => (1.0 - 6.0 * s * (1.0 - s)).abs(),
        (SupportCondition::Continuous, false) => (1.0 - 4.0 * m).abs(),
    }
}

/// 📈️ `V(s)/max|V|`: `|1-2s|` of a uniform load on a span, `1 - s` of a loaded cantilever, constant for a point load.
fn shear_shape(member: &AluminiumMember, udl: bool, s: f64) -> f64 {
    match (member.support, udl) {
        (SupportCondition::Cantilever, true) => 1.0 - s,
        (_, true) => (1.0 - 2.0 * s).abs(),
        _ => 1.0,
    }
}

/// 📍️ The stations `along(s)` at `s = i / 10`, rescaled so the largest one is exactly the utilisation of `computed` against `limit`; empty when nothing acts.
fn stations_along(computed: Quantity, limit: Quantity, along: impl Fn(f64) -> (f64, Vec<Quantity>)) -> Vec<Station> {
    let governing = Station::ratio_of(&[0.0], computed, limit).utilization;
    let raw: Vec<(f64, (f64, Vec<Quantity>))> = (0..=STATIONS).map(|i| i as f64 / STATIONS as f64).map(|s| (s, along(s))).collect();
    let peak = raw.iter().map(|r| r.1 .0).fold(0.0, f64::max);
    if peak > 0.0 { raw.into_iter().map(|(s, (u, v))| Station::new(&[s], u / peak * governing, v)).collect() } else { Vec::new() }
}

//#region 🔖️ComplianceHelpers
/// 🔟️ `text` with a comma in every decimal number; full stops and numbers with more than one point, such as clause 6.1.3, stay.
fn decimal_commas(text: &str) -> String {
    text.split_inclusive(|c: char| !c.is_ascii_digit() && c != '.').map(|part| {
        let decimal = part.trim_end_matches(|c: char| !c.is_ascii_digit()).split_once('.').is_some_and(|(whole, rest)| !whole.is_empty() && !rest.contains('.'));
        if decimal { part.replacen('.', ",", 1) } else { part.to_owned() }
    }).collect()
}

/// 🗣️ A technical text in English and German: `text` itself, and `text` with the decimal comma and each English phrase of `words` replaced by its German one. `text` holds no entered ids and no clause number with a single point, which would read as decimals.
pub fn in_both(text: String, words: &[(&str, &str)]) -> (String, String) {
    let german = words.iter().fold(decimal_commas(&text), |german, (en, de)| german.replace(en, de));
    (text, german)
}

/// 🧾️ The entered loads of `actions` in one line, in English and German; the ids stay as entered.
pub fn actions_digest(actions: &[semio_s_artifact_norm_en1999_model::MemberAction]) -> (String, String) {
    let text = |choices: fn(&semio_s_artifact_norm_en1999_model::MemberAction) -> String, number: fn(f64) -> String| actions.iter().map(|a| format!(
        "{id}/{choices}/g={g}/q={q}/N={n}/Vy={vy}/Vz={vz}/My={my}/Mz={mz}",
        id=a.id, choices=choices(a),
        g=number(a.g_k_line), q=number(a.q_k_line), n=number(a.n_k), vy=number(a.v_y_k), vz=number(a.v_z_k), my=number(a.m_y_k), mz=number(a.m_z_k)
    )).collect::<Vec<_>>().join(" | ");
    (text(|a| format!("{}/{}/{}", english_name(&a.kind), english_name(&a.category), english_name(&a.source)), |v| format!("{v:.4}")), text(|a| format!("{}/{}/{}", german_name(&a.kind), german_name(&a.category), german_name(&a.source)), |v| semio_s_plugin_norm_compliance::german_number(format_args!("{v:.4}"))))
}

fn member_support_digest(member: &AluminiumMember) -> (String, String) {
    in_both(format!(
        "support={sup};c1={c1:.4};L_cr,y={ly:.4};L_cr,z={lz:.4};L_cr,T={lt:.4};L_LT={llt:.4};restrained={r}",
        sup=english_name(&member.support), c1=member.c1, ly=member.buckling_length_y, lz=member.buckling_length_z,
        lt=member.buckling_length_t, llt=member.ltb_length, r=member.restrained_ltb
    ), &[("support=", "Lagerung="), (english_name(&member.support), german_name(&member.support)), ("restrained=true", "gehalten=ja"), ("restrained=false", "gehalten=nein")])
}

/// 🗒️ What the effects of a member assume or leave out: a `continuous` member is an interior span with fixed ends, and self-weight only counts when it is entered.
pub fn effect_notes(member: &AluminiumMember) -> (String, String) {
    let continuous = member.support == SupportCondition::Continuous && member.actions.iter().any(|a| a.g_k_line + a.q_k_line != 0.0);
    let weightless = !member.actions.iter().any(|a| a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Permanent);
    let mut notes = (String::new(), String::new());
    if continuous {
        notes.0.push_str("; the support moment is w·L²/12 of an interior span with fixed ends: a two-span beam reaches w·L²/8, enter the difference as M_y,k");
        notes.1.push_str("; das Stützmoment ist w·L²/12 eines beidseits eingespannten Innenfelds: ein Zweifeldträger erreicht w·L²/8, die Differenz als M_y,k eingeben");
    }
    if weightless {
        notes.0.push_str("; no permanent action is entered, so the self-weight is not covered");
        notes.1.push_str("; keine ständige Einwirkung eingegeben, das Eigengewicht ist nicht erfasst");
    }
    notes
}

/// 🧩️ The kinds of plate elements, in English and German, that the shape of a section has (EN 1999-1-1 §6.1.4) and its document does not enter; a tube is classified by its wall and a free outline by its edges.
pub fn missing_plates(section: &AluminiumSection) -> Vec<(&'static str, &'static str)> {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    let (internal, outstand) = match section.kind {
        K::ExtrudedI | K::Channel => (true, true),
        K::Angle => (false, true),
        K::Rhs | K::Box => (true, false),
        K::Chs | K::Free => (false, false),
    };
    [(internal, false, ("internal", "beidseitig gestützte")), (outstand, true, ("outstand", "auskragende"))]
        .into_iter()
        .filter(|(needed, side, _)| *needed && !section.elements.iter().any(|e| e.outstand == *side))
        .map(|(_, _, name)| name)
        .collect()
}

/// 🕳️ What the rows of a member leave out: the [`effect_notes`] of its loads, the inclined axes of an angle and the [`missing_plates`] of its section, which count as class 1 without a weld. A row that rests on a gap is open and never passes.
pub fn member_gaps(member: &AluminiumMember, section: &AluminiumSection) -> (String, String) {
    let mut gaps = effect_notes(member);
    if is_inclined(section) {
        gaps.0.push_str("; the principal axes of an angle are inclined: buckling takes its major and minor second moment with the longer buckling length, but the moments are not resolved into these axes");
        gaps.1.push_str("; die Hauptachsen eines Winkels sind geneigt: das Knicken rechnet mit seinem größten und kleinsten Trägheitsmoment und der größeren Knicklänge, die Momente sind aber nicht auf diese Achsen zerlegt");
    }
    let open = !matches!(section.kind, semio_s_artifact_norm_en1999_model::SectionKind::Chs | semio_s_artifact_norm_en1999_model::SectionKind::Rhs | semio_s_artifact_norm_en1999_model::SectionKind::Box);
    if open && member.actions.iter().any(|a| a.torsion_k != 0.0) {
        gaps.0.push_str("; the torque is checked as St. Venant torsion only, the warping stresses of the open section are not covered");
        gaps.1.push_str("; das Torsionsmoment ist nur als St.-Venant-Torsion nachgewiesen, die Wölbspannungen des offenen Querschnitts sind nicht erfasst");
    }
    for (en, de) in missing_plates(section) {
        gaps.0.push_str(&format!("; section '{}' has no {en} plate element, so the class of these plates is open and their local buckling and welds are not covered", section.id));
        gaps.1.push_str(&format!("; der Querschnitt '{}' hat keine {de} Blechelemente, daher ist die Klasse dieser Bleche offen und ihr örtliches Beulen und ihre Schweißnähte sind nicht erfasst", section.id));
    }
    gaps
}

pub fn member_label(id: &str) -> LocalizedCopy {
    loc(&format!("Member {id}"), &format!("Bauteil {id}"))
}

pub fn conn_label(id: &str) -> LocalizedCopy {
    loc(&format!("Connection {id}"), &format!("Anschluss {id}"))
}

/// 📏️ Note of the deflection and stress limits of section 7: EN 1999-1-1 7.2 leaves them to the project and DIN EN 1999-1-1/NA sets none, so the registry values are assumptions of this check.
pub const ASSUMED_LIMIT: (&str, &str) = ("; the limit is an assumption of this check, EN 1999-1-1 7.2 sets none: agree it for the project", "; der Grenzwert ist eine Annahme dieses Nachweises, EN 1999-1-1 7.2 legt keinen fest: für das Projekt vereinbaren");

/// 🔖️ Registry ids a funnelled utilisation check of the part, id and clause section rests on: the serviceability ratio of 7.2, the fire, fatigue, thin-wall and shell factors of their parts, γ_M2 (and γ_Mw for welds) of the connections of 8, else γ_M1 and γ_M2 of the resistances.
fn funnel_ndps(id: &str, part: &str, section: &str) -> Vec<&'static str> {
    use na_de::AnnexParams as P;
    if part.ends_with("1999-1-2") {
        vec![P::GAMMA_M_FI]
    } else if part.ends_with("1999-1-3") {
        vec![P::GAMMA_MF, P::GAMMA_FF]
    } else if section.starts_with('7') {
        vec![if id.contains("defl") { P::DEFLECTION_RATIO } else { P::STRESS_RATIO }]
    } else if part.ends_with("1999-1-4") || part.ends_with("1999-1-5") {
        vec![P::GAMMA_M1]
    } else if section.starts_with('8') && id.contains("weld") {
        vec![P::GAMMA_M1, P::GAMMA_M2, P::GAMMA_MW]
    } else if section.starts_with('8') {
        vec![P::GAMMA_M2]
    } else {
        vec![P::GAMMA_M1, P::GAMMA_M2]
    }
}

/// 🕳️ A check within its limit whose loads or calculation model do not cover the document has an unverified basis and is no pass; above the limit it stays a fail.
pub fn partly_covered(check: semio_s_plugin_norm_compliance::CheckBuilder, u: f64, complete: bool) -> semio_s_plugin_norm_compliance::CheckBuilder {
    if complete || !semio_s_plugin_norm_compliance::within_limit(u) { check } else { check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis) }
}

/// ✍️ A row that only compares entered values with each other: information without a limit while they fit, an input error otherwise. No clause limits them, so it never passes.
pub fn entered_values(check: semio_s_plugin_norm_compliance::CheckBuilder, fit: bool, value: Quantity, bound: Quantity) -> semio_s_plugin_norm_compliance::CheckBuilder {
    if fit { check.informative(value) } else { check.utilization(value, bound).status(semio_s_plugin_norm_compliance::CheckStatus::Fail) }
}

/// 🤝️ A comparison with a limit that no clause sets: it stays open on both sides of the limit, because an assumption proves neither a pass nor a fail.
pub fn assumed_limit(check: semio_s_plugin_norm_compliance::CheckBuilder) -> semio_s_plugin_norm_compliance::CheckBuilder { check.status(semio_s_plugin_norm_compliance::CheckStatus::UnverifiedBasis) }

/// ℹ️ A comparison that classifies or describes and that no clause requires to hold: information whose ratio is no utilisation.
pub fn descriptive(check: semio_s_plugin_norm_compliance::CheckBuilder) -> semio_s_plugin_norm_compliance::CheckBuilder { check.status(semio_s_plugin_norm_compliance::CheckStatus::Info) }

/// 📐️ The built check of [`utilization_builder`].
#[allow(clippy::too_many_arguments)]
pub fn utilization_check(
    id: String,
    part: &str,
    clause: ClauseId,
    subject: SubjectRef,
    title: LocalizedCopy,
    computed: Quantity,
    limit: Quantity,
    annex: AnnexChoice,
    factors: &[&str],
    explanation: LocalizedCopy,
    remedies: Vec<Remedy>,
) -> CheckResult {
    utilization_builder(id, part, clause, subject, title, computed, limit, annex, factors, explanation, remedies).build()
}

/// 📐️ One utilisation check, open for a status, stations or a note before it is built; it cites the rows of [`funnel_ndps`], the rows read since the last check and `factors`, the action and combination factors of the effects it uses (empty when the document supplies the effects or none enter).
#[allow(clippy::too_many_arguments)]
pub fn utilization_builder(
    id: String,
    part: &str,
    clause: ClauseId,
    subject: SubjectRef,
    title: LocalizedCopy,
    computed: Quantity,
    limit: Quantity,
    annex: AnnexChoice,
    factors: &[&str],
    explanation: LocalizedCopy,
    mut remedies: Vec<Remedy>,
) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let u = if limit.value.abs() > 0.0 { computed.value.abs() / limit.value.abs() } else if computed.value.abs() > 0.0 { f64::INFINITY } else { 0.0 };
    if u > 1.0 && remedies.is_empty() && !subject.path.is_empty() {
        let required = if subject.path.contains("bucklingLength") || subject.path.contains("ltbLength") {
            Quantity::new(computed.kind, (computed.value.abs() / u.max(1.0) * 0.99).max(1e-6))
        } else {
            Quantity::new(computed.kind, computed.value * (1.0 / u.max(1.0)) * 0.99)
        };
        remedies.push(Remedy::at_most(
            subject.clone(),
            computed,
            required,
            loc("Reduce the governing demand until utilization ≤ 1.", "Maßgebende Beanspruchung senken, bis Ausnutzung ≤ 1."),
        ));
    }
    let ndps = funnel_ndps(&id, part, &clause.section);
    let mut b = CheckResult::assess(id, part, clause, subject, title)
        .utilization(computed, limit)
        .annex(annex)
        .ndps(&ndps)
        .ndps(factors)
        .ndp_reads()
        .explanation(explanation);
    for r in remedies { b = b.remedy(r); }
    b
}

pub fn clause(section: &str) -> ClauseId { ClauseId::new("EN 1999-1-1", format!("§{section}"), section) }

/// 🧭 Whether the action leaf `leaf` of value `value` feeds one of the governing effects `reads` (`(leaf name, signed effect)`) with the sign of that effect: the line loads feed the shear force and the strong-axis moment, every other leaf feeds its own effect.
fn feeds(leaf: &str, value: f64, reads: &[(&str, f64)]) -> bool {
    reads.iter().any(|(read, effect)| value * effect > 0.0 && (*read == leaf || (matches!(leaf, "gKLine" | "qKLine") && matches!(*read, "vZK" | "mYK"))))
}

/// 🧩 Binds remedies that only help together into one joint plan: each names the paths of all in its options.
pub fn jointly(mut remedies: Vec<Remedy>) -> Vec<Remedy> {
    let paths: Vec<String> = remedies.iter().map(|r| r.target.path.clone()).collect();
    if paths.len() <= semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES {
        for remedy in &mut remedies { remedy.options = paths.clone(); }
    }
    remedies
}

/// 🧮 The largest common factor below 1 on all loads at which `holds` is met, by bisection; `holds` is met at 0 and stays met below any factor that meets it.
pub fn load_factor(holds: impl Fn(f64) -> bool) -> f64 {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if holds(mid) { lo = mid; } else { hi = mid; }
    }
    lo
}

/// 🩹 One at-most remedy per action leaf that feeds a governing effect the check reads (`reads`, the first one leads), each scaled by 0.99/u so that applying all of them clears a failing check of utilization `u`; a leaf that does not drive the check or works against it (opposite sign) is never offered, so every remedy lowers the check on its own.
pub fn leaf_remedies(owner_kind: &str, owner_id: &str, actions: &[semio_s_artifact_norm_en1999_model::MemberAction], u: f64, label: &LocalizedCopy, what_en: &str, what_de: &str, reads: &[(&str, f64)]) -> Vec<Remedy> {
    let mut out = Vec::new();
    if u <= 1.0 { return out; }
    for a in actions.iter().filter(|a| a.kind != semio_s_artifact_norm_en1999_model::ActionKind::Fire) {
        let leaves = [
            ("nK", a.n_k, true), ("vYK", a.v_y_k, true), ("vZK", a.v_z_k, true), ("mYK", a.m_y_k, false),
            ("mZK", a.m_z_k, false), ("gKLine", a.g_k_line, true), ("qKLine", a.q_k_line, true),
            ("torsionK", a.torsion_k, false), ("localLoadK", a.local_load_k, true),
        ];
        for (leaf, cur, is_force) in leaves {
            if cur.abs() < 1e-18 || !feeds(leaf, cur, reads) { continue; }
            let (name, name_de) = action_label(leaf);
            let to_q = |v: f64| if is_force { q_force(v) } else { q_moment(v) };
            out.push(Remedy::at_most(
                SubjectRef::new(owner_id, format!("{owner_kind}[id={owner_id}].actions[id={}].{leaf}", a.id), label.clone()),
                to_q(cur),
                to_q(cur * 0.99 / u),
                loc(&format!("{what_en} ({name} of {}).", a.id), &format!("{what_de} ({name_de} von {}).", a.id)),
            ));
        }
    }
    let lead = reads.first().map_or("", |(lead, _)| *lead);
    out.sort_by_key(|r| !r.target.path.ends_with(&format!(".{lead}")));
    out
}

/// ⚖️ The actions that carry weight under a combination: every permanent action and every other one whose combination factor `weight` is positive; the registry reads of the weights are not cited by the next check.
pub fn weighted_actions(actions: &[semio_s_artifact_norm_en1999_model::MemberAction], weight: impl Fn(&semio_s_artifact_norm_en1999_model::MemberAction) -> f64) -> Vec<semio_s_artifact_norm_en1999_model::MemberAction> {
    semio_s_plugin_norm_compliance::record_ndp_reads(|| actions.iter().filter(|a| a.kind == semio_s_artifact_norm_en1999_model::ActionKind::Permanent || weight(a) > 0.0).cloned().collect()).0
}

/// 🧯 A resistance that never drops below one millionth of the demand, so a zero resistance reports the capped utilization 10⁶ instead of a vanishing one.
pub fn floor_limit(demand: f64, resistance: f64) -> f64 {
    if resistance > demand.abs() * 1.0e-6 { resistance } else { demand.abs() * 1.0e-6 }
}

fn ratio(x: f64, r: f64) -> f64 {
    if x.abs() < 1e-12 { 0.0 } else if r <= 0.0 { 1.0e6 } else { (x.abs() / r).min(1.0e6) }
}

fn alloy_fail(id: String, part: &str, ctx_label: &str, material: &semio_s_artifact_norm_en1999_model::AluminiumMaterial, annex: AnnexChoice) -> CheckResult {
    let subject = SubjectRef::new(&material.id, format!("materials[id={}].designation", material.id), loc("Alloy", "Legierung"));
    CheckResult::assess(id, part, ClauseId::new("EN 1999-1-1", "§3.2", "3.2"), subject.clone(), loc("Alloy designation", "Legierungsbezeichnung"))
        .status(semio_s_plugin_norm_compliance::CheckStatus::Fail)
        .explanation(loc(
            &format!("No strength for alloy '{}' as {} ({ctx_label}): the designation is unknown, Table 3.2 does not list this product form, or a wall is thicker than its table covers.", material.designation, english_name(&material.product_form)),
            &format!("Keine Festigkeit für Legierung '{}' als {} ({ctx_label}): die Bezeichnung ist unbekannt, Tabelle 3.2 führt diese Erzeugnisform nicht oder eine Wand ist dicker, als ihre Tabelle erfasst.", material.designation, german_name(&material.product_form)),
        ))
        .annex(annex)
        .remedy(Remedy::one_of(subject, part_1_1::catalogue_alloys_in(material.product_form).into_iter().map(str::to_owned).collect(), loc("Pick a catalogue alloy from EN 1999-1-1 Table 3.2.", "Kataloglegierung nach EN 1999-1-1 Tabelle 3.2 wählen.")))
        .build()
}

pub fn alloy_unknown(id: String, ctx_label: &str, material: &semio_s_artifact_norm_en1999_model::AluminiumMaterial, annex: AnnexChoice) -> CheckResult {
    alloy_fail(id, "DIN EN 1999-1-1", ctx_label, material, annex)
}

/// 🔖️ Registry rows behind the intermediate results that several checks of a member share: the strength, the class and effective section, the net section, the shape factors, the buckling curves, the shear buckling of the web and the patch load.
#[derive(Clone, Debug, Default)]
pub struct SharedRows {
    pub strength: Vec<&'static str>,
    pub section: Vec<&'static str>,
    pub net: Vec<&'static str>,
    pub bending: Vec<&'static str>,
    pub flexural: Vec<&'static str>,
    pub torsional: Vec<&'static str>,
    pub lateral: Vec<&'static str>,
    pub shear: Vec<&'static str>,
    pub patch: Vec<&'static str>,
}

impl SharedRows {
    /// 🔖️ The shared rows the check family `id` rests on; `tension` tells whether the member is in tension.
    pub fn of(&self, id: &str, tension: bool) -> Vec<&'static str> {
        let groups = match id {
            "en1999.6.2.3.n" if tension => vec![&self.net],
            "en1999.6.2.3.n" => vec![&self.section],
            "en1999.6.2.5.m" | "en1999.6.2.5.mz" => vec![&self.section, &self.bending],
            "en1999.6.2.8.mv" => vec![&self.section, &self.bending, &self.shear],
            "en1999.6.2.7.vt" | "en1999.6.7.4.vb" => vec![&self.shear],
            "en1999.6.7.5.patch" => vec![&self.patch],
            "en1999.6.2.9.nm" if tension => vec![&self.section, &self.bending, &self.net],
            "en1999.6.2.9.nm" => vec![&self.section, &self.bending],
            "en1999.6.3.1.fb" | "en1999.6.3.1.fb.z" | "en1999.6.3.1.haz" => vec![&self.section, &self.flexural],
            "en1999.6.3.1.tb" => vec![&self.section, &self.torsional],
            "en1999.6.3.2.ltb" => vec![&self.section, &self.bending, &self.lateral],
            "en1999.6.3.3.int" => vec![&self.section, &self.bending, &self.flexural, &self.torsional, &self.lateral],
            _ => Vec::new(),
        };
        std::iter::once(&self.strength).chain(groups).flatten().copied().collect()
    }
}

struct Run<'a> {
    member: &'a AluminiumMember,
    annex: AnnexChoice,
    gov: &'a GoverningEffects,
    haz_ndps: Vec<&'static str>,
    rows: SharedRows,
    act_dig: (String, String),
    sup_dig: (String, String),
    gaps: (String, String),
    lengths: LengthUse,
}

impl Run<'_> {
    #[allow(clippy::too_many_arguments)]
    fn emit(&self, out: &mut Vec<CheckResult>, id: &str, sec: &str, title: (&str, &str), computed: Quantity, limit: Quantity, expl: (String, String), path: String, remedies: Vec<Remedy>) {
        let (member, udl) = (self.member, self.udl());
        let shape: Option<Box<dyn Fn(f64) -> f64 + '_>> = match sec {
            "6.2.3" | "6.3.1.1" | "6.3.1.4" => Some(Box::new(|_| 1.0)),
            "6.2.5" | "6.2.8" | "6.3.2" => Some(Box::new(move |s| moment_shape(member, udl, s))),
            "6.2.6" | "6.7.4" => Some(Box::new(move |s| shear_shape(member, udl, s))),
            _ => None,
        };
        let stations = shape.map_or_else(Vec::new, |shape| stations_along(computed, limit, |s| (shape(s) * computed.value.abs() / limit.value.abs().max(1e-300), vec![Quantity::new(computed.kind, computed.value * shape(s)), limit])));
        self.emit_stations(out, id, sec, title, computed, limit, expl, path, remedies, stations);
    }

    fn udl(&self) -> bool {
        self.member.actions.iter().find(|a| a.id == self.gov.action_id).is_some_and(|a| part_en1990::line_load_governs(self.member, a))
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_stations(&self, out: &mut Vec<CheckResult>, id: &str, sec: &str, title: (&str, &str), computed: Quantity, limit: Quantity, expl: (String, String), path: String, remedies: Vec<Remedy>, stations: Vec<Station>) {
        let (gap_en, gap_de) = &self.gaps;
        let assumed = AssumedLengths::of(id, self.lengths, self.member, self.gov);
        let (note_en, note_de) = (format!("{gap_en}{}", assumed.note.0), format!("{gap_de}{}", assumed.note.1));
        let u = ratio(computed.value, limit.value);
        let tag_en = format!(" (ULS {}, lead {}); {}; {}{note_en}", self.gov.label(), self.gov.action_id, self.act_dig.0, self.sup_dig.0);
        let tag_de = format!(" (GZT {}, führend {}); {}; {}{note_de}", self.gov.label(), self.gov.action_id, self.act_dig.1, self.sup_dig.1);
        let softened: &[&str] = if matches!(id, "en1999.6.2.7.t" | "en1999.6.7.5.patch") { &[] } else { &self.haz_ndps };
        let factors = [self.gov.ndps.as_slice(), softened, &self.rows.of(id, self.gov.n_ed >= 0.0)].concat();
        let check = utilization_builder(
            format!("{id}.{}", self.member.id),
            "DIN EN 1999-1-1",
            clause(sec),
            SubjectRef::new(&self.member.id, path, member_label(&self.member.id)),
            loc(title.0, title.1),
            computed,
            limit,
            self.annex,
            &factors,
            loc(&format!("{}{tag_en}", expl.0), &format!("{}{tag_de}", expl.1)),
            [remedies, assumed.remedies(self.member, u)].concat(),
        ).stations(stations);
        out.push(partly_covered(check, u, gap_en.is_empty() && assumed.open.is_empty()).build());
    }

    fn loads(&self, u: f64, what_en: &str, what_de: &str, reads: &[(&str, f64)]) -> Vec<Remedy> {
        leaf_remedies("members", &self.member.id, &self.member.actions, u, &member_label(&self.member.id), what_en, what_de, reads)
    }
}

fn solve_length(l_start: f64, need: f64, resistance: impl Fn(f64) -> f64) -> f64 {
    let (mut lo, mut hi) = (0.05, l_start.max(0.1));
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if resistance(mid) >= need { lo = mid; } else { hi = mid; }
    }
    lo
}

/// 📈 η of the web from the stresses of N and M_y; under M_z a web away from the centroid (box, channel, angle) carries a further even compression, so its gradient is flatter.
fn web_gradient(section: &AluminiumSection, gross: &part_1_1::Props, gov: &GoverningEffects) -> f64 {
    use semio_s_artifact_norm_en1999_model::SectionKind as K;
    let even = if matches!(section.kind, K::Box | K::Rhs | K::Channel | K::Angle) { gov.m_z_ed.abs() / gross.wz.max(1e-18) } else { 0.0 };
    let axial = even - gov.n_ed / gross.a.max(1e-18);
    let bending = gov.m_y_ed.abs() / gross.wy.max(1e-18);
    if axial + bending > 0.0 { part_1_1::stress_gradient_eta((axial - bending) / (axial + bending)) } else { 1.0 }
}

/// 🔗️ κ_0 = A_eff,haz/A_eff of a member with longitudinal welds, `None` without a weld.
pub fn kappa_start(section: &AluminiumSection, a_haz: f64, a_loc: f64) -> Option<f64> { (section.elements.iter().any(|e| e.welded) && a_loc > 0.0).then_some(a_haz / a_loc) }

/// ♨️ The strength of a cross-section with a localized transverse weld as a share of f_o/γ_M1: ρ_u,haz·f_u/γ_M2, at most 1; 1 without such a weld.
pub fn local_weld(member: &AluminiumMember, alloy: &part_1_1::AlloyProps, params: &na_de::AnnexParams) -> f64 {
    if member.transverse_weld { (alloy.rho_u_haz * alloy.f_u_pa / params.gamma_m2 / (alloy.f_o_pa / params.gamma_m1)).min(1.0) } else { 1.0 }
}

/// ✂️ The share (2·V/V_Rd − 1)² of f_o that a shear force between half and all of its resistance takes from the other effects; 0 above it, where the shear check itself fails.
pub fn shear_reduction(v: f64, v_rd: f64) -> f64 { if v.abs() > 0.5 * v_rd && v.abs() < v_rd { (2.0 * v.abs() / v_rd - 1.0).powi(2) } else { 0.0 } }

/// ♨️ N_t,Rd, N_c,Rd, M_y,Rd and M_z,Rd of the cross-section, each no more than the unwelded section `loc_p` carries in the HAZ of a transverse weld.
fn beside_a_weld(resistances: [f64; 4], loc_p: &part_1_1::Props, share: f64, f_o_over_gamma: f64) -> [f64; 4] {
    if share >= 1.0 { return resistances; }
    let bound = [loc_p.a, loc_p.a, loc_p.wy, loc_p.wz].map(|size| size * share * f_o_over_gamma);
    std::array::from_fn(|i| resistances[i].min(bound[i]))
}

/// 🧭️ β/ε and the class limits of the plate that governs the class; a section without plate elements has no limit here, its rows stay open through [`member_gaps`].
fn governing_plate(section: &AluminiumSection, f_o_pa: f64, class_a: bool, eta: f64) -> (f64, [f64; 3]) {
    if part_1_1::is_tube(section) {
        (part_1_1::tube_beta(section) / part_1_1::epsilon(f_o_pa), part_1_1::class_limits(class_a, false, false))
    } else {
        part_1_1::governing_element(section, f_o_pa, class_a, eta).map_or((0.0, [f64::INFINITY; 3]), |(_, beta, limits)| (beta, limits))
    }
}

fn member_uls(
    member: &AluminiumMember,
    section: &AluminiumSection,
    material: &semio_s_artifact_norm_en1999_model::AluminiumMaterial,
    annex: AnnexChoice,
    params: &na_de::AnnexParams,
    alloy: &part_1_1::AlloyProps,
    gov: &GoverningEffects,
    haz_extents: &[(String, f64)],
    web_rows: &[(String, f64)],
) -> Vec<CheckResult> {
    let mut out = Vec::new();
    let (fo, fu, g1, g2) = (alloy.f_o_pa, alloy.f_u_pa, params.gamma_m1, params.gamma_m2);
    let class_a = alloy.buckling_class_a;
    let (n, vy, vz, my, mz) = (gov.n_ed, gov.v_y_ed, gov.v_z_ed, gov.m_y_ed, gov.m_z_ed);
    let nc = (-n).max(0.0);
    let gross = part_1_1::props(section, &EffCtx::gross(fo, class_a));
    let (eta, eta_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| web_gradient(section, &gross, gov));
    let base = EffCtx { f_o_pa: fo, class_a, eta_web: eta, local: true, haz_rho: None, haz_extents };
    let ((class, loc_p, eff_o, (gov_beta, gov_limits)), section_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        (
            part_1_1::section_class(section, fo, class_a, eta),
            part_1_1::props(section, &base),
            part_1_1::props(section, &EffCtx { haz_rho: Some(alloy.rho_o_haz), ..base }),
            governing_plate(section, fo, class_a, eta),
        )
    });
    let section_rows = [alloy.rows.classified(), eta_rows, section_rows].concat();
    let has_haz = section.elements.iter().any(|e| e.welded);
    let ((haz_o, haz_u), mut haz_ndps) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        (
            part_1_1::props(section, &EffCtx { local: false, haz_rho: Some(alloy.rho_o_haz), ..base }),
            part_1_1::props(section, &EffCtx { local: false, haz_rho: Some(alloy.rho_u_haz), ..base }),
        )
    });
    if has_haz { haz_ndps.extend(alloy.rows.haz_yielding()); }
    let weld_rows: Vec<&'static str> = member.transverse_weld.then(|| alloy.rows.haz_yielding()).unwrap_or_default();
    let mut run = Run { member, annex, gov, haz_ndps, rows: SharedRows { strength: alloy.rows.yielding(), section: section_rows, ..SharedRows::default() }, act_dig: actions_digest(&member.actions), sup_dig: member_support_digest(member), gaps: member_gaps(member, section), lengths: LengthUse::of(section) };
    let path_n = format!("members[id={}].actions[id={}].nK", member.id, gov.action_id);
    let path_m = format!("members[id={}].actions[id={}].mYK", member.id, gov.action_id);
    let path_mz = format!("members[id={}].actions[id={}].mZK", member.id, gov.action_id);
    let path_vy = format!("members[id={}].actions[id={}].vYK", member.id, gov.action_id);
    let path_vz = format!("members[id={}].actions[id={}].vZK", member.id, gov.action_id);

    for el in section.elements.iter().map(|e| part_1_1::judged_plate(section, e)) {
        let el = &el;
        let b_eps = part_1_1::element_beta_over_eps(el, fo, eta);
        let outstand = part_1_1::behaves_outstand(el);
        let lim = part_1_1::class_limits(class_a, outstand, el.welded);
        let el_class = part_1_1::class_of(b_eps, lim);
        let rho = part_1_1::rho_c(b_eps, class_a, outstand, el.welded);
        let path = format!("sections[id={}].elements[id={}].thickness", section.id, el.id);
        let tag_en = format!(" (ULS {}, lead {})", gov.label(), gov.action_id);
        let tag_de = format!(" (GZT {}, führend {})", gov.label(), gov.action_id);
        let c = CheckResult::assess(
            format!("en1999.6.1.4.class.{}.{}", member.id, el.id), "DIN EN 1999-1-1", clause("6.1.4"),
            SubjectRef::new(&member.id, path, member_label(&member.id)),
            loc("Cross-section classification (Table 6.2)", "Querschnittsklasse (Tabelle 6.2)"),
        )
        .utilization(q_dim(b_eps), q_dim(lim[2]))
        .annex(annex)
        .explanation(loc(
            &format!("Plate {} β/ε = {b_eps:.2} (η = {eta:.2}), limits {:.1}/{:.1}/{:.1} → class {}, ρ_c = {rho:.4}; the class-4 effective thickness t_eff = ρ_c·t enters A_eff and W_eff{tag_en}", el.id, lim[0], lim[1], lim[2], el_class as u8),
            &format!("Blech {} β/ε = {} (η = {}), Grenzen {}/{}/{} → Klasse {}, ρ_c = {}; die wirksame Dicke t_eff = ρ_c·t geht in A_eff und W_eff ein{tag_de}", el.id, semio_s_plugin_norm_compliance::german_number(format_args!("{b_eps:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eta:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim[0])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim[1])), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", lim[2])), el_class as u8, semio_s_plugin_norm_compliance::german_number(format_args!("{rho:.4}"))),
        ));
        out.push(descriptive(c).ndps(&[na_de::AnnexParams::GAMMA_M1, na_de::AnnexParams::GAMMA_M2]).ndps(&gov.ndps).ndps(&run.rows.section).ndp_reads().build());
    }

    let n_t_yield = haz_o.a * fo / g1;
    let (n_t_ult, net_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (if has_haz { haz_u.a } else { part_1_1::net_section_factor() * gross.a }) * fu / g2);
    run.rows.net = [net_rows, alloy.rows.ultimate(), has_haz.then(|| alloy.rows.haz_ultimate()).unwrap_or_default()].concat();
    let ((alpha_y, alpha_z), bending_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let (wpl_y, wpl_z) = part_1_1::plastic_moduli(section);
        let alpha = |w_pl: f64, w_el: f64| if has_haz { 1.0 } else { part_1_1::shape_factor(class, w_pl, w_el, gov_beta, gov_limits) };
        (alpha(wpl_y, gross.wy), alpha(wpl_z, gross.wz))
    });
    run.rows.bending = bending_rows;
    let w_y = if has_haz { eff_o.wy } else if class == SectionClass::Class4 { loc_p.wy } else { gross.wy };
    let w_z = if has_haz { eff_o.wz } else if class == SectionClass::Class4 { loc_p.wz } else { gross.wz };
    let m_free_y = alpha_y * w_y * fo / g1;
    let weld_share = local_weld(member, alloy, params);
    let [n_t_rd, n_c_rd, m_rd_y, m_rd_z] = beside_a_weld([n_t_yield.min(n_t_ult), eff_o.a * fo / g1, m_free_y, alpha_z * w_z * fo / g1], &loc_p, weld_share, fo / g1);
    if weld_share < 1.0 {
        let weld = [alloy.rows.ultimate(), alloy.rows.haz_ultimate()].concat();
        for rows in [&mut run.rows.net, &mut run.rows.section, &mut run.rows.bending] { rows.extend(&weld); }
    }
    let v_share = if member.transverse_weld { alloy.rho_o_haz } else { 1.0 };
    let (n_abs, n_rd, n_title) = if n >= 0.0 {
        (n, n_t_rd, ("Tension resistance N_t,Rd (yield, net/HAZ ultimate)", "Zugwiderstand N_t,Rd (Fließen, Netto/WEZ-Bruch)"))
    } else {
        (-n, n_c_rd, ("Compression resistance N_c,Rd (A_eff, HAZ)", "Druckwiderstand N_c,Rd (A_eff, WEZ)"))
    };
    let mut rem = run.loads(n_abs / n_rd.max(1e-18), "Reduce the axial force", "Normalkraft senken", &[("nK", n)]);
    if n_abs > n_rd {
        rem.push(Remedy::one_of(
            SubjectRef::new(&material.id, format!("materials[id={}].designation", material.id), loc("Alloy", "Legierung")),
            vec!["aw6082-t6".into(), "aw6061-t6".into()],
            loc("Upgrade alloy/temper to raise f_o.", "Legierung/Zustand erhöhen, um f_o zu steigern."),
        ));
    }
    run.emit(&mut out, "en1999.6.2.3.n", "6.2.3", n_title, q_force(n_abs), q_force(n_rd),
        (format!("N_Ed = {:.1} kN, N_o,Rd = {:.1} kN (A_haz,o = {:.1} mm²), N_u,Rd = {:.1} kN, N_c,Rd = {:.1} kN (A_eff = {:.1} mm²)", n / 1e3, n_t_yield / 1e3, haz_o.a * 1e6, n_t_ult / 1e3, n_c_rd / 1e3, eff_o.a * 1e6),
         format!("N_Ed = {} kN, N_o,Rd = {} kN (A_WEZ,o = {} mm²), N_u,Rd = {} kN, N_c,Rd = {} kN (A_eff = {} mm²)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_t_yield / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", haz_o.a * 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_t_ult / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_c_rd / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", eff_o.a * 1e6)))),
        path_n.clone(), rem);

    let v_pl_z = haz_o.a_v.min(gross.a_v * v_share) * fo / (3.0f64.sqrt() * g1);
    let v_pl_y = haz_o.a_f.min(gross.a_f * v_share) * fo / (3.0f64.sqrt() * g1);
    let rho_y = shear_reduction(vy, v_pl_y);
    let m_v_z = m_rd_z * (1.0 - rho_y);
    let rem = run.loads(my.abs() / m_rd_y.max(1e-18), "Reduce the strong-axis moment", "Moment um die starke Achse senken", &[("mYK", my)]);
    run.emit(&mut out, "en1999.6.2.5.m", "6.2.5", ("Bending resistance M_y,Rd", "Biegewiderstand M_y,Rd"), q_moment(my.abs()), q_moment(m_rd_y),
        (format!("M_y,Ed = {:.2} kNm, α = {alpha_y:.3}, W = {:.0} mm³, class {}, M_y,Rd = {:.2} kNm", my / 1e3, w_y * 1e9, class as u8, m_rd_y / 1e3),
         format!("M_y,Ed = {} kNm, α = {}, W = {:.0} mm³, Klasse {}, M_y,Rd = {} kNm", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", my / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_y:.3}")), w_y * 1e9, class as u8, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_rd_y / 1e3)))),
        path_m.clone(), rem);
    let rem = run.loads(mz.abs() / m_v_z.max(1e-18), "Reduce the weak-axis moment", "Moment um die schwache Achse senken", &[("mZK", mz)]);
    run.emit(&mut out, "en1999.6.2.5.mz", "6.2.5", ("Bending resistance M_z,Rd", "Biegewiderstand M_z,Rd"), q_moment(mz.abs()), q_moment(m_v_z),
        (format!("M_z,Ed = {:.2} kNm, α = {alpha_z:.3}, W = {:.0} mm³, M_z,Rd = {:.2} kNm", mz / 1e3, w_z * 1e9, m_v_z / 1e3),
         format!("M_z,Ed = {} kNm, α = {}, W = {:.0} mm³, M_z,Rd = {} kNm", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", mz / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_z:.3}")), w_z * 1e9, semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_v_z / 1e3)))),
        path_mz.clone(), rem);

    let hw = (section.height - 2.0 * section.flange_thickness).max(0.0);
    let tw = section.web_thickness;
    let web_panels = web_stiffener::web_panels(member.length, &web_rows.iter().map(|(_, p)| *p).collect::<Vec<f64>>());
    let spacings = web_stiffener::spacings(&web_panels);
    let a_widest = web_stiffener::widest(&web_panels);
    let (rho_v, shear_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| if part_1_1::is_tube(section) || tw <= 0.0 || hw <= 0.0 { 1.0 } else { spacings.iter().map(|a| part_1_1::shear_buckling_rho(hw / tw, fo, hw, *a)).fold(f64::INFINITY, f64::min) });
    run.rows.shear = shear_rows;
    let (panels_en, panels_de) = if web_panels.is_empty() { ("web unstiffened over the member length".to_string(), "Steg über die Bauteillänge ungesteift".to_string()) } else { (format!("{} web panels between the transverse stiffeners and the supports, widest a = {:.0} mm", web_panels.len(), a_widest * 1e3), format!("{} Stegfelder zwischen den Quersteifen und den Auflagern, breitestes a = {:.0} mm", web_panels.len(), a_widest * 1e3)) };
    let v_b_rd = rho_v * v_pl_z;
    let rem = run.loads(vz.abs() / v_pl_z.max(1e-18), "Reduce the shear force V_z", "Querkraft V_z senken", &[("vZK", vz)]);
    run.emit(&mut out, "en1999.6.2.6.v", "6.2.6", ("Shear resistance V_z,Rd", "Querkraftwiderstand V_z,Rd"), q_force(vz.abs()), q_force(v_pl_z),
        (format!("V_z,Ed = {:.1} kN, A_v = {:.1} mm², V_pl,Rd = {:.1} kN", vz / 1e3, haz_o.a_v * 1e6, v_pl_z / 1e3),
         format!("V_z,Ed = {} kN, A_v = {} mm², V_pl,Rd = {} kN", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", vz / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", haz_o.a_v * 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_pl_z / 1e3)))),
        path_vz.clone(), rem);
    let rem = run.loads(vy.abs() / v_pl_y.max(1e-18), "Reduce the shear force V_y", "Querkraft V_y senken", &[("vYK", vy)]);
    run.emit(&mut out, "en1999.6.2.6.vy", "6.2.6", ("Shear resistance V_y,Rd (flanges)", "Querkraftwiderstand V_y,Rd (Gurte)"), q_force(vy.abs()), q_force(v_pl_y),
        (format!("V_y,Ed = {:.1} kN, A_v,y = {:.1} mm², V_pl,y,Rd = {:.1} kN", vy / 1e3, haz_o.a_f * 1e6, v_pl_y / 1e3),
         format!("V_y,Ed = {} kN, A_v,y = {} mm², V_pl,y,Rd = {} kN", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", vy / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", haz_o.a_f * 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_pl_y / 1e3)))),
        path_vy.clone(), rem);
    let hw_tw = if tw > 0.0 { hw / tw } else { 0.0 };
    let mut rem = run.loads(vz.abs() / v_b_rd.max(1e-18), "Reduce the shear force V_z", "Querkraft V_z senken", &[("vZK", vz)]);
    if vz.abs() > v_b_rd && !part_1_1::is_tube(section) && tw > 0.0 && hw > 0.0 {
        let passes = |panels: &[f64]| web_stiffener::spacings(panels).iter().map(|a| part_1_1::shear_buckling_rho(hw / tw, fo, hw, *a)).fold(f64::INFINITY, f64::min) * v_pl_z >= vz.abs();
        if let Some(x) = web_stiffener::minimal_insert(member.length, web_rows, passes) {
            let id = web_stiffener::fresh_id(&member.id, web_rows);
            let row = format!(r#"{{"id":"{id}","girderId":"{}","position":"$required","width":{},"thickness":{},"sides":"two"}}"#, member.id, 0.1 * hw, tw);
            rem.push(Remedy::insert(SubjectRef::new(&id, "transverseStiffeners", loc(&format!("Transverse stiffeners of {}", member.id), &format!("Quersteifen von {}", member.id))), row, q_length(x), loc(&format!("Insert a transverse stiffener at x = {:.2} m so that every web panel resists the shear force.", x), &format!("Quersteife bei x = {} m einfügen, sodass jedes Stegfeld die Querkraft aufnimmt.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", x))))));
        }
        if let Some((id, from, to)) = web_stiffener::nearest_move(member.length, web_rows, passes) {
            rem.push(Remedy::exactly(SubjectRef::new(&id, format!("transverseStiffeners[id={id}].position"), loc(&format!("Transverse stiffener {id}"), &format!("Quersteife {id}"))), q_length(from), q_length(to), loc("Move the transverse stiffener so that every web panel resists the shear force.", "Quersteife so verschieben, dass jedes Stegfeld die Querkraft aufnimmt.")));
        }
    }
    run.emit(&mut out, "en1999.6.7.4.vb", "6.7.4", ("Web shear buckling V_b,Rd", "Stegschubbeulen V_b,Rd"), q_force(vz.abs()), q_force(v_b_rd),
        (format!("h_w/t_w = {hw_tw:.1}, ρ_v = {rho_v:.3}, V_b,Rd = {:.1} kN ({panels_en})", v_b_rd / 1e3),
         format!("h_w/t_w = {}, ρ_v = {}, V_b,Rd = {} kN ({panels_de})", semio_s_plugin_norm_compliance::german_number(format_args!("{hw_tw:.1}")), semio_s_plugin_norm_compliance::german_number(format_args!("{rho_v:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_b_rd / 1e3)))),
        path_vz.clone(), rem);

    let w_t = part_1_1::torsion_modulus(section);
    let t_rd = w_t * fo / (3.0f64.sqrt() * g1);
    let tau_t = if w_t > 0.0 { gov.t_ed.abs() / w_t } else { 0.0 };
    let path_t = format!("members[id={}].actions[id={}].torsionK", member.id, gov.action_id);
    let rem = run.loads(gov.t_ed.abs() / t_rd.max(1e-18), "Reduce the torque", "Torsionsmoment senken", &[("torsionK", gov.t_ed)]);
    run.emit(&mut out, "en1999.6.2.7.t", "6.2.7", ("Torsion resistance T_Rd", "Torsionswiderstand T_Rd"), q_moment(gov.t_ed.abs()), q_moment(floor_limit(gov.t_ed, t_rd)),
        (format!("T_Ed = {:.2} kNm, W_t = {:.0} mm³, τ_t,Ed = {:.1} MPa, T_Rd = {:.2} kNm (St. Venant torsion)", gov.t_ed / 1e3, w_t * 1e9, tau_t / 1e6, t_rd / 1e3),
         format!("T_Ed = {} kNm, W_t = {:.0} mm³, τ_t,Ed = {} MPa, T_Rd = {} kNm (St.-Venantsche Torsion)", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", gov.t_ed / 1e3)), w_t * 1e9, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", tau_t / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", t_rd / 1e3)))),
        path_t.clone(), rem);
    let v_rd_t = v_pl_z.min(v_b_rd) * (1.0 - tau_t * 3.0f64.sqrt() * g1 / fo).max(0.0);
    let rem = run.loads(vz.abs() / v_rd_t.max(1e-18), "Reduce the shear force or the torque", "Querkraft oder Torsionsmoment senken", &if v_rd_t > 0.0 { vec![("vZK", vz), ("torsionK", gov.t_ed)] } else { vec![("torsionK", gov.t_ed)] });
    run.emit(&mut out, "en1999.6.2.7.vt", "6.2.7", ("Shear with torsion V_Rd,T", "Querkraft mit Torsion V_Rd,T"), q_force(vz.abs()), q_force(floor_limit(vz, v_rd_t)),
        (format!("V_Rd,T = V_Rd·(1 − τ_t,Ed·√3·γ_M1/f_o) = {:.1} kN", v_rd_t / 1e3),
         format!("V_Rd,T = V_Rd·(1 − τ_t,Ed·√3·γ_M1/f_o) = {} kN", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", v_rd_t / 1e3)))),
        path_vz.clone(), rem);
    if !part_1_1::is_tube(section) {
        let webs = if matches!(section.kind, semio_s_artifact_norm_en1999_model::SectionKind::Box | semio_s_artifact_norm_en1999_model::SectionKind::Rhs) { 2.0 } else { 1.0 };
        let ((a_patch, f_one), patch_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| spacings.iter().map(|a| (*a, part_1_1::patch_load_resistance(hw, tw, section.width, section.flange_thickness, member.bearing_length, *a, fo, g1))).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or((0.0, 0.0)));
        run.rows.patch = patch_rows;
        let f_rd = webs * f_one;
        let path_f = format!("members[id={}].actions[id={}].localLoadK", member.id, gov.action_id);
        let rem = run.loads(gov.f_loc_ed.abs() / f_rd.max(1e-18), "Reduce the patch load", "Einzellast senken", &[("localLoadK", gov.f_loc_ed)]);
        run.emit(&mut out, "en1999.6.7.5.patch", "6.7.5", ("Patch load resistance F_Rd", "Beulwiderstand unter Einzellast F_Rd"), q_force(gov.f_loc_ed.abs()), q_force(floor_limit(gov.f_loc_ed, f_rd)),
            (format!("F_Ed = {:.1} kN, s_s = {:.0} mm, a = {:.0} mm, F_Rd = {:.1} kN", gov.f_loc_ed / 1e3, member.bearing_length * 1e3, a_patch * 1e3, f_rd / 1e3),
             format!("F_Ed = {} kN, s_s = {:.0} mm, a = {:.0} mm, F_Rd = {} kN", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", gov.f_loc_ed / 1e3)), member.bearing_length * 1e3, a_patch * 1e3, semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", f_rd / 1e3)))),
            path_f, rem);
    }
    let v_rd_eff = v_pl_z.min(v_b_rd);
    let rho_of = |v: f64| if v_rd_eff > 0.0 && v > 0.5 * v_rd_eff { (2.0 * v / v_rd_eff - 1.0).powi(2) } else { 0.0 };
    let m_v_of = |v: f64| (m_rd_y - rho_of(v) * haz_o.a_v * haz_o.a_v / (4.0 * tw.max(1e-9)) * fo / g1).max(0.0);
    let (rho_vm, m_v_rd) = (rho_of(vz.abs()), m_v_of(vz.abs()));
    let rem = if m_v_rd > 0.0 {
        run.loads(my.abs() / m_v_rd, "Reduce the strong-axis moment", "Moment um die starke Achse senken", &[("mYK", my), ("vZK", if rho_vm > 0.0 { vz } else { 0.0 })])
    } else if my.abs() > 0.0 {
        let factor = load_factor(|f| my.abs() * f <= m_v_of(vz.abs() * f));
        jointly(run.loads(1.0 / factor.max(1e-6), "Reduce all loads that drive the shear force and the moment together", "Alle Lasten, die Querkraft und Moment bestimmen, gemeinsam senken", &[("vZK", vz), ("mYK", my)]))
    } else {
        Vec::new()
    };
    run.emit(&mut out, "en1999.6.2.8.mv", "6.2.8", ("Bending with shear M_V,Rd", "Biegung mit Querkraft M_V,Rd"), q_moment(my.abs()), q_moment(floor_limit(my, m_v_rd)),
        (format!("ρ_V = {rho_vm:.3} (V_z,Ed/V_Rd = {:.3}), M_V,Rd = {:.2} kNm", vz.abs() / v_rd_eff.max(1e-18), m_v_rd / 1e3),
         format!("ρ_V = {} (V_z,Ed/V_Rd = {}), M_V,Rd = {} kNm", semio_s_plugin_norm_compliance::german_number(format_args!("{rho_vm:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", vz.abs() / v_rd_eff.max(1e-18))), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_v_rd / 1e3)))),
        path_m.clone(), rem);

    let rho_z = shear_reduction(vz, v_rd_eff);
    let nm_rd = (if n >= 0.0 { n_t_rd } else { n_c_rd }) * (1.0 - rho_z * haz_o.a_v / gross.a.max(1e-18)).max(0.0);
    let (m_rd_y, m_rd_z) = (if rho_z > 0.0 { m_rd_y.min(m_v_rd) } else { m_rd_y }, m_v_z);
    let by_shear = if rho_z > 0.0 || rho_y > 0.0 { ", resistances reduced by the shear force" } else { "" };
    let e_nz = if class == SectionClass::Class4 { (loc_p.zg - gross.zg).abs() } else { 0.0 };
    let e_ny = if class == SectionClass::Class4 { (loc_p.yg - gross.yg).abs() } else { 0.0 };
    let linear_class = class >= SectionClass::Class3 || has_haz;
    let (psi, eta_y, xi_z) = if linear_class { (1.0, 1.0, 1.0) } else { part_1_1::section_interaction_exponents(section.kind, alpha_y) };
    let (u_nm, nm_text) = if linear_class {
        let u = ratio(n_abs, nm_rd) + ratio(my.abs() + n_abs * e_nz, m_rd_y) + ratio(mz.abs() + n_abs * e_ny, m_rd_z);
        (u,
         format!("N/N_Rd + (M_y + N·e_N,z)/M_y,Rd + (M_z + N·e_N,y)/M_z,Rd = {u:.3}{by_shear} (class {}, e_N,z = {:.2} mm, e_N,y = {:.2} mm)", class as u8, e_nz * 1e3, e_ny * 1e3))
    } else {
        let u = ratio(n_abs, nm_rd).powf(psi) + ratio(my, m_rd_y).powf(eta_y) + ratio(mz, m_rd_z).powf(xi_z);
        (u,
         format!("(N/N_Rd)^{psi:.2} + (M_y/M_y,Rd)^{eta_y} + (M_z/M_z,Rd)^{xi_z} = {u:.3}{by_shear} (class {})", class as u8))
    };
    let (nm_en, nm_de) = in_both(nm_text, &[("class ", "Klasse "), ("resistances reduced by the shear force", "Widerstände durch die Querkraft gemindert")]);
    let rem = run.loads(u_nm, "Reduce the combined axial force and moments", "Normalkraft und Momente gemeinsam senken", &[("nK", n), ("mYK", my), ("mZK", mz)]);
    let udl = run.udl();
    let stations = stations_along(q_dim(u_nm), q_dim(1.0), |s| {
        let f = moment_shape(member, udl, s);
        let u = if linear_class {
            ratio(n_abs, nm_rd) + ratio(my.abs() * f + n_abs * e_nz, m_rd_y) + ratio(mz.abs() * f + n_abs * e_ny, m_rd_z)
        } else {
            ratio(n_abs, nm_rd).powf(psi) + ratio(my * f, m_rd_y).powf(eta_y) + ratio(mz * f, m_rd_z).powf(xi_z)
        };
        (u, vec![q_dim(u)])
    });
    run.emit_stations(&mut out, "en1999.6.2.9.nm", "6.2.9", ("Combined axial force and bending", "Interaktion Normalkraft und Biegung"), q_dim(u_nm), q_dim(1.0), (nm_en, nm_de), path_n.clone(), rem, stations);

    let [(i_y, l_cr_y), (i_z, l_cr_z)] = flexure(member, section);
    let l_cr_t = buckling_length(member, BucklingMode::T);
    let l_lt = buckling_length(member, BucklingMode::Lateral);
    let a_loc = loc_p.a;
    let start = kappa_start(section, eff_o.a, a_loc);
    let kappa_0 = start.unwrap_or(1.0);
    let ((alpha, lambda_0), curve_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::buckling_curve(class_a));
    let omega = |kappa_chi: f64, l: f64| if member.transverse_weld { part_1_1::omega_x(kappa_chi, alloy.rho_o_haz, member.transverse_weld_offset, l) } else { 1.0 };
    let n_b = |i: f64, l: f64| {
        let lam = part_1_1::lambda_bar(l, i, a_loc, fo);
        let kc = part_1_1::kappa(start, lam, class_a) * part_1_1::chi_from_lambda(lam, alpha, lambda_0);
        (lam, omega(kc, l) * kc * a_loc * fo / g1)
    };
    let (((_, n_b_y), (_, n_b_z)), axis_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (n_b(i_y, l_cr_y), n_b(i_z, l_cr_z)));
    run.rows.flexural = [curve_rows, axis_rows, weld_rows.clone()].concat();
    for (id, axis, i, l_cr, len_field) in [
        ("en1999.6.3.1.fb", "y", i_y, l_cr_y, "bucklingLengthY"),
        ("en1999.6.3.1.fb.z", "z", i_z, l_cr_z, "bucklingLengthZ"),
    ] {
        let (lam, n_rd_b) = n_b(i, l_cr);
        let mut rem = run.loads(nc / n_rd_b.max(1e-18), &format!("Reduce the compression force (flexural buckling about {axis})"), &format!("Druckkraft senken (Biegeknicken um {axis})"), &[("nK", n.min(0.0))]);
        if nc > n_rd_b && n_rd_b > 0.0 && !is_inclined(section) {
            let lo = solve_length(l_cr, nc, |l| n_b(i, l).1);
            let req = lo.min(l_cr);
            if req < l_cr && n_b(i, req).1 > n_rd_b {
                rem.push(Remedy::at_most(
                    SubjectRef::new(&member.id, format!("members[id={}].{len_field}", member.id), member_label(&member.id)),
                    q_length(l_cr), q_length(req),
                    loc(&format!("Reduce the buckling length about {axis} to at most {req:.2} m."), &format!("Knicklänge um {axis} auf höchstens {} m verkürzen.", semio_s_plugin_norm_compliance::german_number(format_args!("{req:.2}")))),
                ));
            }
        }
        run.emit(&mut out, id, "6.3.1.1", (if axis == "y" { "Flexural buckling N_b,Rd,y" } else { "Flexural buckling N_b,Rd,z" }, if axis == "y" { "Biegeknicken N_b,Rd,y" } else { "Biegeknicken N_b,Rd,z" }),
            q_force(nc), q_force(n_rd_b),
            (format!("λ̄_{axis} = {lam:.4}, κ_0 = {kappa_0:.3}, α = {alpha:.2}, λ̄_0 = {lambda_0:.2}, N_b,Rd,{axis} = {:.1} kN (A_eff = {:.1} mm², L_cr = {l_cr:.2} m)", n_rd_b / 1e3, a_loc * 1e6),
             format!("λ̄_{axis} = {}, κ_0 = {}, α = {}, λ̄_0 = {}, N_b,Rd,{axis} = {} kN (A_eff = {} mm², L_cr = {} m)", semio_s_plugin_norm_compliance::german_number(format_args!("{lam:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{kappa_0:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lambda_0:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_rd_b / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", a_loc * 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{l_cr:.2}")))),
            format!("members[id={}].{len_field}", member.id), rem);
    }
    if has_haz || member.transverse_weld {
        let (n_w, axis, l_w) = if n_b_y <= n_b_z { (n_b_y, "y", l_cr_y) } else { (n_b_z, "z", l_cr_z) };
        let i_w_axis = if axis == "y" { i_y } else { i_z };
        let lam_w = part_1_1::lambda_bar(l_w, i_w_axis, a_loc, fo);
        let kappa_w = part_1_1::kappa(start, lam_w, class_a);
        let omega_w = omega(kappa_w * part_1_1::chi_from_lambda(lam_w, alpha, lambda_0), l_w);
        let rem = run.loads(nc / n_w.max(1e-18), "Reduce the compression force (welded member, HAZ)", "Druckkraft senken (geschweißtes Bauteil, WEZ)", &[("nK", n.min(0.0))]);
        run.emit(&mut out, "en1999.6.3.1.haz", "6.3.1.1", ("Welded member buckling, HAZ factors κ, ω_x", "Geschweißtes Bauteil, WEZ-Faktoren κ, ω_x"), q_force(nc), q_force(n_w),
            (format!("governing axis {axis}: κ = {kappa_w:.3} (κ_0 = {kappa_0:.3}), ω_x = {omega_w:.3}, N_b,Rd = {:.1} kN", n_w / 1e3),
             format!("maßgebende Achse {axis}: κ = {} (κ_0 = {}), ω_x = {}, N_b,Rd = {} kN", semio_s_plugin_norm_compliance::german_number(format_args!("{kappa_w:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{kappa_0:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{omega_w:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_w / 1e3)))),
            format!("members[id={}].transverseWeld", member.id), rem);
    }
    let n_cr_t = n_cr_twist(member, section, gross.a, l_cr_t);
    let lam_t = if n_cr_t.is_finite() && n_cr_t > 0.0 { (a_loc * fo / n_cr_t).sqrt() } else { 0.0 };
    let kc_t = part_1_1::kappa(start, lam_t, class_a) * part_1_1::chi_torsional(lam_t, class_a);
    let n_b_t = omega(kc_t, l_cr_t) * kc_t * a_loc * fo / g1;
    let rem = run.loads(nc / n_b_t.max(1e-18), "Reduce the compression force (torsional buckling)", "Druckkraft senken (Drillknicken)", &[("nK", n.min(0.0))]);
    run.emit(&mut out, "en1999.6.3.1.tb", "6.3.1.4", ("Torsional buckling N_b,T,Rd", "Drillknicken N_b,T,Rd"), q_force(nc), q_force(n_b_t),
        (format!("N_cr,T = {:.1} kN, λ̄_T = {lam_t:.4}, N_b,T,Rd = {:.1} kN", n_cr_t.min(1.0e12) / 1e3, n_b_t / 1e3),
         format!("N_cr,T = {} kN, λ̄_T = {}, N_b,T,Rd = {} kN", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_cr_t.min(1.0e12) / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{lam_t:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", n_b_t / 1e3)))),
        format!("members[id={}].bucklingLengthT", member.id), rem);

    let m_cr = if member.restrained_ltb { f64::INFINITY } else { part_1_1::m_cr_of(section, member.c1, l_lt) };
    let lam_lt = if m_cr.is_finite() && m_cr > 0.0 { (m_free_y * g1 / m_cr).sqrt() } else { 0.0 };
    let ((alpha_lt, lambda_0_lt, chi_lt, omega_lt), lateral_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        let (alpha_lt, lambda_0_lt) = part_1_1::ltb_curve(class);
        let chi_lt = part_1_1::chi_from_lambda(lam_lt, alpha_lt, lambda_0_lt);
        (alpha_lt, lambda_0_lt, chi_lt, omega(chi_lt, l_lt))
    });
    run.rows.lateral = [lateral_rows, weld_rows].concat();
    let m_b_rd = omega_lt * chi_lt * m_free_y;
    let mut rem = run.loads(my.abs() / m_b_rd.max(1e-18), "Reduce the strong-axis moment (lateral-torsional buckling)", "Moment um die starke Achse senken (Biegedrillknicken)", &[("mYK", my)]);
    if my.abs() > m_b_rd && !member.restrained_ltb {
        let m_b_at = |l: f64| {
            let chi = part_1_1::chi_from_lambda((m_free_y * g1 / part_1_1::m_cr_of(section, member.c1, l)).sqrt(), alpha_lt, lambda_0_lt);
            omega(chi, l) * chi * m_free_y
        };
        let lo = solve_length(l_lt, my.abs(), m_b_at);
        if lo < l_lt && m_b_at(lo) > m_b_rd {
            rem.push(Remedy::at_most(
                SubjectRef::new(&member.id, format!("members[id={}].ltbLength", member.id), member_label(&member.id)),
                q_length(l_lt), q_length(lo),
                loc("Reduce the unrestrained length L_LT.", "Gabellagerungslänge L_LT verkürzen."),
            ));
        }
    }
    run.emit(&mut out, "en1999.6.3.2.ltb", "6.3.2", ("Lateral-torsional buckling M_b,Rd", "Biegedrillknicken M_b,Rd"), q_moment(my.abs()), q_moment(m_b_rd),
        (format!("M_cr = {:.2} kNm, λ̄_LT = {lam_lt:.4}, α_LT = {alpha_lt:.2}, λ̄_0,LT = {lambda_0_lt:.2}, χ_LT = {chi_lt:.4}, M_b,Rd = {:.2} kNm; M_cr holds for a load at the shear centre, a load on the compressed flange lowers it", m_cr.min(1.0e12) / 1e3, m_b_rd / 1e3),
         format!("M_cr = {} kNm, λ̄_LT = {}, α_LT = {}, λ̄_0,LT = {}, χ_LT = {}, M_b,Rd = {} kNm; M_cr gilt für eine Last im Schubmittelpunkt, eine Last am gedrückten Gurt senkt es", semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_cr.min(1.0e12) / 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{lam_lt:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{alpha_lt:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{lambda_0_lt:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{chi_lt:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", m_b_rd / 1e3)))),
        format!("members[id={}].ltbLength", member.id), rem);

    let (n_b_y, n_b_z) = if couples(section) { (n_b_y.min(n_b_t), n_b_z.min(n_b_t)) } else { (n_b_y, n_b_z) };
    let (eta_c, gamma_c, xi_c) = part_1_1::member_interaction_exponents(class);
    let eq59 = ratio(nc, n_b_y).powf(eta_c) + ratio(my, omega_lt * m_free_y).powf(gamma_c) + ratio(mz, m_v_z).powf(xi_c);
    let eq60 = ratio(nc, n_b_z).powf(eta_c) + ratio(my, m_b_rd).powf(gamma_c) + ratio(mz, m_v_z).powf(xi_c);
    let u_int = eq59.max(eq60);
    let at = |f: f64, ratio_n: f64, m_y_rd: f64| ratio(nc * f, ratio_n).powf(eta_c) + ratio(my * f, m_y_rd).powf(gamma_c) + ratio(mz * f, m_v_z).powf(xi_c);
    let factor = load_factor(|f| at(f, n_b_y, omega_lt * m_free_y).max(at(f, n_b_z, m_b_rd)) <= 1.0);
    let rem = if u_int > 1.0 { jointly(run.loads(1.0 / factor.max(1e-6), "Reduce the combined compression and bending demand", "Druck und Biegung gemeinsam senken", &[("nK", n.min(0.0)), ("mYK", my), ("mZK", mz)])) } else { Vec::new() };
    let stations = stations_along(q_dim(u_int), q_dim(1.0), |s| {
        let f = moment_shape(member, udl, s);
        let e59 = ratio(nc, n_b_y).powf(eta_c) + ratio(my * f, omega_lt * m_free_y).powf(gamma_c) + ratio(mz * f, m_v_z).powf(xi_c);
        let e60 = ratio(nc, n_b_z).powf(eta_c) + ratio(my * f, m_b_rd).powf(gamma_c) + ratio(mz * f, m_v_z).powf(xi_c);
        (e59.max(e60), vec![q_dim(e59.max(e60))])
    });
    run.emit_stations(&mut out, "en1999.6.3.3.int", "6.3.3", ("Member interaction (6.59/6.60)", "Bauteilinteraktion (6.59/6.60)"), q_dim(u_int), q_dim(1.0),
        (format!("Eq. 6.59 = {eq59:.3}, Eq. 6.60 = {eq60:.3} with η_c = {eta_c:.2}, γ_c = {gamma_c:.2}, ξ_c = {xi_c:.2}, {}", if member.transverse_weld { format!("ω_x,LT = {omega_lt:.3} (localized transverse weld)") } else { "ω_x = 1 (no localized transverse weld)".to_owned() }),
         format!("Gl. 6.59 = {}, Gl. 6.60 = {} mit η_c = {}, γ_c = {}, ξ_c = {}; {}", semio_s_plugin_norm_compliance::german_number(format_args!("{eq59:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eq60:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{eta_c:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{gamma_c:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{xi_c:.2}")), if member.transverse_weld { format!("ω_x,LT = {} (örtliche Querschweißnaht)", semio_s_plugin_norm_compliance::german_number(format_args!("{omega_lt:.3}"))) } else { "ω_x = 1 (keine örtliche Querschweißnaht)".to_owned() })),
        path_n, rem, stations);
    out
}

fn member_sls(
    member: &AluminiumMember,
    section: &AluminiumSection,
    annex: AnnexChoice,
    params: &na_de::AnnexParams,
    alloy: &part_1_1::AlloyProps,
    kind: &str,
    gov: &GoverningEffects,
) -> Vec<CheckResult> {
    let fo = alloy.f_o_pa;
    let base = EffCtx { f_o_pa: fo, class_a: alloy.buckling_class_a, eta_web: 1.0, local: true, haz_rho: None, haz_extents: &[] };
    let (p, section_rows) = semio_s_plugin_norm_compliance::record_ndp_reads(|| part_1_1::props(section, &base));
    let factors = [gov.ndps.as_slice(), &alloy.rows.classified(), section_rows.as_slice()].concat();
    let ((act_en, act_de), (sup_en, sup_de)) = (actions_digest(&member.actions), member_support_digest(member));
    let (note_en, note_de) = member_gaps(member, section);
    let tag_en = format!(" (SLS {}, lead {}); {act_en}; {sup_en}{note_en}", gov.label(), gov.action_id);
    let tag_de = format!(" (GZG {}, führend {}); {act_de}; {sup_de}{note_de}", gov.label(), gov.action_id);
    let label = member_label(&member.id);
    let carried = weighted_actions(&member.actions, |a| { let psi = part_en1990::psi_row(a.category); match kind { "quasiPermanent" => psi.psi_2, "frequent" => psi.psi_1.max(psi.psi_2), _ => 1.0 } });
    let sigma = gov.n_ed.abs() / p.a.max(1e-18) + gov.m_y_ed.abs() / p.wy.max(1e-18) + gov.m_z_ed.abs() / p.wz.max(1e-18);
    let sigma_lim = params.stress_ratio * fo;
    let mut out = Vec::new();
    if kind == "quasiPermanent" || kind == "characteristic" {
        let k_w = match member.support { SupportCondition::SimplySupported => 5.0 / 48.0, SupportCondition::Continuous => 1.0 / 32.0, SupportCondition::Cantilever => 0.25 };
        let w = if p.iy > 0.0 { k_w * gov.m_y_ed.abs() * member.length.powi(2) / (na_de::E_PA * p.iy) } else { 0.0 };
        let ratio_lim = if member.support == SupportCondition::Cantilever { params.deflection_ratio * 0.5 } else { params.deflection_ratio };
        let w_lim = member.length / ratio_lim;
        let rem = if w > w_lim { leaf_remedies("members", &member.id, &carried, w / w_lim.max(1e-12), &label, "Reduce the loads for the deflection limit", "Lasten für die Durchbiegungsgrenze senken", &[("mYK", gov.m_y_ed)]) } else { Vec::new() };
        out.push(assumed_limit(utilization_builder(
            format!("{}.{}", if kind == "quasiPermanent" { "en1999.7.2.defl-qp" } else { "en1999.7.2.defl" }, member.id), "DIN EN 1999-1-1", clause("7.2"),
            SubjectRef::new(&member.id, format!("members[id={}].actions[id={}].mYK", member.id, gov.action_id), label.clone()),
            if kind == "quasiPermanent" { loc("SLS deflection (quasi-permanent)", "GZG Durchbiegung (quasi-ständig)") } else { loc("SLS deflection (characteristic)", "GZG Durchbiegung (charakteristisch)") },
            q_length(w), q_length(w_lim.max(1e-9)), annex, &factors,
            loc(&format!("w = {:.1} mm ≤ L/{ratio_lim:.0} = {:.1} mm, I_eff = {:.3e} m⁴{}{tag_en}", w * 1e3, w_lim * 1e3, p.iy, ASSUMED_LIMIT.0),
                &format!("w = {} mm ≤ L/{ratio_lim:.0} = {} mm, I_eff = {} m⁴{}{tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", w * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", w_lim * 1e3)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3e}", p.iy)), ASSUMED_LIMIT.1)),
            rem,
        )).build());
        if kind == "quasiPermanent" { return out; }
    }
    let (id, title) = if kind == "characteristic" { ("en1999.7.2.stress", ("SLS stress (characteristic)", "GZG Spannung (charakteristisch)")) } else { ("en1999.7.2.sls-freq", ("SLS stress (frequent)", "GZG Spannung (häufig)")) };
    let rem = if sigma > sigma_lim { leaf_remedies("members", &member.id, &carried, sigma / sigma_lim.max(1.0), &label, "Reduce the loads for the stress limit", "Lasten für die Spannungsgrenze senken", &[("nK", gov.n_ed), ("mYK", gov.m_y_ed), ("mZK", gov.m_z_ed)]) } else { Vec::new() };
    out.push(assumed_limit(utilization_builder(
        format!("{id}.{}", member.id), "DIN EN 1999-1-1", clause("7.2"),
        SubjectRef::new(&member.id, format!("members[id={}].actions[id={}].mYK", member.id, gov.action_id), label),
        loc(title.0, title.1),
        q_stress(sigma), q_stress(sigma_lim), annex, &factors,
        loc(&format!("σ = {:.1} MPa ≤ {:.2}·f_o = {:.1} MPa{}{tag_en}", sigma / 1e6, params.stress_ratio, sigma_lim / 1e6, ASSUMED_LIMIT.0),
            &format!("σ = {} MPa ≤ {}·f_o = {} MPa{}{tag_de}", semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma / 1e6)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", params.stress_ratio)), semio_s_plugin_norm_compliance::german_number(format_args!("{:.1}", sigma_lim / 1e6)), ASSUMED_LIMIT.1)),
        rem,
    )).build());
    out
}

/// 📊 The design resistances of a member for one combination, shared with viewers so they never re-derive them.
#[derive(Clone, Debug, PartialEq)]
pub struct MemberResistances {
    pub class: SectionClass,
    pub eta: f64,
    pub n_t_rd: f64,
    pub n_c_rd: f64,
    pub m_y_rd: f64,
    pub m_z_rd: f64,
    pub v_rd: f64,
    pub n_b_rd_y: f64,
    pub n_b_rd_z: f64,
    pub m_b_rd: f64,
}

/// 📊 Resistances of `member` under the stress state of `gov` (the stress gradient η and the class depend on it); `None` for an unknown alloy.
pub fn member_resistances(member: &AluminiumMember, section: &AluminiumSection, material: &semio_s_artifact_norm_en1999_model::AluminiumMaterial, annex: AnnexChoice, gov: &GoverningEffects, haz_extents: &[(String, f64)]) -> Option<MemberResistances> {
    let params = na_de::AnnexParams::for_choice(annex);
    let alloy = part_1_1::resolve_alloy_for_section(&material.designation, material.product_form, section)?;
    let (fo, fu, g1, g2) = (alloy.f_o_pa, alloy.f_u_pa, params.gamma_m1, params.gamma_m2);
    let class_a = alloy.buckling_class_a;
    let [(i_y, l_cr_y), (i_z, l_cr_z)] = flexure(member, section);
    let gross = part_1_1::props(section, &EffCtx::gross(fo, class_a));
    let eta = web_gradient(section, &gross, gov);
    let class = part_1_1::section_class(section, fo, class_a, eta);
    let base = EffCtx { f_o_pa: fo, class_a, eta_web: eta, local: true, haz_rho: None, haz_extents };
    let loc_p = part_1_1::props(section, &base);
    let ((eff_o, haz_o, haz_u), _) = semio_s_plugin_norm_compliance::record_ndp_reads(|| {
        (
            part_1_1::props(section, &EffCtx { haz_rho: Some(alloy.rho_o_haz), ..base }),
            part_1_1::props(section, &EffCtx { local: false, haz_rho: Some(alloy.rho_o_haz), ..base }),
            part_1_1::props(section, &EffCtx { local: false, haz_rho: Some(alloy.rho_u_haz), ..base }),
        )
    });
    let has_haz = section.elements.iter().any(|e| e.welded);
    let n_t_rd = (haz_o.a * fo / g1).min((if has_haz { haz_u.a } else { part_1_1::net_section_factor() * gross.a }) * fu / g2);
    let (wpl_y, wpl_z) = part_1_1::plastic_moduli(section);
    let (gb, gl) = governing_plate(section, fo, class_a, eta);
    let al_y = if has_haz { 1.0 } else { part_1_1::shape_factor(class, wpl_y, gross.wy, gb, gl) };
    let al_z = if has_haz { 1.0 } else { part_1_1::shape_factor(class, wpl_z, gross.wz, gb, gl) };
    let w_y = if has_haz { eff_o.wy } else if class == SectionClass::Class4 { loc_p.wy } else { gross.wy };
    let w_z = if has_haz { eff_o.wz } else if class == SectionClass::Class4 { loc_p.wz } else { gross.wz };
    let m_free_y = al_y * w_y * fo / g1;
    let [n_t_rd, n_c_rd, m_y_rd, m_z_rd] = beside_a_weld([n_t_rd, eff_o.a * fo / g1, m_free_y, al_z * w_z * fo / g1], &loc_p, local_weld(member, &alloy, &params), fo / g1);
    let a_loc = loc_p.a;
    let start = kappa_start(section, eff_o.a, a_loc);
    let (alpha, l0) = part_1_1::buckling_curve(class_a);
    let omega = |kc: f64, l: f64| if member.transverse_weld { part_1_1::omega_x(kc, alloy.rho_o_haz, member.transverse_weld_offset, l) } else { 1.0 };
    let nb = |i: f64, l: f64| { let lam = part_1_1::lambda_bar(l, i, a_loc, fo); let kc = part_1_1::kappa(start, lam, class_a) * part_1_1::chi_from_lambda(lam, alpha, l0); omega(kc, l) * kc * a_loc * fo / g1 };
    let l_lt = buckling_length(member, BucklingMode::Lateral);
    let m_cr = if member.restrained_ltb { f64::INFINITY } else { part_1_1::m_cr_of(section, member.c1, l_lt) };
    let lam_lt = if m_cr.is_finite() && m_cr > 0.0 { (m_free_y * g1 / m_cr).sqrt() } else { 0.0 };
    let (a_lt, l0_lt) = part_1_1::ltb_curve(class);
    let chi_lt = part_1_1::chi_from_lambda(lam_lt, a_lt, l0_lt);
    Some(MemberResistances {
        class,
        eta,
        n_t_rd,
        n_c_rd,
        m_y_rd,
        m_z_rd,
        v_rd: haz_o.a_v.min(gross.a_v * if member.transverse_weld { alloy.rho_o_haz } else { 1.0 }) * fo / (3.0f64.sqrt() * g1),
        n_b_rd_y: nb(i_y, l_cr_y),
        n_b_rd_z: nb(i_z, l_cr_z),
        m_b_rd: omega(chi_lt, l_lt) * chi_lt * m_free_y,
    })
}

/// 📋️ Evaluate one member against EN 1999-1-1 cross-section, stability, plated-web and serviceability clauses; every combination is evaluated and the worst utilization per check is kept. `web_rows` are the transverse stiffeners `(id, position)` of the member (see `web_stiffener::rows_of`; the web panels between them and the supports drive 6.7.4 and 6.7.5, none = unstiffened web), `haz_extents` are the per-element b_haz overrides of the member's weld runs ([`weld_run_checks::haz_overrides`]), empty for the §6.1.6.3 table.
pub fn check_member(
    member: &AluminiumMember,
    section: &AluminiumSection,
    material: &semio_s_artifact_norm_en1999_model::AluminiumMaterial,
    annex: AnnexChoice,
    reliability_class: semio_s_plugin_norm_compliance::ReliabilityClass,
    haz_extents: &[(String, f64)],
    web_rows: &[(String, f64)],
) -> Vec<CheckResult> {
    let params = na_de::AnnexParams::for_choice(annex);
    let Some(alloy) = part_1_1::resolve_alloy_for_section(&material.designation, material.product_form, section) else {
        return vec![alloy_fail(format!("en1999.3.2.alloy.{}", member.id), "DIN EN 1999-1-1", &member.id, material, annex)];
    };
    let mut sets: Vec<Vec<CheckResult>> = part_en1990::uls_combinations(member, &params, reliability_class)
        .iter()
        .map(|g| member_uls(member, section, material, annex, &params, &alloy, g, haz_extents, web_rows))
        .collect();
    for kind in ["quasiPermanent", "characteristic", "frequent"] {
        for g in part_en1990::sls_combinations(member, kind) {
            sets.push(member_sls(member, section, annex, &params, &alloy, kind, &g));
        }
    }
    worst_by_id(sets)
}
//#endregion 🔖️ComplianceHelpers
