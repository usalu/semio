//! ⚖️ The smaller of two entries that describe the same steel governs: section values against the dimensions, the chord of a built-up member against its outline, and the web or flange entered a second time for a crane runway or a column base against the section of the member.

use super::{forgotten_entries, input_bounds, loc};
use semio_s_artifact_norm_en1993_model::{BuiltUpMember, En1993Snapshot, JointKind, SteelSection};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, ClauseId, Remedy, RemedyBound, SubjectRef};
use std::borrow::Cow;

/// 🔁️ One entry that is replaced: its row and field, both names, the unit with its factor from SI, the entered and the governing value.
struct Smaller {
    collection: &'static str,
    index: usize,
    row: String,
    leaf: &'static str,
    name: (&'static str, &'static str),
    unit: (&'static str, f64),
    entered: f64,
    governing: f64,
    whose: (&'static str, &'static str),
}

/// 📐️ A section whose values do not exceed what its dimensions allow; the net area never exceeds the area.
fn section(s: &SteelSection) -> Option<SteelSection> {
    let larger = input_bounds::larger_section_values(s);
    let area = input_bounds::area_of_dimensions(s).map(|(_, most)| most).filter(|most| s.area > most * (1.0 + input_bounds::AREA_DEVIATION));
    if larger.is_empty() && area.is_none() {
        return None;
    }
    let mut own = s.clone();
    for (leaf, .., value) in larger {
        match leaf {
            "iy" => own.iy = value,
            "iz" => own.iz = value,
            "it" => own.it = value,
            "iw" => own.iw = value,
            "wElY" => own.w_el_y = value,
            "wElZ" => own.w_el_z = value,
            "wPlY" => own.w_pl_y = value,
            "wPlZ" => own.w_pl_z = value,
            "shearAreaY" => own.shear_area_y = value,
            _ => own.shear_area_z = value,
        }
    }
    if let Some(area) = area {
        own.area = area;
        own.area_net = own.area_net.min(area);
    }
    Some(own)
}

/// 🪜️ The area and the second moment about the weak axis (m², m⁴) of the entered chord outline, from its polygons.
fn chord(r: &BuiltUpMember) -> Option<(f64, f64)> {
    let (outer, holes) = super::built_up_checks::chord_outline(r)?;
    let ring = |points: &[[f64; 2]]| {
        let sides = points.iter().zip(points.iter().cycle().skip(1));
        let [area, first, second] = sides.fold([0.0; 3], |[area, first, second], (a, b)| {
            let cross = a[0] * b[1] - b[0] * a[1];
            [area + cross / 2.0, first + cross * (a[0] + b[0]) / 6.0, second + cross * (a[0] * a[0] + a[0] * b[0] + b[0] * b[0]) / 12.0]
        });
        [area, first, second].map(|value| value * area.signum())
    };
    let [area, first, second] = holes.iter().map(|hole| ring(hole)).fold(ring(&outer), |[a, s, i], [ah, sh, ih]| [a - ah, s - sh, i - ih]);
    (area > 0.0).then(|| (area, second - first * first / area))
}

fn smaller_entries(document: &En1993Snapshot) -> Vec<Smaller> {
    let mut out = Vec::new();
    let of_member = |id: &str| document.members.iter().find(|m| m.id == id).and_then(|m| document.sections.iter().find(|s| s.id == m.section_id));
    let clearly = |entered: f64, other: f64| other > 0.0 && entered.is_finite() && entered > other * (1.0 + input_bounds::AREA_DEVIATION);
    const OUTLINE: (&str, &str) = ("the dimensions of the chord", "aus den Abmessungen des Gurts");
    const SECTION: (&str, &str) = ("the section of the member", "am Querschnitt des Bauteils");
    for (index, r) in document.built_up_members.iter().enumerate() {
        let Some((area, inertia)) = chord(r) else { continue };
        for (leaf, name, unit, entered, governing) in [("chordArea", ("chord area", "Gurtfläche"), ("cm²", 1e4), r.chord_area, area), ("chordInertia", ("second moment of area of the chord", "Flächenmoment des Gurts"), ("cm⁴", 1e8), r.chord_inertia, inertia)] {
            if clearly(entered, governing) {
                out.push(Smaller { collection: "builtUpMembers", index, row: r.id.clone(), leaf, name, unit, entered, governing, whose: OUTLINE });
            }
        }
    }
    for (index, c) in document.crane_runways.iter().enumerate() {
        let Some(s) = of_member(&c.member_id) else { continue };
        for (leaf, name, entered, governing) in [("webThickness", ("web thickness", "Stegdicke"), c.web_thickness, s.tw), ("flangeThickness", ("flange thickness", "Flanschdicke"), c.flange_thickness, s.tf)] {
            if clearly(entered, governing) {
                out.push(Smaller { collection: "craneRunways", index, row: c.id.clone(), leaf, name, unit: ("mm", 1e3), entered, governing, whose: SECTION });
            }
        }
    }
    for (index, j) in document.joints.iter().enumerate().filter(|(_, j)| j.kind == JointKind::BasePlate) {
        if let Some(s) = of_member(&j.member_id).filter(|s| clearly(j.column_flange_thickness, s.tf)) {
            out.push(Smaller { collection: "joints", index, row: j.id.clone(), leaf: "columnFlangeThickness", name: ("column flange thickness", "Stützenflanschdicke"), unit: ("mm", 1e3), entered: j.column_flange_thickness, governing: s.tf, whose: SECTION });
        }
    }
    out
}

/// ⚖️ The document every check and every design diagram computes with: the entered one where nothing contradicts it.
pub fn governing(document: &En1993Snapshot) -> Cow<'_, En1993Snapshot> {
    let sections: Vec<(usize, SteelSection)> = document.sections.iter().enumerate().filter_map(|(i, s)| section(s).map(|own| (i, own))).collect();
    let mut own = Cow::Borrowed(document);
    if !sections.is_empty() {
        let changed = own.to_mut();
        sections.into_iter().for_each(|(i, s)| changed.sections[i] = s);
    }
    let entries = smaller_entries(&own);
    if !entries.is_empty() {
        let changed = own.to_mut();
        for entry in entries {
            match entry.leaf {
                "chordArea" => changed.built_up_members[entry.index].chord_area = entry.governing,
                "chordInertia" => changed.built_up_members[entry.index].chord_inertia = entry.governing,
                "webThickness" => changed.crane_runways[entry.index].web_thickness = entry.governing,
                "flangeThickness" => changed.crane_runways[entry.index].flange_thickness = entry.governing,
                _ => changed.joints[entry.index].column_flange_thickness = entry.governing,
            }
        }
    }
    own
}

