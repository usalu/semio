//! 🧩️ Stand-ins of the EN 1993 checks: a field that is zero or empty although the check computes with another value, or a choice that has no rule of its own.
//! [`apply`] names every such field in the check that rests on it and says what counted instead. A favourable or unsourced stand-in keeps the check open; a cautious one is only named; a failure stays a failure. See [EN 1993](https://eurocodes.jrc.ec.europa.eu/).

use super::{clauses, fire_steel, forgotten_entries, loc, part_1_1};
use semio_s_artifact_norm_en1993_model::{En1993Snapshot, FabricationToleranceClass, FireExposure, FrameAction, FrameActionKind, JointCategory, JointKind, JointRowType, MemberForceBasis, SectionKind, StainlessForming, SteelJoint, SteelMember};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, Quantity, QuantityKind, Remedy, SubjectRef};

/// 🧩️ One field without a value and what the check computes with instead; `favourable` when the check could hold only because of it.
#[derive(Clone, Debug)]
pub struct StandIn {
    path: String,
    row: String,
    name: (&'static str, &'static str),
    used: (String, String),
    favourable: bool,
    chosen: bool,
    withheld: bool,
}

impl StandIn {
    pub fn new(collection: &str, row: &str, leaf: &'static str, name: (&'static str, &'static str), used: (&str, &str)) -> Self {
        Self { path: format!("{collection}[id={row}].{leaf}"), row: row.to_owned(), name, used: (used.0.to_owned(), used.1.to_owned()), favourable: true, chosen: false, withheld: false }
    }

    /// 🛡️ The same stand-in where it lies on the safe side or does not enter the verdict.
    pub fn cautious(self) -> Self {
        Self { favourable: false, ..self }
    }

    /// 🕳️ The same entry where no number is shown without it, because every number would count as safe.
    pub fn withholding(self) -> Self {
        Self { withheld: true, ..self }
    }

    /// 🎛️ The same entry for a field whose chosen value follows the rule of another choice.
    pub fn choice(self) -> Self {
        Self { chosen: true, ..self }
    }
}

/// 📝️ Names the stand-ins in the explanation of `check`, asks for the favourable ones and leaves a check that holds only with them open.
pub fn disclose(check: &mut CheckResult, stand_ins: &[StandIn]) {
    if stand_ins.is_empty() || check.status == CheckStatus::NotApplicable {
        return;
    }
    let list = |german: bool, chosen: bool| stand_ins.iter().filter(|s| s.chosen == chosen).map(|s| if german { format!("{}: {}", s.name.1, s.used.1) } else { format!("{}: {}", s.name.0, s.used.0) }).collect::<Vec<_>>().join("; ");
    for (chosen, en, de) in [(false, "Zero, empty or not usable, so the program's own assumption without a source counts", "Null, leer oder nicht verwendbar, daher gilt die eigene Annahme des Programms ohne Quelle"), (true, "This choice has no rule of its own in the program", "Diese Auswahl hat im Programm keine eigene Regel")] {
        if stand_ins.iter().any(|s| s.chosen == chosen) {
            check.explanation = loc(&format!("{} {en}: {}.", check.explanation.en, list(false, chosen)), &format!("{} {de}: {}.", check.explanation.de, list(true, chosen)));
        }
    }
    let favourable = stand_ins.iter().filter(|s| s.favourable);
    if favourable.clone().next().is_some() && matches!(check.status, CheckStatus::Pass | CheckStatus::Warning) {
        check.status = CheckStatus::UnverifiedBasis;
    }
    check.remedies.extend(favourable.map(|s| {
        let action = if s.chosen { loc(&format!("Verify separately what this choice changes: {}.", s.name.0), &format!("Gesondert nachweisen, was diese Auswahl ändert: {}.", s.name.1)) } else { loc(&format!("Enter a valid value for the {}.", s.name.0), &format!("Gültigen Wert eingeben für: {}.", s.name.1)) };
        Remedy::advisory(SubjectRef::new(&s.row, s.path.clone(), loc(s.name.0, s.name.1)), action)
    }));
}

/// 🕳️ Takes the numbers off a check that needs an entry nobody made, names that entry and asks for it; a failure is left alone, because it already fails with the most favourable value.
fn withhold(check: &mut CheckResult, missing: &[StandIn]) {
    let none = Quantity::new(QuantityKind::Dimensionless, 0.0);
    (check.computed, check.limit, check.utilization) = (none.clone(), none, 0.0);
    check.stations.clear();
    check.station_field.clear();
    check.status = CheckStatus::UnverifiedBasis;
    let list = |german: bool| missing.iter().map(|s| if german { s.name.1 } else { s.name.0 }).collect::<Vec<_>>().join(", ");
    check.explanation = loc(&format!("Not calculated, because this is not entered: {}. Without it the member would count as safe against instability.", list(false)), &format!("Nicht berechnet, weil nicht eingegeben: {}. Ohne diese Angabe würde der Stab als sicher gegen Instabilität gelten.", list(true)));
    check.remedies = missing.iter().map(|s| Remedy::advisory(SubjectRef::new(&s.row, s.path.clone(), loc(s.name.0, s.name.1)), loc(&format!("Enter a valid value for the {}.", s.name.0), &format!("Gültigen Wert eingeben für: {}.", s.name.1)))).collect();
    *check = check.clone().citing(&[]);
}

