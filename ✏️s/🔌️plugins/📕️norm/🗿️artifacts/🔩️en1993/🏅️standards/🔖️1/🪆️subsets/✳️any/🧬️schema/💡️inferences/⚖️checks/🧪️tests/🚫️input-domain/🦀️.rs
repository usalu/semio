//! 🚫️ Input domain vectors: every case sets one faulty input on the full showcase and expects the check that names the field; the expectations are language-neutral in `🔣️.json`.

use crate::check_full_steel_structure;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;
use semio_s_artifact_norm_en1993_showcase::full_showcase;
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus};
use serde_json::Value;

const VECTORS: &str = include_str!("🔣️.json");

fn find<'a>(report: &'a CheckReport, id: &str) -> Option<&'a CheckResult> {
    report.checks.iter().find(|c| c.id == id)
}

fn text<'a>(case: &'a Value, key: &str) -> &'a str {
    case[key].as_str().unwrap_or_else(|| panic!("{key} of {case}"))
}

fn status(case: &Value) -> CheckStatus {
    match text(case, "status") {
        "fail" => CheckStatus::Fail,
        "unverifiedBasis" => CheckStatus::UnverifiedBasis,
        "notApplicable" => CheckStatus::NotApplicable,
        other => panic!("status {other} of {case}"),
    }
}

fn apply(base: &Value, case: &Value) -> En1993Snapshot {
    let mut tree = base.clone();
    let row = tree[text(case, "collection")].as_array_mut().and_then(|rows| rows.iter_mut().find(|r| r["id"] == case["row"])).unwrap_or_else(|| panic!("row of {case}"));
    for (leaf, value) in case["set"].as_object().expect("set") {
        let slot = row.get_mut(leaf).unwrap_or_else(|| panic!("{leaf} of {case}"));
        *slot = value.clone();
    }
    serde_json::from_value(tree).unwrap_or_else(|e| panic!("{case}: {e}"))
}