/// ⚠️ Warns about every entry a smaller one replaces, with both numbers; the sections have rows of their own.
pub fn push_smaller_entries(report: &mut CheckReport, document: &En1993Snapshot) {
    for entry in smaller_entries(document) {
        let german = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.1}"));
        let subject = || SubjectRef::new(&entry.row, format!("{}[id={}].{}", entry.collection, entry.row, entry.leaf), loc(entry.name.0, entry.name.1));
        let (entered, governing) = (entry.entered * entry.unit.1, entry.governing * entry.unit.1);
        report.push(
            CheckResult::assess(format!("en1993.input.{}.{}.smaller.{}", entry.collection, entry.row, entry.leaf), "DIN EN 1993-1-1", ClauseId::new("EN 1993", "§1", "input"), subject(), loc("Two entries for the same steel", "Zwei Eingaben für denselben Stahl"))
                .annex(document.annex)
                .explanation(loc(
                    &format!("Entered is a {} of {entered:.1} {}, {} gives {governing:.1} {}. The checks use the smaller value.", entry.name.0, entry.unit.0, entry.whose.0, entry.unit.0),
                    &format!("Eingegeben: {} {} {}; {} ergeben sich {} {}. Die Nachweise verwenden den kleineren Wert.", entry.name.1, german(entered), entry.unit.0, entry.whose.1, german(governing), entry.unit.0),
                ))
                .status(CheckStatus::Warning)
                .remedy(Remedy::advisory(subject(), loc(&format!("Compare both entries and correct the wrong one: {}.", entry.name.0), &format!("Beide Eingaben vergleichen und die falsche berichtigen: {}.", entry.name.1))))
                .build(),
        );
    }
}

/// 📏️ The thickness (m) above which Table 3.1 of EN 1993-1-1 gives lower strengths (DIN EN 1993-1-1:2010-12, page 28; reprint Nds. MBl. 37h/2012 page 32).
pub const STRENGTH_STEP: f64 = 0.04;