/// 🪞️ Opens every check of `report` from index `from` on that holds although it fails in `twin`, the same checks with the cautious value.
pub fn compare(report: &mut CheckReport, from: usize, twin: &[CheckResult], stand_in: &StandIn) {
    for check in report.checks.iter_mut().skip(from).filter(|check| holds(check)) {
        if twin.iter().any(|t| t.id == check.id && !(t.utilization <= 1.0)) {
            disclose(check, std::slice::from_ref(stand_in));
        }
    }
}

/// ⚖️ Whether the computed value of a check stays within its limit.
pub fn holds(check: &CheckResult) -> bool {
    matches!(check.status, CheckStatus::Pass | CheckStatus::Warning | CheckStatus::UnverifiedBasis) && check.utilization <= 1.0
}

/// 🧩️ Discloses the stand-ins of every check of `report` from index `from` on.
pub fn apply(report: &mut CheckReport, from: usize, document: &En1993Snapshot) {
    for check in report.checks.iter_mut().skip(from) {
        let found = stand_ins(document, &check.id, &check.subject.entity_id);
        let (missing, others): (Vec<StandIn>, Vec<StandIn>) = found.into_iter().partition(|s| s.withheld && !matches!(check.status, CheckStatus::Fail | CheckStatus::NotApplicable));
        if !missing.is_empty() {
            withhold(check, &missing);
        }
        disclose(check, &others);
        let fire = check.id.strip_prefix("en1993.").and_then(|id| entity_of(id, &["1-2.prot.", "1-2.theta.", "1-2.nfi.", "1-2.4.2.3.ltb.", "1-2.4.2.3.int.", "1-4.fire."])).and_then(|key| document.fire_exposures.iter().find(|f| f.id == key));
        if let Some((least, entered)) = fire.filter(|_| holds(check)).and_then(|f| super::low_section_factor(document, f)) {
            *check = forgotten_entries::held_open(check.clone(), &format!("the entered section factor of {entered:.0} 1/m is below {least:.0} 1/m, the least one of this section with fire on three sides; the steel would heat up faster"), &format!("der eingegebene Profilfaktor von {entered:.0} 1/m liegt unter {least:.0} 1/m, dem kleinsten dieses Querschnitts bei dreiseitigem Brand; der Stahl würde sich schneller erwärmen"));
        }
        if let Some(phi) = fire.filter(|_| holds(check)).and_then(|f| super::heavy_protection(document, f)) {
            let ratio = semio_s_plugin_norm_compliance::german_number(format_args!("{phi:.1}"));
            *check = forgotten_entries::held_open(check.clone(), &format!("the protection stores φ={phi:.1} times the heat of the steel; above {limit:.0} the increments of 4.2.5.2 give a steel temperature that is too low (own comparison with heat conduction)", limit = super::part_1_2::HEAVY_PROTECTION), &format!("die Bekleidung speichert das φ={ratio}-fache der Wärme des Stahls; über {limit:.0} liefert die Schrittformel nach 4.2.5.2 eine zu niedrige Stahltemperatur (eigener Vergleich mit Wärmeleitung)", limit = super::part_1_2::HEAVY_PROTECTION));
        }
    }
}

/// 📐️ The end moment ratio ψ = 0, which holds only where one end carries no moment.
pub fn moment_ratio(member: &str) -> StandIn {
    StandIn::new("members", member, "endMomentRatioPsi", ("end moment ratio ψ", "Randmomentenverhältnis ψ"), ("ψ = 0, one end without a moment; with ψ = 1 the check does not hold", "ψ = 0, ein Ende ohne Moment; mit ψ = 1 ist der Nachweis nicht erfüllt"))
}

/// 🏋️ The height of the load above the shear centre.
pub fn load_height(restraint: &str) -> StandIn {
    StandIn::new("restraints", restraint, "loadHeight", ("height z_g of the load above the shear centre", "Höhe z_g der Last über dem Schubmittelpunkt"), ("z_g = 0, load at the shear centre; with the load on the top flange the check does not hold", "z_g = 0, Last im Schubmittelpunkt; mit der Last am Oberflansch ist der Nachweis nicht erfüllt"))
}

/// ❄️ The stress ratio ψ = 0 of a cold-formed plate.
pub fn stress_ratio(member: &str) -> StandIn {
    StandIn::new("coldFormedMembers", member, "psi", ("stress ratio ψ of the plate", "Spannungsverhältnis ψ der Platte"), ("ψ = 0, no stress at one edge; with ψ = 1 the check does not hold", "ψ = 0, ein Rand ohne Spannung; mit ψ = 1 ist der Nachweis nicht erfüllt"))
}

/// 🌡️ The temperature shifts of a member that are zero in the sum T_Ed; the radiation loss always lowers T_Ed, the others can be zero and are only named.
pub fn temperature_shifts(member: &semio_s_artifact_norm_en1993_model::SteelMember) -> Vec<StandIn> {
    [
        ("radiationShift", member.radiation_shift, ("radiation loss ΔT_r", "Strahlungsverlust ΔT_r")),
        ("stressShift", member.stress_shift, ("shift ΔT_σ for stress and imperfection", "Verschiebung ΔT_σ für Spannung und Imperfektion")),
        ("marginShift", member.margin_shift, ("safety margin ΔT_R", "Sicherheitszuschlag ΔT_R")),
        ("strainRateShift", member.strain_rate_shift, ("strain rate shift ΔT_ε̇", "Verschiebung ΔT_ε̇ für die Dehnrate")),
    ]
    .into_iter()
    .filter(|(_, value, _)| *value == 0.0)
    .map(|(leaf, _, name)| {
        let shift = StandIn::new("members", &member.id, leaf, name, ("0 K in T_Ed; the thickness is not shown for −50 °C", "0 K in T_Ed; für −50 °C ist die Dicke nicht nachgewiesen"));
        if leaf == "radiationShift" { shift } else { shift.cautious() }
    })
    .collect()
}

