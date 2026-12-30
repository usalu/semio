//! 🧾️ Input bounds: a number the snapshot schema forbids can still reach the evaluation, because mutations and readers accept every finite number, and would then make a demand vanish or a resistance grow. Each such number fails here under its own field name. A number the schema allows but our model cannot carry, such as a bar count that would fill the memory, leaves the same row open. See [`super`].

use super::*;
use crate::missing_inputs::missing_input;

/// 📏️ Longest length and farthest coordinate in m, most bars of a layer, most studs of a row and most link legs our model carries: limits of this program, not of the standard.
const LENGTH_REACH: f64 = 1000.0;
const BAR_REACH: f64 = 1000.0;
const STUD_REACH: f64 = 100.0;
const LEG_REACH: f64 = 100.0;

/// 🧱️ Largest strengths and modulus in Pa our model carries: concrete up to C100/115, reinforcement, tendons and anchors, and the modulus of a steel.
const CONCRETE_REACH: f64 = 1.0e8;

/// 🧱️ The lowest strength f_ck in Pa of EN 1992-1-1 Table 3.1, C12/15; a smaller number is another material or another unit.
const CONCRETE_LEAST: f64 = 1.2e7;

const STEEL_REACH: f64 = 3.0e9;
const MODULUS_REACH: f64 = 1.0e12;

/// 📏️ One bounded number of a document row: the schema definition and field that bound it, its value, the path of its row and the suffix of its check id. `schema` tells whether the snapshot schema bounds it below, `least` where the tables of the standard begin, `reach` how large our model carries it.
pub struct InputBound {
    pub definition: &'static str,
    pub field: &'static str,
    pub value: f64,
    pub positive: bool,
    pub maximum: Option<f64>,
    pub schema: bool,
    pub least: Option<f64>,
    pub reach: Option<f64>,
    pub row: String,
    pub key: String,
}

impl InputBound {
    fn violated(&self) -> bool {
        !self.value.is_finite() || (self.schema && self.value < 0.0) || (self.positive && self.value == 0.0) || self.maximum.is_some_and(|maximum| self.value > maximum)
    }

    fn beyond(&self) -> Option<f64> {
        self.reach.filter(|reach| self.value.abs() > *reach)
    }

    fn below(&self) -> Option<f64> {
        self.least.filter(|least| self.value < *least)
    }

    /// 🚫️ Whether nothing is calculated or drawn from this number.
    pub fn refused(&self) -> bool {
        self.violated() || self.below().is_some() || self.beyond().is_some()
    }

    fn need(&self) -> LocalizedCopy {
        let (en, de) = if self.positive { ("greater than 0", "größer als 0") } else { ("0 or greater", "mindestens 0") };
        self.maximum.map_or_else(|| l(en, de), |maximum| l(&format!("{en} and at most {maximum}"), &format!("{de} und höchstens {maximum}")))
    }
}

type Field = (&'static str, f64);

fn reach(definition: &str, field: &str) -> Option<f64> {
    match (definition, field) {
        ("BarLayer", "count") => Some(BAR_REACH),
        ("StudRow", "count") => Some(STUD_REACH),
        ("Stirrups", "legs") => Some(LEG_REACH),
        (_, "fCk") => Some(CONCRETE_REACH),
        (_, "fYk" | "fPk" | "fP01k" | "fUk") => Some(STEEL_REACH),
        (_, "eS") => Some(MODULUS_REACH),
        (_, "deltaCDev" | "width" | "height" | "effectiveDepth" | "cover" | "span" | "bucklingLength" | "liquidSRMax" | "bearingWidth" | "diameter" | "aggregateSize" | "anchorageLength" | "lapLength" | "length" | "spacingFirst" | "spacingRadial" | "depth" | "spacing" | "columnWidth" | "columnDepth" | "axisDistance" | "hEf" | "c1" | "headDiameter" | "d" | "eccentricity" | "x" | "y" | "z") => Some(LENGTH_REACH),
        _ => None,
    }
}

fn least(field: &str) -> Option<f64> {
    (field == "fCk").then_some(CONCRETE_LEAST)
}

fn shown(value: f64) -> String {
    if value.abs() < 1.0e7 { value.to_string() } else { format!("{value:e}") }
}

fn unit(field: &str) -> &'static str {
    match field {
        "count" | "legs" => "",
        "fCk" | "fYk" | "fPk" | "fP01k" | "fUk" | "eS" => " Pa",
        _ => " m",
    }
}

