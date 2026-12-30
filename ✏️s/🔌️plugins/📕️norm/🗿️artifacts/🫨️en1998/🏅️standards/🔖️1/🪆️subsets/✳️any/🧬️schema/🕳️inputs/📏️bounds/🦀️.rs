//! 📏️ Numeric bounds of the snapshot schema: mutations and readers accept every number, so a value the schema forbids is reported by the evaluation under the name of its entry.

use super::super::wall_plan;
use semio_s_artifact_norm_en1998_model::{En1998Snapshot, StructuralMaterial};
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckResult, CheckStatus, ClauseId, LocalizedCopy, Remedy, SubjectRef};

/// 📏️ The range the schema gives a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Range {
    Positive,
    NotNegative,
    Within(f64, f64),
}

impl Range {
    fn admits(self, value: f64) -> bool {
        value.is_finite()
            && match self {
                Self::Positive => value > 0.0,
                Self::NotNegative => value >= 0.0,
                Self::Within(least, greatest) => (least..=greatest).contains(&value),
            }
    }

    fn wording(self) -> (String, String) {
        match self {
            Self::Positive => ("greater than 0".into(), "größer als 0".into()),
            Self::NotNegative => ("at least 0".into(), "mindestens 0".into()),
            Self::Within(least, greatest) => (format!("between {least:e} and {greatest:e}"), format!("zwischen {least:e} und {greatest:e}")),
        }
    }
}

/// 📏️ One bounded number of a document row: the schema definition and field that bound it, the path of its row and its value.
#[derive(Clone, Debug)]
pub struct Bounded {
    pub definition: &'static str,
    pub field: &'static str,
    pub range: Range,
    pub row: String,
    pub value: f64,
}

/// 📏️ Every bounded number of the document.
pub fn bounded(document: &En1998Snapshot) -> Vec<Bounded> {
    use Range::{NotNegative, Positive, Within};
    let mut out = Vec::new();
    let mut row = |definition: &'static str, row: &str, fields: &[(&'static str, Range, f64)]| out.extend(fields.iter().map(|&(field, range, value)| Bounded { definition, field, range, row: row.to_owned(), value }));
    for f in &document.foundations {
        row("En1998Foundation", &format!("foundations[id={}]", f.id), &[("pileAxialLoadN", Within(-1.0e12, 1.0e12), f.pile_axial_load_n)]);
    }
    for a in &document.tank_shell_assessments {
        let path = format!("tankShellAssessments[id={}]", a.id);
        row("En1998TankShellAssessment", &path, &[("heightM", Positive, a.height_m)]);
        for s in &a.sections {
            row(
                "En1998TankShellSection",
                &format!("{path}.sections[id={}]", s.id),
                &[
                    ("bottomM", NotNegative, s.bottom_m),
                    ("topM", Positive, s.top_m),
                    ("radiusM", NotNegative, s.radius_m),
                    ("thicknessM", NotNegative, s.thickness_m),
                    ("modulusPa", NotNegative, s.modulus_pa),
                    ("yieldPa", NotNegative, s.yield_pa),
                    ("minPressurePa", NotNegative, s.min_pressure_pa),
                    ("maxPressurePa", NotNegative, s.max_pressure_pa),
                    ("elasticDemandPa", NotNegative, s.elastic_demand_pa),
                    ("plasticDemandPa", NotNegative, s.plastic_demand_pa),
                ],
            );
        }
    }
    out
}

/// 🚫️ One failing check per number outside the range of the schema, with the field, its value and the allowed range.
pub fn out_of_bounds(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let violation = |bound: Bounded| {
        let Bounded { field, range, row, value, .. } = bound;
        let (range_en, range_de) = range.wording();
        let path = format!("{row}.{field}");
        let name = super::names::field(&path);
        let LocalizedCopy { en, de } = &name;
        let subject = SubjectRef::new(&row, &path, name.clone());
        CheckResult::assess(format!("en1998.integrity.bound.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", "bound"), subject.clone(), LocalizedCopy::new("Input within the bounds of the schema", "Eingabe innerhalb der Grenzen des Schemas"))
            .annex(annex)
            .evidence_only(CheckStatus::Fail)
            .explanation(LocalizedCopy::new(format!("{en} = {value} is not allowed: it must be {range_en}."), format!("{de} = {value} ist nicht zulässig: der Wert muss {range_de} sein.", value = semio_s_plugin_norm_compliance::german_number(value))))
            .remedy(Remedy::advisory(subject, LocalizedCopy::new(format!("Correct the entry {en}: it must be {range_en}."), format!("Eintrag {de} berichtigen: der Wert muss {range_de} sein."))))
            .build()
    };
    bounded(document).into_iter().filter(|bound| !bound.range.admits(bound.value)).map(violation).collect()
}

/// 🚫️ One failing check for entries that contradict each other or cannot be meant, with the finding and what to correct.
fn input_error(annex: AnnexChoice, kind: &str, entity: &str, path: &str, label: LocalizedCopy, title: LocalizedCopy, finding: LocalizedCopy, action: LocalizedCopy) -> CheckResult {
    let subject = SubjectRef::new(entity, path, label);
    CheckResult::assess(format!("en1998.integrity.{kind}.{path}"), "EN 1998 integrity", ClauseId::new("EN 1998", "§2", kind), subject.clone(), title).annex(annex).evidence_only(CheckStatus::Fail).explanation(finding).remedy(Remedy::advisory(subject, action)).build()
}