fn entity_of<'i>(id: &'i str, families: &[&str]) -> Option<&'i str> {
    families.iter().find_map(|family| id.strip_prefix(family))
}

const BOLT_CHECKS: &[&str] = &["1-8.3.6.shear.", "1-8.3.6.bearing.", "1-8.3.6.tension.", "1-8.3.6.interaction.", "1-8.3.9.slip.", "1-8.6.2.base."];
const STRESS_AREA_CHECKS: &[&str] = &["1-8.3.6.shear.", "1-8.3.6.tension.", "1-8.3.6.interaction.", "1-8.3.9.slip."];
const COMPONENT_CHECKS: &[&str] = &["1-8.6.3.mj.", "1-8.5.2.sj.", "1-8.6.2.comp."];
const FRAME_CHECKS: &[&str] = &["1-1.5.2.frame.", "1-1.5.2.second-order.", "1-1.5.2.member.", "5.2.alpha-cr-eigen-"];
const CLASS: (&str, &str) = ("bolt class", "Schraubenfestigkeitsklasse");
const CLASS_8_8: (&str, &str) = ("not a class of Table 3.1, strength of class 8.8", "keine Klasse der Tabelle 3.1, Festigkeit der Klasse 8.8");

/// 🔩️ A bolt diameter (m) without a tabulated stress area.
fn odd_bolt_size(collection: &str, row: &str, diameter: f64) -> Option<StandIn> {
    (diameter > 0.0 && !clauses::joints::known_bolt_size(diameter * 1e3)).then(|| StandIn::new(collection, row, "boltDiameter", ("bolt diameter d", "Schraubendurchmesser d"), ("not a standard size, stress area from an assumed thread pitch of 0.15 d", "keine genormte Größe, Spannungsquerschnitt aus einer angenommenen Gewindesteigung von 0,15 d")))
}

/// 🧩️ The stand-ins the check `id` of the row `entity` rests on; the strength checks of a member carry their combination in the id, so the member comes from `entity`.
pub fn stand_ins(document: &En1993Snapshot, id: &str, entity: &str) -> Vec<StandIn> {
    let Some(id) = id.strip_prefix("en1993.") else { return Vec::new() };
    let mut out = Vec::new();
    fatigue_and_fire(document, id, &mut out);
    joints(document, id, &mut out);
    connections(document, id, &mut out);
    thin_walled(document, id, &mut out);
    structures(document, id, &mut out);
    frame(document, id, entity, &mut out);
    lengths(document, id, entity, &mut out);
    out
}

/// 🔥️ The kind of a stainless member in the general fire checks, which know the reduction factors and the critical temperature of carbon steel only.
fn carbon_factors(document: &En1993Snapshot, fire: &FireExposure) -> StandIn {
    let material = document.members.iter().find(|m| m.id == fire.member_id).map_or("", |m| m.material_id.as_str());
    StandIn::new("materials", material, "kind", ("kind of steel", "Stahlart"), ("critical temperature and reduction factors of carbon steel; see the check of stainless steel in fire", "kritische Temperatur und Abminderungsfaktoren von Baustahl; siehe den Nachweis nichtrostenden Stahls im Brandfall")).choice()
}