fn push(out: &mut Vec<InputBound>, definition: &'static str, row: &str, key: &str, positive: &[Field], not_negative: &[Field]) {
    let all = positive.iter().map(|field| (field, true)).chain(not_negative.iter().map(|field| (field, false)));
    out.extend(all.map(|(&(field, value), positive)| InputBound { definition, field, value, positive, maximum: matches!(field, "lapShare" | "lossRatio" | "relativeHumidity").then_some(1.0), schema: true, least: least(field), reach: reach(definition, field), row: row.to_string(), key: key.to_string() }));
}

/// 📍️ The coordinates and counts of a row, which only our model bounds.
fn push_model(out: &mut Vec<InputBound>, definition: &'static str, row: &str, key: &str, fields: &[Field]) {
    out.extend(fields.iter().map(|&(field, value)| InputBound { definition, field, value, positive: false, maximum: None, schema: false, least: None, reach: reach(definition, field), row: row.to_string(), key: key.to_string() }));
}

/// 📚️ The bounded numbers of the document that no member or anchor owns: the project values and the grades.
pub fn document_input_bounds(doc: &En1992Snapshot) -> Vec<InputBound> {
    let mut out = Vec::new();
    push(&mut out, "En1992Snapshot", "", "document", &[("designWorkingLifeYears", doc.design_working_life_years)], &[("deltaCDev", doc.delta_c_dev)]);
    for g in &doc.concrete_grades {
        push(&mut out, "ConcreteGrade", &format!("concreteGrades[id={}].", g.id), &format!("concreteGrades.{}", g.id), &[("fCk", g.f_ck)], &[]);
    }
    for g in &doc.reinforcement_grades {
        push(&mut out, "ReinforcementGrade", &format!("reinforcementGrades[id={}].", g.id), &format!("reinforcementGrades.{}", g.id), &[("fYk", g.f_yk), ("eS", g.e_s), ("k", g.k), ("epsUk", g.eps_uk)], &[]);
    }
    for g in &doc.prestress_steels {
        push(&mut out, "PrestressSteel", &format!("prestressSteels[id={}].", g.id), &format!("prestressSteels.{}", g.id), &[("fPk", g.f_pk), ("fP01k", g.f_p0_1k)], &[]);
    }
    out
}

