//! 🧯️ No entry, however wrong, makes a check look met, print a number that is none or name a field of the document: every number of every row is set to zero, below zero and far too large, and every shape that cannot be built fails under its own fields.

use crate::senseless_values::{prints_no_number, senseless};
use crate::input_bounds::area_of_dimensions;
use super::decimal_signs_tests::{field_names, internal_names};
use crate::{check_full_steel_structure, declared_bounds, En1993Units};
use semio_s_artifact_norm_en1993_model::{En1993Snapshot, SectionKind};
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::incremental_evaluation::{evaluate_units, owned, UnitSource};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};

const SCHEMA: &str = include_str!("../../../../📸️snapshot/🔣️.json");

/// 🧮️ The rows of the full showcase by unit, so that one edit evaluates only the units that read it.
struct Edited {
    tree: Value,
    rows: HashMap<String, Vec<CheckResult>>,
    checks: HashMap<(String, String), Vec<CheckResult>>,
}

impl Edited {
    fn new() -> Self {
        let mut document = full_showcase();
        if document.frame_actions.is_empty() {
            document.frame_actions = En1993Snapshot::frame_cases_showcase().frame_actions;
        }
        let rows: HashMap<_, _> = En1993Units::units(&document).into_iter().map(|unit| (format!("{:?}", unit.id), unit.execute(&document))).collect();
        let mut checks: HashMap<_, Vec<CheckResult>> = HashMap::new();
        for check in rows.values().flatten() {
            checks.entry((check.id.clone(), check.subject.entity_id.clone())).or_default().push(check.clone());
        }
        Self { tree: serde_json::to_value(document).expect("document"), rows, checks }
    }

    fn with(&self, edits: &[(String, String, Value)]) -> Vec<CheckResult> {
        let mut tree = self.tree.clone();
        let mut paths = Vec::new();
        for (collection, field, value) in edits {
            for (index, row) in tree[collection.as_str()].as_array_mut().expect("rows").iter_mut().enumerate() {
                row[field.as_str()] = value.clone();
                paths.push(format!("{collection}.{index}.{field}"));
            }
        }
        let document: En1993Snapshot = serde_json::from_value(tree).expect("document");
        En1993Units::units(&document).into_iter().flat_map(|unit| self.rows.get(&format!("{:?}", unit.id)).filter(|_| !paths.iter().any(|path| unit.reads.covers(path))).cloned().unwrap_or_else(|| unit.execute(&document))).collect()
    }
}

/// 🔢️ Collection, definition and name of every number of a row.
fn numbers() -> Vec<(String, String, String)> {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let mut found = Vec::new();
    for (collection, property) in schema["properties"].as_object().expect("collections") {
        let Some(row) = property["items"]["$ref"].as_str().and_then(|reference| reference.rsplit('/').next()) else { continue };
        found.extend(schema["$defs"][row]["properties"].as_object().expect("fields").iter().filter(|(_, shape)| shape["type"] == "number").map(|(field, _)| (collection.clone(), row.to_owned(), field.clone())));
    }
    found
}

fn in_parallel<T: Sync>(items: &[T], fault: &(dyn Fn(&T) -> Vec<String> + Sync)) -> Vec<String> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    std::thread::scope(|scope| {
        let runs: Vec<_> = items.chunks(items.len().div_ceil(workers).max(1)).map(|part| scope.spawn(move || part.iter().flat_map(fault).collect::<Vec<_>>())).collect();
        runs.into_iter().flat_map(|run| run.join().expect("worker")).collect()
    })
}

fn about_entries(check: &CheckResult) -> bool {
    ["en1993.input.", "en1993.integrity.", "en1993.unchecked."].iter().any(|family| check.id.starts_with(family))
}