fn fatigue_and_fire(document: &En1993Snapshot, id: &str, out: &mut Vec<StandIn>) {
    if let Some(s) = entity_of(id, &["1-9.5.range."]).and_then(|k| document.fatigue_stresses.iter().find(|s| s.id == k)) {
        let add = |leaf, name, used| StandIn::new("fatigueStresses", &s.id, leaf, name, used);
        if s.thickness <= 0.0 {
            out.push(add("thickness", ("plate thickness at the detail", "Blechdicke am Kerbdetail"), ("no size effect, k_s = 1.0", "kein Größeneinfluss, k_s = 1,0")));
        }
        if s.concentration <= 0.0 {
            out.push(add("concentration", ("stress concentration factor", "Spannungskonzentrationsfaktor"), ("no stress concentration, k_f = 1.0", "keine Spannungskonzentration, k_f = 1,0")));
        }
        let member = document.fatigue_details.iter().find(|d| d.id == s.detail_id).map(|d| d.member_id.as_str());
        let actions = || document.member_actions.iter().filter(|a| Some(a.member_id.as_str()) == member && (a.load_case_id == s.max_case_id || a.load_case_id == s.min_case_id));
        if s.fibre_y == 0.0 && s.fibre_z != 0.0 && actions().any(|a| a.action.mz != 0.0) {
            out.push(add("fibreY", ("fibre distance y", "Faserabstand y"), ("y = 0, the moment M_z gives no stress at the detail", "y = 0, das Moment M_z erzeugt am Kerbdetail keine Spannung")));
        }
        if s.fibre_z == 0.0 && s.fibre_y != 0.0 && actions().any(|a| a.action.my != 0.0) {
            out.push(add("fibreZ", ("fibre distance z", "Faserabstand z"), ("z = 0, the moment M_y gives no stress at the detail", "z = 0, das Moment M_y erzeugt am Kerbdetail keine Spannung")));
        }
    }
    if let Some(f) = entity_of(id, &["1-2.prot.", "1-2.theta."]).and_then(|k| document.fire_exposures.iter().find(|f| f.id == k)) {
        let steel = document.members.iter().find(|m| m.id == f.member_id).is_some_and(|m| document.materials.iter().any(|x| x.id == m.material_id));
        if fire_steel(document, f) == clauses::fatigue_fire::HeatedSteel::Stainless {
            out.push(carbon_factors(document, f));
        }
        if !steel {
            out.push(StandIn::new("fireExposures", &f.id, "memberId", ("member with its material", "Bauteil mit seinem Werkstoff"), ("f_y = 355 N/mm²", "f_y = 355 N/mm²")));
        }
    }
    if let Some(f) = entity_of(id, &["1-2.nfi.", "1-2.4.2.3.ltb.", "1-2.4.2.3.int."]).and_then(|k| document.fire_exposures.iter().find(|f| f.id == k)).filter(|f| fire_steel(document, f) == clauses::fatigue_fire::HeatedSteel::Stainless) {
        out.push(carbon_factors(document, f));
    }
    if let Some(m) = entity_of(id, &["1-4.ss."]).and_then(|k| document.members.iter().find(|m| m.id == k)).filter(|m| m.stainless_forming == StainlessForming::Unset) {
        out.push(StandIn::new("members", &m.id, "stainlessForming", ("forming of the stainless section", "Herstellung des nichtrostenden Querschnitts"), ("no buckling and interaction check by EN 1993-1-4, 5.4 and 5.5", "kein Knick- und Interaktionsnachweis nach EN 1993-1-4, 5.4 und 5.5")));
    }
    if let Some(material) = entity_of(id, &["1-4.5.5."]).and_then(|k| document.members.iter().find(|m| m.id == k)).and_then(|m| document.materials.iter().find(|x| x.id == m.material_id)) {
        if material.ramberg_osgood_n <= 0.0 && clauses::cold_stainless::StainlessGradeId::from_name(&material.grade).is_none() {
            out.push(StandIn::new("materials", &material.id, "rambergOsgoodN", ("Ramberg-Osgood exponent n", "Ramberg-Osgood-Exponent n"), ("n = 7, only for the deflection factor", "n = 7, nur für den Durchbiegungsfaktor")).cautious());
        }
    }
}

/// 🔩️ An inner row that is not the first below the flange: its effective length is taken like that of the first one.
fn inner_row(row: &str) -> StandIn {
    StandIn::new("jointRows", row, "rowType", ("type of the bolt row", "Art der Schraubenreihe"), ("effective length α m of the first row below the flange; the expression of Table 6.6 for other inner rows is not confirmed", "wirksame Länge α m der ersten Reihe unter dem Flansch; der Ausdruck der Tabelle 6.6 für weitere innere Reihen ist nicht bestätigt")).choice()
}

fn component_rows(document: &En1993Snapshot, j: &SteelJoint, id: &str, out: &mut Vec<StandIn>) {
    let mut explicit = false;
    for r in document.joint_rows.iter().filter(|r| r.joint_id == j.id && r.bolts > 0 && r.lever > 0.0) {
        explicit = true;
        if !clauses::joints::known_bolt_class(&r.bolt_class) {
            out.push(StandIn::new("jointRows", &r.id, "boltClass", CLASS, CLASS_8_8));
        }
        if r.row_type == JointRowType::Inner {
            out.push(inner_row(&r.id));
        }
        if id.starts_with("1-8.6.3.mj.") && r.row_type == JointRowType::Inner && r.group_with_previous == 0 {
            out.push(StandIn::new("jointRows", &r.id, "groupWithPrevious", ("group effect with the previous row", "Gruppenwirkung mit der vorigen Reihe"), ("the row acts alone", "die Reihe wirkt allein")));
        }
    }
    if !explicit && id.starts_with("1-8.6.3.mj.") && j.bolt_rows > 2 {
        out.push(StandIn::new("joints", &j.id, "boltRows", ("single bolt rows", "einzelne Schraubenreihen"), ("the rows below the flange act without a group effect", "die Reihen unter dem Flansch wirken ohne Gruppenwirkung")));
    }
    if !explicit && !clauses::joints::known_bolt_class(&j.bolt_class) {
        out.push(StandIn::new("joints", &j.id, "boltClass", CLASS, CLASS_8_8));
    }
    if !id.starts_with("1-8.5.2.sj.") && j.column_web_stress == 0.0 {
        out.push(StandIn::new("joints", &j.id, "columnWebStress", ("longitudinal stress in the column web σ_com,Ed", "Längsspannung im Stützensteg σ_com,Ed"), ("no stress, k_wc = 1.0", "keine Spannung, k_wc = 1,0")));
    }
}