/// 🏛️ The bounded numbers of a member and its rows.
pub fn member_input_bounds(member: &RcMember) -> Vec<InputBound> {
    let mut out = Vec::new();
    let (id, base) = (&member.id, format!("members[id={}].", member.id));
    push(
        &mut out,
        "RcMember",
        &base,
        id,
        &[("width", member.width), ("height", member.height), ("effectiveDepth", member.effective_depth), ("cover", member.cover), ("relativeHumidity", member.relative_humidity)],
        &[
            ("span", member.span),
            ("bucklingLength", member.buckling_length),
            ("hdOverH", member.hd_over_h),
            ("liquidSigmaS", member.liquid_sigma_s),
            ("liquidRhoPEff", member.liquid_rho_p_eff),
            ("liquidFCtEff", member.liquid_f_ct_eff),
            ("liquidSRMax", member.liquid_s_r_max),
            ("bridgeSigmaC", member.bridge_sigma_c),
            ("bridgeDeltaSigmaS", member.bridge_delta_sigma_s),
            ("bearingWidth", member.bearing_width),
        ],
    );
    let mut row = |definition: &'static str, collection: &str, row_id: &str, positive: &[Field], not_negative: &[Field]| push(&mut out, definition, &format!("{base}{collection}[id={row_id}]."), &format!("{id}.{collection}.{row_id}"), positive, not_negative);
    for b in &member.longitudinal {
        row("BarLayer", "longitudinal", &b.id, &[("diameter", b.diameter), ("aggregateSize", b.aggregate_size)], &[("anchorageLength", b.anchorage_length), ("lapLength", b.lap_length), ("lapShare", b.lap_share)]);
    }
    for b in &member.bars {
        row("BarPoint", "bars", &b.id, &[("diameter", b.diameter)], &[("length", b.length)]);
    }
    for s in &member.stud_rows {
        row("StudRow", "studRows", &s.id, &[("spacingFirst", s.spacing_first), ("spacingRadial", s.spacing_radial), ("diameter", s.diameter)], &[]);
    }
    for o in &member.openings {
        row("Opening", "openings", &o.id, &[("width", o.width), ("depth", o.depth)], &[]);
    }
    let mut part = |definition: &'static str, field: &str, positive: &[Field], not_negative: &[Field]| push(&mut out, definition, &format!("{base}{field}."), &format!("{id}.{field}"), positive, not_negative);
    if let Some(s) = &member.stirrups {
        part("Stirrups", "stirrups", &[("diameter", s.diameter)], &[("spacing", s.spacing)]);
    }
    if let Some(p) = &member.punching {
        part("PunchingSpec", "punching", &[("columnWidth", p.column_width), ("columnDepth", p.column_depth)], &[("asw", p.asw)]);
    }
    if let Some(p) = &member.prestress {
        part("PrestressSpec", "prestress", &[("area", p.area)], &[("force", p.force), ("lossRatio", p.loss_ratio)]);
    }
    if let Some(f) = &member.fire {
        part("FireSpec", "fire", &[("axisDistance", f.axis_distance)], &[]);
    }
    let mut placed = |definition: &'static str, collection: &str, row_id: &str, fields: &[Field]| push_model(&mut out, definition, &format!("{base}{collection}[id={row_id}]."), &format!("{id}.{collection}.{row_id}"), fields);
    for b in &member.longitudinal {
        placed("BarLayer", "longitudinal", &b.id, &[("count", f64::from(b.count))]);
    }
    for b in &member.bars {
        placed("BarPoint", "bars", &b.id, &[("y", b.y), ("z", b.z)]);
    }
    for s in &member.stud_rows {
        placed("StudRow", "studRows", &s.id, &[("count", f64::from(s.count))]);
    }
    for o in &member.openings {
        placed("Opening", "openings", &o.id, &[("x", o.x), ("y", o.y)]);
    }
    for p in &member.section_points {
        placed("SectionPoint", "sectionPoints", &p.id, &[("y", p.y), ("z", p.z)]);
    }
    for p in &member.tendon_points {
        placed("TendonPoint", "tendonPoints", &p.id, &[("x", p.x), ("y", p.y), ("z", p.z)]);
    }
    if let Some(s) = &member.stirrups {
        push_model(&mut out, "Stirrups", &format!("{base}stirrups."), &format!("{id}.stirrups"), &[("legs", f64::from(s.legs))]);
    }
    if let Some(p) = &member.prestress {
        push_model(&mut out, "PrestressSpec", &format!("{base}prestress."), &format!("{id}.prestress"), &[("eccentricity", p.eccentricity)]);
    }
    out
}

/// ⚓️ The bounded numbers of an anchor.
pub fn anchor_input_bounds(anchor: &Anchor) -> Vec<InputBound> {
    let mut out = Vec::new();
    push(
        &mut out,
        "Anchor",
        &format!("anchors[id={}].", anchor.id),
        &anchor.id,
        &[("fUk", anchor.f_uk), ("fYk", anchor.f_yk), ("aS", anchor.a_s), ("d", anchor.d), ("fCk", anchor.f_ck)],
        &[("hEf", anchor.h_ef), ("c1", anchor.c1), ("headDiameter", anchor.head_diameter)],
    );
    out
}

/// 🚫️ The rows of the document with a refused number, as the path up to the field: `members[id=B1].`, `members[id=B1].longitudinal[id=L1].`. A scene leaves out what these rows describe.
pub fn refused_rows(doc: &En1992Snapshot) -> std::collections::BTreeSet<String> {
    let owned = doc.members.iter().flat_map(member_input_bounds).chain(doc.anchors.iter().flat_map(anchor_input_bounds));
    document_input_bounds(doc).into_iter().chain(owned).filter(InputBound::refused).map(|b| b.row).collect()
}