/// 🩹️ A remedy that raises one of two entries for the same steel does nothing alone, because the smaller one governs: the web or flange of a crane runway and the column flange of a base plate are raised together with the section of the member; a section value and the chord of a built-up member stay as advice, because several dimensions could follow. `document` is the one the checks computed with.
pub fn raise_both_entries(checks: &mut [CheckResult], document: &En1993Snapshot) {
    let row_of = |path: &str| path.split_once("[id=").and_then(|(collection, rest)| rest.split_once("].").map(|(id, leaf)| (collection.to_owned(), id.to_owned(), leaf.to_owned())));
    let section_of = |member: &str| document.members.iter().find(|m| m.id == member).and_then(|m| document.sections.iter().find(|s| s.id == m.section_id));
    let beyond = |required: f64, other: f64| required > other * (1.0 + input_bounds::AREA_DEVIATION);
    for check in checks.iter_mut() {
        let mut peers = Vec::new();
        for remedy in check.remedies.iter_mut().filter(|remedy| remedy.applicable && remedy.bound == RemedyBound::AtLeast) {
            let Some((collection, id, leaf)) = row_of(&remedy.target.path) else { continue };
            let member = match (collection.as_str(), leaf.as_str()) {
                ("craneRunways", "webThickness" | "flangeThickness") => document.crane_runways.iter().find(|r| r.id == id).map(|r| r.member_id.as_str()),
                ("joints", "columnFlangeThickness") => document.joints.iter().find(|j| j.id == id && j.kind == JointKind::BasePlate).map(|j| j.member_id.as_str()),
                _ => None,
            };
            if let Some(section) = member.and_then(section_of) {
                let (own, current, en, de) = if leaf == "webThickness" { ("tw", section.tw, "web thickness of the section", "Stegdicke des Querschnitts") } else { ("tf", section.tf, "flange thickness of the section", "Flanschdicke des Querschnitts") };
                if beyond(remedy.required.value, current) {
                    let path = format!("sections[id={}].{own}", section.id);
                    remedy.options = vec![remedy.target.path.clone(), path.clone()];
                    let thickness = remedy.required.value * 1e3;
                    let mut peer = remedy.clone();
                    peer.target = SubjectRef::new(&section.id, path, loc(en, de));
                    peer.current.value = current;
                    peer.action = loc(&format!("Together with it, increase the {en} to at least {thickness:.1} mm; the smaller of both counts."), &format!("Zusammen damit die {de} auf mindestens {} mm erhöhen; der kleinere Wert zählt.", semio_s_plugin_norm_compliance::german_number(format_args!("{thickness:.1}"))));
                    peers.push(peer);
                }
                continue;
            }
            let most = match (collection.as_str(), leaf.as_str()) {
                ("sections", "area") => document.sections.iter().find(|s| s.id == id).and_then(input_bounds::area_of_dimensions).map(|(_, most)| most),
                ("sections", leaf) => document.sections.iter().find(|s| s.id == id).and_then(|s| input_bounds::section_values_of_dimensions(s).into_iter().find(|value| value.0 == leaf)).map(|value| value.6),
                ("builtUpMembers", "chordArea") => document.built_up_members.iter().find(|r| r.id == id).and_then(chord).map(|(area, _)| area),
                ("builtUpMembers", "chordInertia") => document.built_up_members.iter().find(|r| r.id == id).and_then(chord).map(|(_, inertia)| inertia),
                _ => None,
            };
            if most.is_some_and(|most| beyond(remedy.required.value, most)) {
                let action = loc(&format!("{} Change the dimensions with it: the smaller of the entered and the calculated value counts.", remedy.action.en), &format!("{} Dazu die Abmessungen ändern: der kleinere aus eingegebenem und berechnetem Wert zählt.", remedy.action.de));
                *remedy = Remedy::advisory(remedy.target.clone(), action);
            }
        }
        check.remedies.extend(peers);
    }
}

/// 🩹️ A thickness beyond the strength step no longer has the strength it was calculated with: such a remedy stays as advice, cannot be applied alone and says why.
pub fn keep_remedies_in_the_strength_table(checks: &mut [CheckResult]) {
    let steel = |path: &str| path.rsplit('.').next().is_some_and(|leaf| matches!(leaf, "tf" | "tw") || leaf.ends_with("hickness") && !matches!(leaf, "protectionThickness" | "groutThickness" | "surfacingThickness"));
    for remedy in checks.iter_mut().flat_map(|check| check.remedies.iter_mut()) {
        if remedy.applicable && remedy.current.value <= STRENGTH_STEP && remedy.required.value > STRENGTH_STEP && steel(&remedy.target.path) {
            let action = loc(
                &format!("{} Above 40 mm Table 3.1 gives a lower strength: enter it together with the thickness and check again, or use a stronger steel.", remedy.action.en),
                &format!("{} Über 40 mm gibt Tabelle 3.1 eine kleinere Festigkeit an: diese zusammen mit der Dicke eingeben und erneut prüfen oder einen festeren Stahl verwenden.", remedy.action.de),
            );
            *remedy = Remedy::advisory(remedy.target.clone(), action);
        }
    }
}