fn joints(document: &En1993Snapshot, id: &str, out: &mut Vec<StandIn>) {
    let joint = |families: &[&str]| entity_of(id, families).and_then(|k| document.joints.iter().find(|j| j.id == k));
    if let Some(j) = joint(BOLT_CHECKS).filter(|j| !clauses::joints::known_bolt_class(&j.bolt_class)) {
        out.push(StandIn::new("joints", &j.id, "boltClass", CLASS, CLASS_8_8));
    }
    out.extend(joint(STRESS_AREA_CHECKS).and_then(|j| odd_bolt_size("joints", &j.id, j.bolt_diameter)));
    if let Some(j) = joint(&["1-8.3.9.slip."]) {
        if j.category == JointCategory::B {
            out.push(StandIn::new("joints", &j.id, "category", ("connection category", "Anschlusskategorie"), ("category B is checked against slip at the ultimate limit state like category C, on the safe side", "Kategorie B wird wie Kategorie C im Grenzzustand der Tragfähigkeit gegen Gleiten nachgewiesen, auf der sicheren Seite")).cautious().choice());
        }
        let add = |leaf, name, used| StandIn::new("joints", &j.id, leaf, name, used).cautious();
        if j.friction_mu <= 0.0 {
            out.push(add("frictionMu", ("friction coefficient μ", "Reibungszahl μ"), ("μ = 0.1, on the safe side", "μ = 0,1, auf der sicheren Seite")));
        }
        if j.slip_factor_ks <= 0.0 {
            out.push(add("slipFactorKs", ("slip factor k_s", "Gleitfaktor k_s"), ("k_s = 0.1, on the safe side", "k_s = 0,1, auf der sicheren Seite")));
        }
        if j.friction_surfaces == 0 {
            out.push(add("frictionSurfaces", ("number of friction surfaces n", "Anzahl der Reibflächen n"), ("n = 1, on the safe side", "n = 1, auf der sicheren Seite")));
        }
    }
    if let Some(j) = joint(&["1-8.3.10.block.", "1-8.4.11.beff."]) {
        if j.plate_fy <= 0.0 {
            out.push(StandIn::new("joints", &j.id, "plateFy", ("yield strength of the plate", "Streckgrenze des Blechs"), ("yield strength of the connected member", "Streckgrenze des angeschlossenen Bauteils")));
        }
        if j.column_fy <= 0.0 && id.starts_with("1-8.4.11.") {
            out.push(StandIn::new("joints", &j.id, "columnFy", ("yield strength of the column", "Streckgrenze der Stütze"), ("yield strength of the connected member", "Streckgrenze des angeschlossenen Bauteils")));
        }
    }
    if let Some(j) = joint(&["1-8.4.5.simplified.", "1-8.4.5.directional."]).filter(|j| !clauses::joints::known_weld_grade(&j.weld_grade)) {
        out.push(StandIn::new("joints", &j.id, "weldGrade", ("steel grade of the welded part", "Stahlgüte des geschweißten Teils"), ("not a grade of Table 4.1, β_w of S460, on the safe side", "keine Güte der Tabelle 4.1, β_w von S460, auf der sicheren Seite")).cautious());
    }
    if let Some(j) = joint(COMPONENT_CHECKS).filter(|j| j.kind == JointKind::EndPlate) {
        component_rows(document, j, id, out);
    }
    if let Some(r) = entity_of(id, &["1-8.6.2.row."]).and_then(|k| document.joint_rows.iter().find(|r| r.id == k)) {
        if r.row_type == JointRowType::Inner {
            out.push(inner_row(&r.id));
        }
        if !clauses::joints::known_bolt_class(&r.bolt_class) {
            out.push(StandIn::new("jointRows", &r.id, "boltClass", CLASS, CLASS_8_8));
        }
    }
    let block = || entity_of(id, &["1-8.6.2.mjrd."]).and_then(|k| document.foundation_blocks.iter().find(|b| b.id == k)).and_then(|b| document.joints.iter().find(|j| j.id == b.joint_id));
    if let Some(j) = joint(&["1-8.6.2.base."]).or_else(block).filter(|j| j.base_moment != 0.0 && j.base_normal_force == 0.0) {
        out.push(StandIn::new("joints", &j.id, "baseNormalForce", ("normal force N_Ed of the column base", "Normalkraft N_Ed des Stützenfußes"), ("N_Ed = 0 beside the base moment", "N_Ed = 0 neben dem Fußmoment")));
    }
}