/// 📐️ Least plan side [m] that can be meant as the side of a building.
const LEAST_PLAN_SIDE_M: f64 = 0.01;

/// 🚫️ Every contradiction between entries of the document: centres farther apart than the plan allows, plan sides no building has and a steel section class on a reinforced concrete member.
pub fn contradictions(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    [centres_beyond_plan(document, annex), implausible_plan_sides(document, annex), steel_classes_on_concrete(document, annex)].concat()
}

/// 📐️ One failing check per entered plan side below [`LEAST_PLAN_SIDE_M`]; a side of zero is a missing entry, which the checks that need it report themselves.
fn implausible_plan_sides(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let sides = document.buildings.iter().flat_map(|b| [(b, "planWidthM", "Plan width Lx", "Grundrissbreite Lx", b.plan_width_m), (b, "planLengthM", "Plan length Ly", "Grundrisslänge Ly", b.plan_length_m)]);
    sides
        .filter(|(.., side)| *side != 0.0 && *side < LEAST_PLAN_SIDE_M)
        .map(|(b, field, en, de, side)| {
            input_error(
                annex,
                "plan",
                &b.id,
                &format!("buildings[id={}].{field}", b.id),
                LocalizedCopy::new(en, de),
                LocalizedCopy::new("Plan dimensions of a building", "Grundrissabmessungen eines Gebäudes"),
                LocalizedCopy::new(format!("{en} = {side} m cannot be the side of a building."), format!("{de} = {side} m kann keine Gebäudeseite sein.", side = semio_s_plugin_norm_compliance::german_number(side))),
                LocalizedCopy::new("Enter the plan dimension in metres.", "Grundrissabmessung in Metern eingeben."),
            )
        })
        .collect()
}

/// 🔩 One failing check per reinforced concrete member that carries a steel section class.
fn steel_classes_on_concrete(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let members = document.buildings.iter().flat_map(|b| b.members.iter().map(move |m| (b, m)));
    members
        .filter(|(_, m)| m.material == StructuralMaterial::Rc && m.steel_section_class != 0)
        .map(|(b, m)| {
            input_error(
                annex,
                "steelClass",
                &b.id,
                &format!("buildings[id={}].members[id={}].steelSectionClass", b.id, m.id),
                LocalizedCopy::new("Steel section class", "Stahl-Querschnittsklasse"),
                LocalizedCopy::new("No steel section class on a reinforced concrete member", "Keine Stahl-Querschnittsklasse an einem Stahlbetonbauteil"),
                LocalizedCopy::new(format!("The member {} is of reinforced concrete but has the steel section class {}.", m.id, m.steel_section_class), format!("Das Bauteil {} ist aus Stahlbeton, hat aber die Stahl-Querschnittsklasse {}.", m.id, m.steel_section_class)),
                LocalizedCopy::new("Clear the steel section class or correct the material.", "Stahl-Querschnittsklasse leeren oder den Werkstoff berichtigen."),
            )
        })
        .collect()
}

/// 🎯️ One failing check per storey and direction whose centres of mass and stiffness lie more than half the plan side apart: the edge element would then lie farther from the centre of mass than the plan is long (x > L_e).
fn centres_beyond_plan(document: &En1998Snapshot, annex: AnnexChoice) -> Vec<CheckResult> {
    let mut out = Vec::new();
    for building in document.buildings.iter().filter(|b| b.plan_width_m > 0.0 && b.plan_length_m > 0.0) {
        for storey in &building.storeys {
            let (cs_x, cs_y, _) = wall_plan::stiffness_centre_of(&building.members, storey);
            for (field, side, offset) in [("centreOfMassXM", building.plan_width_m, (storey.centre_of_mass_x_m - cs_x).abs()), ("centreOfMassYM", building.plan_length_m, (storey.centre_of_mass_y_m - cs_y).abs())] {
                if offset <= 0.5 * side * (1.0 + 1e-9) {
                    continue;
                }
                out.push(input_error(
                    annex,
                    "centre",
                    &building.id,
                    &format!("buildings[id={}].storeys[id={}].{field}", building.id, storey.id),
                    LocalizedCopy::new("Centre of mass", "Massenmittelpunkt"),
                    LocalizedCopy::new("Centres of mass and stiffness within the plan", "Massen- und Steifigkeitsmittelpunkt innerhalb des Grundrisses"),
                    LocalizedCopy::new(
                        format!("The centres of mass and stiffness are {offset:.3} m apart, more than half the plan side of {side:.3} m."),
                        format!("Massen- und Steifigkeitsmittelpunkt liegen {} m auseinander, mehr als die halbe Grundrissseite von {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{offset:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{side:.3}"))),
                    ),
                    LocalizedCopy::new("Correct the centre of mass, the centre of stiffness or the plan dimensions.", "Massenmittelpunkt, Steifigkeitsmittelpunkt oder Grundrissabmessungen berichtigen."),
                ));
            }
        }
    }
    out
}