#[test]
fn no_number_of_any_row_makes_a_check_print_no_number_or_a_negative_utilisation() {
    let base = Edited::new();
    let mut edits: Vec<Vec<(String, String, Value)>> = numbers().into_iter().flat_map(|(collection, _, field)| [0.0, -1.0, 1.0e6].map(|value| vec![(collection.clone(), field.clone(), json!(value))])).collect();
    let mut whole: HashMap<String, Vec<(String, String, Value)>> = HashMap::new();
    for (collection, _, field) in numbers() {
        whole.entry(collection.clone()).or_default().push((collection, field, json!(0.0)));
    }
    edits.extend(whole.into_values());
    edits.push(["phi", "loadFactor", "flangeThickness", "railInertia"].map(|field| ("craneRunways".to_owned(), field.to_owned(), json!(0.0))).to_vec());
    assert!(edits.len() > 1_200, "{} edits", edits.len());
    let mut names = BTreeSet::new();
    field_names(&base.tree, &mut names);
    let found = in_parallel(&edits, &|edit| {
        let checks = base.with(edit);
        let changed = checks.iter().filter(|check| base.checks.get(&(check.id.clone(), check.subject.entity_id.clone())).is_none_or(|before| !before.contains(check)));
        let named: BTreeSet<String> = changed.flat_map(|check| internal_names(check, &names)).collect();
        checks.iter().filter(|check| senseless(check) || [&check.title.en, &check.explanation.en, &check.explanation.de].iter().any(|text| prints_no_number(text))).map(|check| format!("{:?}: {} {} {}", edit.first(), check.id, check.utilization, check.explanation.en)).chain(named).collect()
    });
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn a_check_that_reads_an_entry_outside_its_bound_says_so_and_stays_open() {
    let base = Edited::new();
    let edits: Vec<(String, String, f64)> = numbers().into_iter().flat_map(|(collection, definition, field)| {
        let bound = declared_bounds().into_iter().find(|bound| bound.definition == definition && bound.field == field);
        bound.into_iter().flat_map(move |bound| [Some(-1.0), bound.positive.then_some(0.0), bound.maximum.map(|most| most + 0.5)].into_iter().flatten().map({ let (collection, field) = (collection.clone(), field.clone()); move |value| (collection.clone(), field.clone(), value) }).collect::<Vec<_>>())
    }).collect();
    assert!(edits.len() > 400, "{} edits", edits.len());
    let found = in_parallel(&edits, &|(collection, field, value)| {
        let after = base.with(&[(collection.clone(), field.clone(), json!(value))]);
        let silent = after.iter().filter(|check| !about_entries(check) && !matches!(check.status, CheckStatus::Fail | CheckStatus::NotApplicable)).filter(|check| {
            let same = base.checks.get(&(check.id.clone(), check.subject.entity_id.clone())).into_iter().flatten().any(|before| (before.utilization, before.computed.value, before.limit.value) == (check.utilization, check.computed.value, check.limit.value));
            !same && !(check.status == CheckStatus::UnverifiedBasis && check.remedies.iter().any(|r| r.target.path.ends_with(&format!("].{field}")) && check.explanation.en.contains(&r.target.label.en) && check.explanation.de.contains(&r.target.label.de)))
        });
        silent.map(|check| format!("{collection}.{field} = {value}: {} {:?} {}", check.id, check.status, check.utilization)).collect()
    });
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn only_a_number_that_is_none_counts_as_one() {
    for text in ["σ_oz=NaN MPa", "Hertz inf MPa", "x=-inf", "NaN", "(inf)"] {
        assert!(prints_no_number(text), "{text}");
    }
    for text in ["γ_G,inf=1.00", "ndp.en1990.gG_inf.str.A1", "information", "Einfluss", "σ=1.0 MPa"] {
        assert!(!prints_no_number(text), "{text}");
    }
}

fn entry_failures(report: &CheckReport) -> Vec<&str> {
    report.checks.iter().filter(|check| check.id.starts_with("en1993.input.") && check.status == CheckStatus::Fail).map(|check| check.id.as_str()).collect()
}

/// 📐️ A flange as thick as half the depth, a depth or a width with a slipped comma: the plates no longer fit, one row names their fields and no check of a member with this section counts.
#[test]
fn a_section_that_cannot_be_built_fails_under_its_own_fields_and_opens_the_checks_of_its_members() {
    let base = En1993Snapshot::compliant_heb240_frame();
    assert_eq!(entry_failures(&check_full_steel_structure(&base)), Vec::<&str>::new());
    let id = base.sections[0].id.clone();
    type Slip = fn(&mut semio_s_artifact_norm_en1993_model::SteelSection);
    let slips: [(&str, Slip); 6] = [("depth", |s| s.tf = 0.13), ("depth", |s| s.tf = 0.17), ("depth", |s| s.tf = 1.7), ("depth", |s| s.h = 0.024), ("width", |s| s.b = 0.024), ("width", |s| s.tw = 0.24)];
    for (side, slip) in slips {
        let mut document = base.clone();
        slip(&mut document.sections[0]);
        let report = check_full_steel_structure(&document);
        assert_eq!(entry_failures(&report), [format!("en1993.input.sections.{id}.shape.{side}")], "{:?}", document.sections[0]);
        let members: Vec<&str> = document.members.iter().filter(|m| m.section_id == id).map(|m| m.id.as_str()).collect();
        let counted: Vec<&str> = report.checks.iter().filter(|c| !about_entries(c) && members.contains(&c.subject.entity_id.as_str()) && !matches!(c.status, CheckStatus::Fail | CheckStatus::NotApplicable) && !c.explanation.en.contains("not possible")).map(|c| c.id.as_str()).collect();
        assert_eq!(counted, Vec::<&str>::new());
        assert_eq!(evaluate_units::<En1993Units>(&document), owned::<En1993Units>(&document, report));
    }
}

#[test]
fn every_kind_of_section_knows_when_its_walls_do_not_fit() {
    for kind in [SectionKind::RolledI, SectionKind::WeldedI, SectionKind::Hss, SectionKind::Chs, SectionKind::Angle] {
        let mut document = En1993Snapshot::compliant_heb240_frame();
        document.sections[0].kind = kind;
        for (wall, builds) in [(0.01, true), (0.25, false)] {
            (document.sections[0].tw, document.sections[0].tf) = (wall, wall);
            assert_eq!(!entry_failures(&check_full_steel_structure(&document)).iter().any(|id| id.contains(".shape.")), builds, "{kind:?} with walls of {wall} m");
        }
    }
}

/// 🛢️ A course at or above the liquid level compares nothing and says why; below it the thickness is required.
#[test]
fn a_tank_course_above_the_liquid_compares_nothing_and_says_so() {
    let mut document = full_showcase();
    let level = document.silo_shells.iter().find(|s| s.liquid_height > 0.0).expect("a tank").liquid_height;
    for (elevation, dry) in [(0.0, false), (level / 2.0, false), (level, true), (level * 10.0, true), (1.0e6, true)] {
        document.silo_shells.iter_mut().for_each(|s| s.course_elevation = elevation);
        let report = check_full_steel_structure(&document);
        let row = report.checks.iter().find(|c| c.id.starts_with("en1993.4-2.6.")).expect("the course");
        assert_eq!((row.status == CheckStatus::NotApplicable, row.rated_utilisation().is_none()), (dry, dry), "h = {elevation} m");
        assert_eq!((row.explanation.en.contains("above the liquid level"), row.explanation.de.contains("über dem Flüssigkeitsspiegel")), (dry, dry), "h = {elevation} m");
        assert_eq!(evaluate_units::<En1993Units>(&document), owned::<En1993Units>(&document, report));
    }
}

fn area_rows(document: &En1993Snapshot) -> Vec<CheckResult> {
    check_full_steel_structure(document).checks.into_iter().filter(|c| c.id.starts_with("en1993.input.sections.") && c.id.ends_with(".area")).collect()
}

/// 📐️ The entered area of every section of the catalogue and of the shipped documents agrees with its plates within 0.5 %, far inside the 5 % that raise the question.
#[test]
fn the_area_of_every_known_section_agrees_with_its_plates() {
    let shipped = [full_showcase(), En1993Snapshot::compliant_heb240_frame(), En1993Snapshot::noncompliant_overloaded_frame(), En1993Snapshot::special_parts_showcase(), En1993Snapshot::frame_portal_showcase(), En1993Snapshot::frame_cases_showcase()];
    for document in &shipped {
        assert_eq!(area_rows(document), Vec::new());
    }
    let sections: Vec<_> = semio_s_artifact_norm_en1993_model::rolled_heb_catalogue().into_iter().chain(shipped.into_iter().flat_map(|d| d.sections)).collect();
    for s in &sections {
        let (least, most) = area_of_dimensions(s).expect("a section that can be built");
        assert!(s.area >= least * 0.995 && s.area <= most * 1.005, "{}: {} against {least} to {most}", s.designation, s.area);
    }
    assert!(sections.len() >= 10, "{}", sections.len());
}

/// 📐️ A flange of 100 mm for 10 mm fits into the outline but not to the entered area: the row warns with both numbers, fails nothing and leaves the checks of the member as they are.
#[test]
fn a_wrong_plate_that_still_fits_raises_a_question_with_both_areas() {
    let base = En1993Snapshot::compliant_heb240_frame();
    let mut document = base.clone();
    document.sections[0].tf = 0.1;
    document.sections[0].r = 0.0;
    let rows = area_rows(&document);
    assert_eq!(rows.iter().map(|r| r.status).collect::<Vec<_>>(), [CheckStatus::Warning]);
    assert!(rows[0].explanation.en.contains("106.0 cm²") && rows[0].explanation.en.contains("484.0 cm²"), "{}", rows[0].explanation.en);
    assert!(rows[0].explanation.de.contains("106,0 cm²") && rows[0].explanation.de.contains("484,0 cm²"), "{}", rows[0].explanation.de);
    assert_eq!((rows[0].rated_utilisation(), rows[0].remedies.iter().any(|r| r.applicable)), (None, false));
    let report = check_full_steel_structure(&document);
    assert_eq!(entry_failures(&report), Vec::<&str>::new());
    assert_eq!(evaluate_units::<En1993Units>(&document), owned::<En1993Units>(&document, report));
    for (factor, asks) in [(1.04, false), (0.96, false), (1.06, true), (0.94, true)] {
        let mut document = base.clone();
        document.sections[0].area *= factor;
        assert_eq!(!area_rows(&document).is_empty(), asks, "area times {factor}");
    }
}