fn connections(document: &En1993Snapshot, id: &str, out: &mut Vec<StandIn>) {
    if let Some(p) = entity_of(id, &["1-8.3.6.plate.", "1-8.3.12.ic.", "1-8.3.10.plateblock.", "1-8.4.5.plateweld."]).and_then(|k| document.joint_plates.iter().find(|p| p.id == k)) {
        if (id.starts_with("1-8.3.6.") || id.starts_with("1-8.3.12.")) && !clauses::joints::known_bolt_class(&p.bolt_class) {
            out.push(StandIn::new("jointPlates", &p.id, "boltClass", CLASS, CLASS_8_8));
        }
        if id.starts_with("1-8.3.6.") || id.starts_with("1-8.3.12.") {
            out.extend(odd_bolt_size("jointPlates", &p.id, p.bolt_diameter));
        }
        if p.role != "flangeCover" && p.eccentricity == 0.0 {
            out.push(StandIn::new("jointPlates", &p.id, "eccentricity", ("eccentricity z of the bolt line", "Ausmitte z der Schraubenlinie"), ("z = 0, no moment on the group", "z = 0, kein Moment auf die Gruppe")));
        }
    }
    if let Some(b) = entity_of(id, &["1-8.6.2.anchort.", "1-8.6.2.anchorv.", "1-8.6.2.tbend.", "1-8.6.2.mjrd."]).and_then(|k| document.foundation_blocks.iter().find(|b| b.id == k)).filter(|b| !clauses::joints::known_bolt_class(&b.anchor_class)) {
        out.push(StandIn::new("foundationBlocks", &b.id, "anchorClass", ("anchor class", "Festigkeitsklasse der Anker"), CLASS_8_8));
    }
    if let Some(g) = entity_of(id, &["1-8.4.5.group."]).and_then(|k| document.weld_groups.iter().find(|g| g.id == k)).filter(|g| g.eccentricity == 0.0) {
        out.push(StandIn::new("weldGroups", &g.id, "eccentricity", ("eccentricity e of the force", "Ausmitte e der Kraft"), ("e = 0, no torsion in the weld group", "e = 0, keine Torsion in der Nahtgruppe")));
    }
    if let Some(j) = entity_of(id, &["1-8.7.4.gap."]).and_then(|k| document.hollow_joints.iter().find(|j| j.id == k)).filter(|j| j.chord_stress == 0.0) {
        out.push(StandIn::new("hollowJoints", &j.id, "chordStress", ("chord stress σ_0,Ed", "Gurtspannung σ_0,Ed"), ("no stress in the chord, k_n not reduced", "keine Spannung im Gurt, k_n nicht abgemindert")));
    }
    if let Some(f) = entity_of(id, &["1-3.8.3.shear.", "1-3.8.3.interaction."]).and_then(|k| document.fastened_joints.iter().find(|f| f.id == k)).filter(|f| f.shear_resistance <= 0.0) {
        out.push(StandIn::new("fastenedJoints", &f.id, "shearResistance", ("shear resistance F_v,Rd of the fastener", "Abschertragfähigkeit F_v,Rd des Verbindungsmittels"), ("only the bearing of the sheets", "nur die Lochleibung der Bleche")));
    }
    if let Some(c) = entity_of(id, &["1-8.3.13.pin."]).and_then(|k| document.tension_components.iter().find(|c| c.id == k)).filter(|c| c.pin_gap == 0.0) {
        out.push(StandIn::new("tensionComponents", &c.id, "pinGap", ("gap c between the plates at the pin", "Spalt c zwischen den Blechen am Bolzen"), ("no gap, the smallest pin moment", "kein Spalt, kleinstes Bolzenmoment")));
    }
    if let Some(c) = entity_of(id, &["1-11.6.2.cable."]).and_then(|k| document.tension_components.iter().find(|c| c.id == k)) {
        let add = |leaf, name, used| StandIn::new("tensionComponents", &c.id, leaf, name, used).cautious();
        if c.cable_horizontal_force <= 0.0 {
            out.push(add("cableHorizontalForce", ("horizontal cable force H", "Horizontalkraft H des Seils"), ("sag not determined; it does not enter the resistance", "Durchhang nicht ermittelt; er geht nicht in die Tragfähigkeit ein")));
        }
        if c.cable_stress <= 0.0 {
            out.push(add("cableStress", ("cable stress σ", "Seilspannung σ"), ("E_eff = E; it does not enter the resistance", "E_eff = E; sie geht nicht in die Tragfähigkeit ein")));
        }
    }
}

fn thin_walled(document: &En1993Snapshot, id: &str, out: &mut Vec<StandIn>) {
    if let Some(s) = entity_of(id, &["4-1.5.2.nx."]).and_then(|k| document.silo_shells.iter().find(|s| s.id == k)) {
        if s.fabrication_class == FabricationToleranceClass::Unset {
            out.push(StandIn::new("siloShells", &s.id, "fabricationClass", ("fabrication tolerance quality class", "Herstelltoleranz-Qualitätsklasse"), ("yield strength without shell buckling", "Streckgrenze ohne Schalenbeulen")));
        } else {
            if s.length <= 0.0 {
                out.push(StandIn::new("siloShells", &s.id, "length", ("length of the shell segment", "Länge des Schalenschusses"), ("depth of the stored solid", "Tiefe des Schüttguts")));
            }
            if s.boundary_factor_axial <= 0.0 {
                out.push(StandIn::new("siloShells", &s.id, "boundaryFactorAxial", ("boundary factor C_xb", "Randbedingungsbeiwert C_xb"), ("C_xb = 0 in the elastic critical stress", "C_xb = 0 in der idealen Beulspannung")));
            }
        }
    }
    if let Some(s) = entity_of(id, &["1-6.D.ext."]).and_then(|k| document.silo_shells.iter().find(|s| s.id == k)) {
        if s.boundary_factor_hoop <= 0.0 {
            out.push(StandIn::new("siloShells", &s.id, "boundaryFactorHoop", ("boundary factor C_θ", "Randbedingungsbeiwert C_θ"), ("C_θ = 1.0", "C_θ = 1,0")));
        }
        if s.ring_spacing <= 0.0 {
            out.push(StandIn::new("siloShells", &s.id, "ringSpacing", ("ring stiffener spacing", "Ringsteifenabstand"), ("whole shell length without rings", "ganze Schalenlänge ohne Ringe")).cautious());
        }
    }
    if let Some(p) = entity_of(id, &["1-5.10."]).and_then(|k| document.plated_panels.iter().find(|p| p.id == k)) {
        for (leaf, value, name) in [("stressX", p.stress_x, ("stress σ_x,Ed", "Spannung σ_x,Ed")), ("stressZ", p.stress_z, ("stress σ_z,Ed", "Spannung σ_z,Ed")), ("shearStress", p.shear_stress, ("shear stress τ_Ed", "Schubspannung τ_Ed"))] {
            if value == 0.0 {
                out.push(StandIn::new("platedPanels", &p.id, leaf, name, ("taken as none", "gilt als keine")).cautious());
            }
        }
    }
    if let Some(c) = entity_of(id, &["1-3.section.fe."]).and_then(|k| document.cold_formed_members.iter().find(|c| c.id == k)) {
        if c.web_slope <= 0.0 {
            out.push(StandIn::new("coldFormedMembers", &c.id, "webSlope", ("web slope φ", "Stegneigung φ"), ("φ = 90°", "φ = 90°")));
        }
        if c.opposite_flange_width <= 0.0 {
            out.push(StandIn::new("coldFormedMembers", &c.id, "oppositeFlangeWidth", ("width of the opposite flange", "Breite des Gegenflanschs"), ("width of the first flange", "Breite des ersten Flanschs")));
        }
    }
    if let Some(g) = entity_of(id, &["1-3.3.2.2.fya."]).and_then(|k| document.forming_gains.iter().find(|g| g.id == k)).filter(|g| g.used_yield <= 0.0) {
        out.push(StandIn::new("formingGains", &g.id, "usedYield", ("yield strength used in the design", "in der Bemessung angesetzte Streckgrenze"), ("basic yield strength f_yb of the member", "Basisstreckgrenze f_yb des Bauteils")).cautious());
    }
}