/// 🚫️ The results of the refused numbers of one entity, each naming its field: a failure outside the bound of the schema, an open row beyond the reach of our model. They carry no utilisation, because nothing was compared.
pub fn bound_failures(annex: AnnexChoice, entity: &str, label: &LocalizedCopy, bounds: Vec<InputBound>) -> Vec<CheckResult> {
    bounds
        .into_iter()
        .filter(InputBound::refused)
        .map(|b| {
            let (field, value, need) = (b.field, b.value, b.need());
            let subject = SubjectRef::new(entity, format!("{}{field}", b.row), label.clone());
            let LocalizedCopy { en, de } = crate::names::field(&subject.path);
            if let Some(least) = b.below().filter(|_| !b.violated()) {
                let unit = unit(field);
                let check = CheckResult::assess(format!("en1992.input.{field}.{}", b.key), part_11(), ClauseId::new("EN 1992-1-1", "§3.1.3", "3.1.3"), subject.clone(), l(&format!("Input “{en}” is below the strength classes"), &format!("Eingabe „{de}“ liegt unter den Festigkeitsklassen"))).annex(annex);
                return missing_input(
                    check,
                    CheckStatus::UnverifiedBasis,
                    subject,
                    l(
                        &format!("{en} = {}{unit} is below C12/15 (12 MPa = {least}{unit}), the lowest strength class of Table 3.1; the checks that read it are not carried out.", shown(value)),
                        &format!("{de} = {}{unit} liegt unter C12/15 (12 MPa = {least}{unit}), der niedrigsten Festigkeitsklasse der Tabelle 3.1; die Nachweise, die den Wert lesen, werden nicht geführt.", semio_s_plugin_norm_compliance::german_number(shown(value))),
                    ),
                    l(&format!("Enter “{en}” of a strength class; check the unit."), &format!("„{de}“ einer Festigkeitsklasse eingeben; Einheit prüfen.")),
                );
            }
            if let Some(reach) = b.beyond().filter(|_| !b.violated()) {
                let (sign, unit) = (if b.schema || field == "count" || field == "legs" { "" } else { "±" }, unit(field));
                let check = CheckResult::assess(format!("en1992.input.{field}.{}", b.key), part_11(), clause_11("§2.3"), subject.clone(), l(&format!("Input “{en}” is outside the range of our model"), &format!("Eingabe „{de}“ liegt außerhalb des Bereichs unseres Modells"))).annex(annex);
                return missing_input(
                    check,
                    CheckStatus::UnverifiedBasis,
                    subject,
                    l(
                        &format!("{en} = {}{unit} is outside the range of our model, which reaches to {sign}{reach}{unit}; the checks that read it are not carried out. This is a limit of the program, not of the standard.", shown(value)),
                        &format!("{de} = {}{unit} liegt außerhalb des Bereichs unseres Modells, der bis {sign}{reach}{unit} reicht; die Nachweise, die den Wert lesen, werden nicht geführt. Das ist eine Grenze des Programms, nicht der Norm.", semio_s_plugin_norm_compliance::german_number(shown(value))),
                    ),
                    l(&format!("Enter “{en}” within the range of the model, or verify this part with another method."), &format!("„{de}“ im Bereich des Modells eingeben oder diesen Teil mit einem anderen Verfahren nachweisen.")),
                );
            }
            let check = CheckResult::assess(format!("en1992.input.{field}.{}", b.key), part_11(), clause_11("§2.3"), subject.clone(), l(&format!("Input “{en}” is {}", need.en), &format!("Eingabe „{de}“ ist {}", need.de))).annex(annex);
            missing_input(
                check,
                CheckStatus::Fail,
                subject,
                l(&format!("{en} = {value} must be {}; the checks that read it are not carried out.", need.en), &format!("{de} = {} muss {} sein; die Nachweise, die den Wert lesen, werden nicht geführt.", semio_s_plugin_norm_compliance::german_number(value), need.de)),
                l(&format!("Enter “{en}” {}.", need.en), &format!("„{de}“ {} eingeben.", need.de)),
            )
        })
        .collect()
}

/// 🧯️ The one place every row of a member, an anchor and a design case passes before it is reported: a row whose utilisation or station is negative or endless compares nothing, and a negative one would count as met. It keeps a proven failure, stays open otherwise and carries no number.
pub fn comparable(rows: Vec<CheckResult>) -> Vec<CheckResult> {
    let usable = |utilisation: f64| utilisation.is_finite() && utilisation >= 0.0;
    rows.into_iter()
        .map(|mut row| {
            if usable(row.utilization) && row.stations.iter().all(|station| usable(station.utilization)) {
                return row;
            }
            let none = Quantity::new(QuantityKind::Dimensionless, 0.0);
            (row.computed, row.limit, row.utilization, row.evidence_only) = (none.clone(), none, 0.0, true);
            row.stations.clear();
            row.station_field.clear();
            row.explanation = l(
                "The entered numbers lie outside what the formulas of this check hold for: the calculation gives no usable utilisation, so nothing is verified here.",
                "Die eingegebenen Zahlen liegen außerhalb dessen, wofür die Formeln dieses Nachweises gelten: Die Rechnung ergibt keine brauchbare Ausnutzung, daher ist hier nichts nachgewiesen.",
            );
            row.remedies.retain(|remedy| !remedy.applicable);
            row.remedies.push(Remedy::advisory(row.subject.clone(), l("Check the size and the unit of the numbers entered for this part.", "Größe und Einheit der für diesen Teil eingegebenen Zahlen prüfen.")));
            if row.status != CheckStatus::Fail {
                row.status = CheckStatus::UnverifiedBasis;
            }
            row
        })
        .collect()
}