/// 🔏️ Rows that rest on a number of this program nobody has read in the print: the start of their ids and what the number is.
const RECALLED: &[(&str, &str, &str)] = &[
    ("en1993.6.3.2.mb.", MOMENT_FACTOR.0, MOMENT_FACTOR.1),
    ("en1993.6.3.3.int", MOMENT_FACTOR.0, MOMENT_FACTOR.1),
    ("en1993.1-1.5.2.member.", MOMENT_FACTOR.0, MOMENT_FACTOR.1),
    ("en1993.1-1.6.3.5.lm.", MOMENT_FACTOR.0, MOMENT_FACTOR.1),
    ("en1993.1-2.4.2.3.", MOMENT_FACTOR.0, MOMENT_FACTOR.1),
    ("en1993.1-1.6.2.8.platesection.", "the share 1/1.27 of a plate that carries shear beside bending", "der Anteil 1/1,27 eines Blechs, der neben Biegung Querkraft trägt"),
    ("en1993.1-8.3.12.ic.", "the exponent 10 per inch of the load-deformation law of a bolt", "der Exponent 10 je Zoll des Last-Verformungs-Gesetzes einer Schraube"),
];

const MOMENT_FACTOR: (&str, &str) = ("the factor C_1 between end moments (NCCI SN003, not a value of the standard)", "der Beiwert C_1 zwischen Randmomenten (NCCI SN003, kein Wert der Norm)");

/// 🔏️ Keeps every check of [`RECALLED`] from passing, also once all rows of the registry it cites are verified.
pub fn keep_recalled_numbers_open(checks: &mut [CheckResult]) {
    for check in checks.iter_mut().filter(|check| matches!(check.status, CheckStatus::Pass | CheckStatus::Warning)) {
        if let Some((_, en, de)) = RECALLED.iter().find(|(start, ..)| check.id.starts_with(start)) {
            *check = forgotten_entries::unregistered(check.clone(), en, de);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 🪜️ The polygon formula gives the area and the weak axis of every chord shape as the finite-element analysis does.
    #[test]
    fn the_chord_values_equal_those_of_the_section_analysis() {
        use semio_s_artifact_norm_en1993_model::ChordShape;
        let base = semio_s_artifact_norm_en1993_showcase::full_showcase().built_up_members[0].clone();
        for shape in [ChordShape::Channel, ChordShape::I, ChordShape::Rhs, ChordShape::Chs] {
            let r = BuiltUpMember { chord_shape: shape, chord_depth: 0.2, chord_width: 0.1, chord_flange_thickness: 0.012, chord_web_thickness: 0.008, ..base.clone() };
            let (outer, holes) = crate::built_up_checks::chord_outline(&r).expect("outline");
            let solved = crate::section_analysis::steel_outline(&outer, &holes).expect("analysis");
            let (area, inertia) = chord(&r).expect("chord");
            assert!((area / solved.area - 1.0).abs() < 1e-9 && (inertia / solved.iz - 1.0).abs() < 1e-9, "{shape:?}: {area} {inertia} against {} {}", solved.area, solved.iz);
        }
    }

    #[test]
    fn a_check_that_rests_on_a_recalled_number_never_passes() {
        let row = |id: &str| CheckResult::assess(id, "DIN EN 1993-1-1", ClauseId::new("EN 1993", "§1", "input"), SubjectRef::whole(loc("a", "a")), loc("a", "a")).status(CheckStatus::Pass).explanation(loc("a.", "a.")).build();
        let mut checks = vec![row("en1993.6.3.2.mb.uls"), row("en1993.1-8.3.12.ic.p"), row("en1993.7.sls.x")];
        keep_recalled_numbers_open(&mut checks);
        assert_eq!(checks.iter().map(|check| check.status).collect::<Vec<_>>(), [CheckStatus::UnverifiedBasis, CheckStatus::UnverifiedBasis, CheckStatus::Pass]);
    }
}