fn structures(document: &En1993Snapshot, id: &str, out: &mut Vec<StandIn>) {
    if let Some(r) = entity_of(id, &["1-1.6.4.chord."]).and_then(|k| document.built_up_members.iter().find(|r| r.id == k)).filter(|r| r.planes == 0) {
        out.push(StandIn::new("builtUpMembers", &r.id, "planes", ("planes of lacing or battens n", "Anzahl n der Verbände oder Bindeblechebenen"), ("n = 1, on the safe side", "n = 1, auf der sicheren Seite")).cautious());
    }
    if let Some(t) = entity_of(id, &["3-2.vortex."]).and_then(|k| document.tower_legs.iter().find(|t| t.id == k)) {
        for (leaf, value, name) in [("crossingRate", t.crossing_rate, ("zero-crossing rate ν_0", "Nulldurchgangsrate ν_0")), ("designLife", t.design_life, ("design life", "Nutzungsdauer")), ("meanWindSpeed", t.mean_wind_speed, ("mean wind speed", "mittlere Windgeschwindigkeit"))] {
            if value <= 0.0 {
                out.push(StandIn::new("towerLegs", &t.id, leaf, name, ("the number of cycles N is not valid; the fatigue of the vortex shedding is not verified", "die Lastwechselzahl N ist nicht gültig; die Ermüdung aus Wirbelablösung ist nicht nachgewiesen")).cautious());
            }
        }
    }
    if let Some(c) = entity_of(id, &["6.5.7.vm."]).and_then(|k| document.crane_runways.iter().find(|c| c.id == k)) {
        for (leaf, value, name) in [("railRadius", c.rail_radius, ("wheel radius r", "Radhalbmesser r")), ("railContactWidth", c.rail_contact_width, ("rail contact width b", "Schienenkopfbreite b"))] {
            if value <= 0.0 {
                out.push(StandIn::new("craneRunways", &c.id, leaf, name, ("the Hertz stress is not valid; it does not enter the check", "die Hertzsche Pressung ist nicht gültig; sie geht nicht in den Nachweis ein")).cautious());
            }
        }
    }
}

/// 🪶️ Whether a frame action puts no load on the frame.
fn idle(a: &FrameAction) -> bool {
    match a.kind {
        FrameActionKind::NodalForce => a.fx == 0.0 && a.fz == 0.0,
        FrameActionKind::NodalMoment => a.my == 0.0,
        FrameActionKind::BarUniform => (a.fx == 0.0 && a.fz == 0.0) || a.end_ratio <= a.start_ratio,
    }
}