/// 📚️ The results of the refused project values and grades.
pub fn evaluate_document_inputs(doc: &En1992Snapshot) -> Vec<CheckResult> {
    bound_failures(doc.annex, "document", &l(&doc.title, &doc.title), document_input_bounds(doc))
}

/// 🧱️ The numbers of a member that contradict each other although each alone is possible: a cover as large as the section, an effective depth that ends in the cover or outside the section. Nobody can build such a section, so the member fails under the field, before anything is calculated; the scene still draws it.
fn contradictions(doc: &En1992Snapshot, member: &RcMember) -> Vec<CheckResult> {
    let span = |across: fn(&(f64, f64)) -> f64| {
        let (low, high) = member.outline().iter().map(across).fold((f64::INFINITY, f64::NEG_INFINITY), |t, v| (t.0.min(v), t.1.max(v)));
        high - low
    };
    let (width, height, cover, depth) = (span(|p| p.0), span(|p| p.1), member.cover, member.effective_depth);
    let mm = |value: f64| format!("{:.0} mm", value * 1.0e3);
    let least = width.min(height);
    let found = [
        (cover >= least).then(|| ("cover", l(&format!("The cover ({}) is not smaller than the section ({}).", mm(cover), mm(least)), &format!("Die Betondeckung ({}) ist nicht kleiner als der Querschnitt ({}).", mm(cover), mm(least))), l("Enter a cover smaller than width and height; check the unit.", "Betondeckung kleiner als Breite und Höhe eingeben; Einheit prüfen."))),
        (depth >= height).then(|| ("effectiveDepth", l(&format!("The effective depth ({}) is not smaller than the section height ({}).", mm(depth), mm(height)), &format!("Die statische Nutzhöhe ({}) ist nicht kleiner als die Querschnittshöhe ({}).", mm(depth), mm(height))), l("Enter an effective depth smaller than the height; check the unit.", "Statische Nutzhöhe kleiner als die Höhe eingeben; Einheit prüfen."))),
        (depth <= cover).then(|| ("effectiveDepth", l(&format!("The effective depth ({}) is not larger than the cover ({}).", mm(depth), mm(cover)), &format!("Die statische Nutzhöhe ({}) ist nicht größer als die Betondeckung ({}).", mm(depth), mm(cover))), l("Enter an effective depth larger than the cover; check the unit.", "Statische Nutzhöhe größer als die Betondeckung eingeben; Einheit prüfen."))),
    ];
    let mut named: Vec<&str> = Vec::new();
    found
        .into_iter()
        .flatten()
        .filter(|(field, ..)| {
            let first = !named.contains(field);
            named.push(*field);
            first
        })
        .map(|(field, reason, action)| {
            let subject = member_ref(doc, member, &member_path(&member.id, field));
            let name = crate::names::field(&subject.path);
            let check = CheckResult::assess(format!("en1992.input.{field}.{}", member.id), part_11(), clause_11("§2.3"), subject.clone(), l(&format!("Input “{}” fits the section", name.en), &format!("Eingabe „{}“ passt zum Querschnitt", name.de))).annex(doc.annex);
            let reason = l(&format!("{} No check of the member is carried out.", reason.en), &format!("{} Kein Nachweis des Bauteils wird geführt.", reason.de));
            missing_input(check, CheckStatus::Fail, subject, reason, action)
        })
        .collect()
}

/// 🏛️ The results of a member whose own numbers or grades are refused or contradict each other; the member has no other check then, as its results would rest on them.
pub fn member_bound_failures(doc: &En1992Snapshot, member: &RcMember) -> Vec<CheckResult> {
    let own = |row: &str| [("concreteGrades", &member.concrete_grade_id), ("reinforcementGrades", &member.reinforcement_grade_id), ("prestressSteels", &member.prestress_steel_id)].iter().any(|(list, id)| row == format!("{list}[id={id}]."));
    let grades = document_input_bounds(doc).into_iter().filter(|b| own(&b.row)).map(|b| InputBound { key: format!("{}.{}", member.id, b.key), ..b });
    let refused = bound_failures(doc.annex, &member.id, &member_ref(doc, member, "").label, member_input_bounds(member).into_iter().chain(grades).collect());
    if refused.is_empty() { contradictions(doc, member) } else { refused }
}