#[test]
fn every_faulty_input_is_reported_and_names_its_field() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let document = full_showcase();
    let base = serde_json::to_value(&document).expect("showcase");
    let before = check_full_steel_structure(&document);
    let cases = vectors["cases"].as_array().expect("cases");
    assert!(!cases.is_empty());
    let mut wrong = Vec::new();
    for case in cases {
        let (id, leaf) = (text(case, "check"), text(case, "leaf"));
        let report = check_full_steel_structure(&apply(&base, case));
        let Some(check) = find(&report, id) else {
            wrong.push(format!("{}: {id} is missing", text(case, "name")));
            continue;
        };
        let earlier = find(&before, id);
        let good = check.status == status(case) && if id.contains(".unchecked.") {
            earlier.is_none_or(|e| e.explanation != check.explanation)
        } else {
            let said = |label: &semio_s_plugin_norm_compliance::LocalizedCopy| check.explanation.en.contains(&label.en) && check.explanation.de.contains(&label.de);
            earlier.is_none() && check.remedies.iter().any(|r| r.target.path.ends_with(&format!("].{leaf}")) && !r.action.en.is_empty() && !r.action.de.is_empty() && (!id.contains(".input.") || said(&r.target.label)))
        };
        if !good {
            wrong.push(format!("{}: {id} is {:?} with {:?}", text(case, "name"), check.status, check.explanation.en));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_forgotten_entry_never_makes_a_check_pass_and_never_hides_a_failure() {
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let base = serde_json::to_value(full_showcase()).expect("showcase");
    let ids = |case: &Value, key: &str| case[key].as_array().into_iter().flatten().map(|id| id.as_str().expect("id").to_owned()).collect::<Vec<_>>();
    let mut wrong = Vec::new();
    let mut opened = 0;
    for case in vectors["cases"].as_array().expect("cases").iter().filter(|case| case.get("opens").is_some()) {
        let (name, leaf) = (text(case, "name"), format!("].{}", text(case, "leaf")));
        let report = check_full_steel_structure(&apply(&base, case));
        for check in ids(case, "opens").iter().filter_map(|id| find(&report, id)) {
            opened += 1;
            let named = check.remedies.iter().any(|r| r.target.path.ends_with(&leaf));
            if !(check.status == CheckStatus::Fail || check.status == CheckStatus::UnverifiedBasis && named) {
                wrong.push(format!("{name}: {} is {:?}", check.id, check.status));
            }
        }
        for id in ids(case, "fails") {
            if find(&report, &id).is_none_or(|check| check.status != CheckStatus::Fail) {
                wrong.push(format!("{name}: {id} no longer fails"));
            }
        }
    }
    assert!(opened > 40, "{opened} checks opened");
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn complete_rows_have_no_input_failure() {
    let incomplete = |document: &En1993Snapshot| check_full_steel_structure(document).checks.into_iter().filter(|c| c.id.starts_with("en1993.input.")).map(|c| (c.id, c.status)).collect::<Vec<_>>();
    assert!(incomplete(&En1993Snapshot::compliant_heb240_frame()).iter().all(|(_, status)| *status != CheckStatus::Fail));
    assert_eq!(incomplete(&full_showcase()), [("en1993.input.fastenedJoints.fastened-1.fastener".to_owned(), CheckStatus::UnverifiedBasis)], "the screws have no shear resistance of their own, only bearing is checked");
}

#[test]
fn the_pipe_of_the_showcase_is_checked_for_shell_buckling() {
    let report = check_full_steel_structure(&full_showcase());
    for id in ["en1993.1-6.8.5.x.pipe-1", "en1993.1-6.8.5.theta.pipe-1", "en1993.1-6.8.5.tau.pipe-1", "en1993.1-6.D.ext.pipe-1"] {
        assert!(find(&report, id).is_some_and(|c| c.utilization.is_finite() && c.utilization > 0.0), "{id}");
    }
}

#[test]
fn a_built_up_member_is_unstable_once_the_two_load_ratios_add_up_to_one() {
    let mut document = full_showcase();
    let (e, l) = (210.0e9_f64, document.members.iter().find(|m| m.id == document.built_up_members[0].member_id).expect("member").length);
    let row = &mut document.built_up_members[0];
    let (a_ch, i_ch, h0, a) = (row.chord_area, row.chord_inertia, row.chord_distance, row.panel_spacing);
    let i1 = 0.5 * h0 * h0 * a_ch + 2.0 * i_ch;
    let lambda = l / (i1 / (2.0 * a_ch)).sqrt();
    let mu = if lambda >= 150.0 { 0.0 } else if lambda <= 75.0 { 1.0 } else { 2.0 - lambda / 75.0 };
    let pi2 = std::f64::consts::PI.powi(2);
    let n_cr = pi2 * e * (0.5 * h0 * h0 * a_ch + 2.0 * mu * i_ch) / (l * l);
    let battens = f64::from(row.planes.max(1)) * row.batten_inertia;
    let s_v = (24.0 * e * i_ch / (a * a * (1.0 + 2.0 * i_ch / battens * h0 / a))).min(2.0 * pi2 * e * i_ch / (a * a));
    let limit = 1.0 / (1.0 / n_cr + 1.0 / s_v);
    let load = 0.5 * (limit + n_cr.min(s_v));
    assert!(load > limit && load < n_cr && load < s_v, "each ratio alone stays below one");
    row.design_axial = load;
    let report = check_full_steel_structure(&document);
    let check = find(&report, "en1993.1-1.6.4.chord.built-up-1").expect("chord check");
    assert_eq!(check.status, CheckStatus::Fail);
    assert!((check.utilization - load / limit).abs() < 1e-6 * check.utilization, "{} against {}", check.utilization, load / limit);
    assert!(!check.remedies.is_empty());
}

#[test]
fn a_plate_whose_joint_carries_no_force_says_so() {
    let mut document = full_showcase();
    let id = document.joint_plates.iter().find(|p| p.role == "webCover").expect("web cover").joint_id.clone();
    let joint = document.joints.iter_mut().find(|j| j.id == id).expect("joint");
    joint.actions.clear();
    let report = check_full_steel_structure(&document);
    for plate in document.joint_plates.iter().filter(|p| p.joint_id == id && p.role != "flangeCover") {
        assert_eq!(find(&report, &format!("en1993.1-8.3.6.plate.{}", plate.id)).expect("notice").status, CheckStatus::NotApplicable, "{}", plate.id);
    }
}