/// 📏️ The member an instability check rests on, whether it uses the buckling length about y, about z and the lateral-torsional one, and whether the length of the bar or member takes their place.
fn instability<'d>(document: &'d En1993Snapshot, id: &str, entity: &str) -> Option<(&'d SteelMember, [bool; 3], bool)> {
    let member = |key: &str| document.members.iter().find(|m| m.id == key);
    let fire = |key: &str| document.fire_exposures.iter().find(|f| f.id == key).and_then(|f| member(&f.member_id));
    let bar = |key: &str| document.frame_bars.iter().find(|b| b.id == key).and_then(|b| member(&b.member_id));
    let families: [(&str, [bool; 3]); 3] = [("6.3.1.nb.", [true, true, false]), ("6.3.2.mb.", [false, false, true]), ("6.3.3.int", [true, true, true])];
    if let Some((_, used)) = families.into_iter().find(|(family, _)| id.starts_with(family)) {
        return member(entity).map(|m| (m, used, false));
    }
    let named = |family: &[&str], used: [bool; 3]| entity_of(id, family).map(|key| (key, used));
    if let Some((key, used)) = named(&["6.3.1.tf."], [false, true, false]).or_else(|| named(&["5.3.2.bow."], [true, true, false])).or_else(|| named(&["6.3.2.3.rolled.", "6.3.2.4.cf."], [false, false, true])).or_else(|| named(&["1-4.5.5."], [true, true, true])) {
        let twisted_angle = |m: &SteelMember| id.starts_with("6.3.1.tf.") && document.sections.iter().any(|s| s.id == m.section_id && s.kind == SectionKind::Angle);
        return member(key).map(|m| (m, [used[0] || twisted_angle(m), used[1], used[2]], false));
    }
    if let Some((key, used)) = named(&["1-2.nfi."], [true, true, false]).or_else(|| named(&["1-2.4.2.3.ltb."], [false, false, true])).or_else(|| named(&["1-2.4.2.3.int."], [true, true, true])) {
        return fire(key).map(|m| (m, used, false));
    }
    if let Some((key, used)) = named(&["1-1.5.2.member."], [true, true, true]).or_else(|| named(&["1-1.5.2.second-order."], [true, false, false])) {
        return bar(key).map(|m| (m, used, true));
    }
    if let Some(key) = entity_of(id, &["1-1.6.3.4.general."]) {
        return document.restraints.iter().find(|r| r.id == key).and_then(|r| member(&r.member_id)).map(|m| (m, [false, true, false], false));
    }
    if let Some(key) = entity_of(id, &["1-1.6.4.chord."]) {
        return document.built_up_members.iter().find(|b| b.id == key).and_then(|b| member(&b.member_id)).map(|m| (m, [true, true, false], true));
    }
    entity_of(id, &["3-1.tower."]).filter(|key| !key.starts_with("nm.")).and_then(|key| document.tower_legs.iter().find(|t| t.id == key)).and_then(|t| member(&t.member_id)).map(|m| (m, [true, true, false], false))
}

/// 📏️ A buckling or restraint length that is not entered: the check then knows no instability, or takes the length of the bar as if its ends were held (EN 1993-1-1 6.3.1.3 and 6.3.2.2).
fn lengths(document: &En1993Snapshot, id: &str, entity: &str, out: &mut Vec<StandIn>) {
    let Some((member, [about_y, about_z, lateral], bar)) = instability(document, id, entity) else { return };
    let used = if bar { ("length of the bar, as if its ends were held against sway", "Länge des Stabes, als wären seine Enden seitlich gehalten") } else { ("no buckling about this axis, χ = 1.0", "kein Knicken um diese Achse, χ = 1,0") };
    for (asked, length, leaf, name) in [(about_y, member.buckling_length_y, "bucklingLengthY", ("buckling length L_cr,y", "Knicklänge L_cr,y")), (about_z, member.buckling_length_z, "bucklingLengthZ", ("buckling length L_cr,z", "Knicklänge L_cr,z"))] {
        if asked && !(length > 0.0) {
            let length = StandIn::new("members", &member.id, leaf, name, used);
            out.push(if bar { length } else { length.withholding() });
        }
    }
    if let Some(section) = document.sections.iter().find(|s| s.id == member.section_id).filter(|s| (about_z || about_y) && s.kind == SectionKind::Angle) {
        let mm = |length: f64| length * 1e3;
        let weak = clauses::parametric_sections::angle_principal(mm(section.h.max(section.b)), mm(section.h.min(section.b)), mm(section.tf.max(section.tw))).iz * 1e-12;
        if section.iz > 1.05 * weak {
            out.push(StandIn::new("sections", &section.id, "iz", ("second moment of area I_z of the angle, meant is the principal value I_v about the inclined weak axis", "Flächenträgheitsmoment I_z des Winkels, gemeint ist der Hauptwert I_v um die geneigte schwache Achse"), ("the entered value, although it lies above I_v of the entered dimensions", "der eingegebene Wert, obwohl er über I_v der eingegebenen Abmessungen liegt")));
        }
    }
    let twists = !document.sections.iter().find(|s| s.id == member.section_id).is_some_and(part_1_1::ltb_not_applicable);
    if lateral && twists && !(member.ltb_length.max(member.ltb_restraint_spacing) > 0.0) {
        out.push(StandIn::new("members", &member.id, "ltbLength", ("distance of the lateral restraints", "Abstand der seitlichen Halterungen"), ("no lateral-torsional buckling, χ_LT = 1.0", "kein Biegedrillknicken, χ_LT = 1,0")).withholding());
    }
}

fn frame(document: &En1993Snapshot, id: &str, entity: &str, out: &mut Vec<StandIn>) {
    let derived = || !forgotten_entries::effects_of(id).is_empty() && document.frame_member_bases.iter().any(|b| b.basis == MemberForceBasis::FrameDerived && b.member_id == entity);
    if document.frame_actions.is_empty() || (entity_of(id, FRAME_CHECKS).is_none() && !derived()) {
        return;
    }
    for a in document.frame_actions.iter().filter(|a| idle(a)) {
        let (leaf, name) = match a.kind {
            FrameActionKind::NodalMoment => ("my", ("moment of the frame action", "Moment der Rahmeneinwirkung")),
            FrameActionKind::BarUniform if a.fx != 0.0 || a.fz != 0.0 => ("endRatio", ("end of the line load along the bar", "Ende der Streckenlast am Stab")),
            FrameActionKind::NodalForce | FrameActionKind::BarUniform => ("fz", ("force of the frame action", "Kraft der Rahmeneinwirkung")),
        };
        out.push(StandIn::new("frameActions", &a.id, leaf, name, ("no load from this action", "keine Last aus dieser Einwirkung")));
    }
}
