use semio_s_artifact_norm_en1998_mut_buildings_site::BuildingsSiteMutation;
use semio_s_artifact_norm_en1998_mutations::*;
use protocol::{ColdMutation, Mutation};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

fn every_mutation() -> Vec<En1998Mutation> {
    semio_s_artifact_norm_en1998_mutations_demo::demo_mutation_cases()
}

#[semio_framework_async_macros::async_test]
async fn every_variant_has_diff_and_inverse() {
    let base = semio_s_artifact_norm_en1998_mutations_demo::demo_mutation_base();
    for mutation in every_mutation() {
        let _ = mutation.diff(&base);
        let _ = mutation.inverse(&base).expect("valid retained mutation inverse fixture");
    }
}

#[semio_framework_async_macros::async_test]
async fn change_site_s_ap_r_applies_plateau_acceleration() {
    let base = En1998Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De);
    let mut site = base.site.clone();
    site.s_ap_r = 2.0;
    let mutation = En1998Mutation::BuildingsSite(BuildingsSiteMutation::ChangeSiteSApR(semio_s_artifact_norm_en1998_mut_buildings_site::change_site_s_ap_r::ChangeSiteSApR { new_s_ap_r: 2.0 }));
    let outcome = mutation.diff(&base);
    let applied = protocol::apply_diff_cold(outcome.diff(), &base).expect("apply");
    assert_eq!(applied.site.s_ap_r, 2.0);
}

fn leaf_templates(prefix: &str, value: &semio_framework_value::DslValue, out: &mut Vec<String>) {
    match value {
        semio_framework_value::DslValue::Object(entries) => {
            for (key, child) in entries {
                let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                leaf_templates(&path, child, out);
            }
        }
        semio_framework_value::DslValue::Array(items) => {
            for item in items {
                leaf_templates(&format!("{prefix}[]"), item, out);
            }
        }
        _ => out.push(prefix.to_string()),
    }
}

#[semio_framework_async_macros::async_test]
async fn every_editable_leaf_has_a_set_field_rule() {
    let tree = semio_framework_value::ToValue::to_value(&En1998Snapshot::compliant_de_multipart());
    let mut leaves = Vec::new();
    leaf_templates("", &tree, &mut leaves);
    leaves.sort();
    leaves.dedup();
    let missing: Vec<&String> = leaves
        .iter()
        .filter(|path| !path.ends_with(".id") && !path.contains("variables[]"))
        .filter(|path| !EDIT_RULES.set_field.iter().any(|rule| rule.path == path.as_str()))
        .collect();
    assert!(missing.is_empty(), "leaves without a set-field rule: {missing:?}");
}

#[semio_framework_async_macros::async_test]
async fn every_set_field_rule_names_a_catalogued_kind() {
    for rule in EDIT_RULES.set_field {
        assert!(KINDS.contains(&rule.kind), "rule {} names unknown kind {}", rule.path, rule.kind);
    }
}

#[semio_framework_async_macros::async_test]
async fn tank_shell_evidence_events_apply_and_reverse_in_order() {
    use semio_s_artifact_norm_en1998_model::{En1998TankShellAssessment, En1998TankShellSection};
    use semio_s_artifact_norm_en1998_mut_silos_tanks_tank::{shell_events::*, SilosTanksTankMutation as Tank};
    let mut snapshot = En1998Snapshot::full_showcase();
    let tank_id = snapshot.tanks[0].id.clone();
    let assessment = En1998TankShellAssessment { id: "shell-1".into(), tank_id: tank_id.clone(), scope: "cylindrical-steel".into(), height_m: 10.0, roster_source: String::new(), sections: vec![] };
    let section = |id: &str, bottom_m, top_m| En1998TankShellSection { id: id.into(), bottom_m, top_m, source: "analysis".into(), radius_m: 10.0, thickness_m: 0.01, modulus_pa: 210e9, yield_pa: 235e6, min_pressure_pa: 0.0, max_pressure_pa: 50000.0, quality: "normal".into(), elastic_demand_pa: 0.0, plastic_demand_pa: 0.0, elastic_coverage_source: "full course".into() };
    let events = vec![
        Tank::OpenTankShellAssessment(OpenTankShellAssessment { index: None, assessment }),
        Tank::DocumentTankShellSection(DocumentTankShellSection { assessment_id: "shell-1".into(), index: None, section: section("base", 0.0, 5.0) }),
        Tank::DocumentTankShellSection(DocumentTankShellSection { assessment_id: "shell-1".into(), index: None, section: section("upper", 5.0, 10.0) }),
        Tank::RecordTankShellBasis(RecordTankShellBasis { assessment_id: "shell-1".into(), tank_id, scope: "unconfirmed".into(), height_m: 10.0 }),
        Tank::RecordTankShellRosterEvidence(RecordTankShellRosterEvidence { assessment_id: "shell-1".into(), source: "drawing".into() }),
        Tank::WithdrawTankShellSection(WithdrawTankShellSection { assessment_id: "shell-1".into(), section_id: "base".into() }),
        Tank::DocumentTankShellSection(DocumentTankShellSection { assessment_id: "shell-1".into(), index: Some(0), section: section("base", 0.0, 5.0) }),
        Tank::WithdrawTankShellAssessment(WithdrawTankShellAssessment { assessment_id: "shell-1".into() }),
    ];
    for event in events {
        let event = En1998Mutation::SilosTanksTank(event);
        let before = snapshot.clone();
        let inverse = event.inverse(&before).expect("inverse");
        let after = protocol::apply_diff_cold(event.diff(&before).diff(), &before).expect("event applies");
        let mut restored = after.clone();
        for undo in inverse.into_iter().rev() { restored = protocol::apply_diff_cold(undo.diff(&restored).diff(), &restored).expect("inverse applies"); }
        assert_eq!(restored, before);
        snapshot = after;
    }
    assert!(snapshot.tank_shell_assessments.is_empty());
}

/// 🛣️ The browser route opens `seismic-multipart` and expects the outcome rows of this fixture, so both must hold the same document.
/// @see 🧪️tests/🚦️check-outcome-en1998-1/🥒️.feature
#[semio_framework_async_macros::async_test]
async fn the_route_fixture_starts_from_the_example_the_route_opens() {
    let example = semio_s_artifact_norm_en1998_io::text::snapshot::decode_en1998_dsl(include_str!("../../../../🖼️assets/🏢️seismic-multipart/🏢️seismic-multipart/🗣️.dsl.semio")).expect("example decodes");
    let fixture: En1998Snapshot = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/✏️change-silo-content-qk-n/✅apply/🔣️.before.json")).unwrap();
    assert!(fixture == example);
}

/// 🚫️ Replays the shared refusal vectors: production refuses each value the wire schema forbids and applies its accepted neighbour.
/// @see 🧬️schema/🛢️tank/🧱️shell-coverage/🧪️tests/🚫️limits.json
#[semio_framework_async_macros::async_test]
async fn tank_shell_evidence_events_apply_the_limits_of_the_wire_schema() {
    use semio_s_artifact_norm_en1998_model::En1998TankShellAssessment;
    use semio_s_artifact_norm_en1998_mut_silos_tanks_tank::{shell_events::*, SilosTanksTankMutation as Tank};
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../🛢️tank/🧱️shell-coverage/🧪️tests/🚫️limits.json")).unwrap();
    let mut base = En1998Snapshot::full_showcase();
    base.tank_shell_assessments = vec![En1998TankShellAssessment { id: "a".into(), tank_id: "t".into(), scope: "unconfirmed".into(), height_m: 12.0, roster_source: String::new(), sections: vec![] }];
    for limit in vectors["limits"].as_array().unwrap() {
        let name = limit["event"].as_str().unwrap();
        let pointer: String = limit["path"].as_array().unwrap().iter().map(|key| format!("/{}", key.as_str().unwrap())).collect();
        for (list, accepted) in [("refused", false), ("accepted", true)] {
            for value in limit[list].as_array().unwrap() {
                let mut wire = vectors["events"][name].clone();
                *wire.pointer_mut(&pointer).unwrap() = value.clone();
                let event = En1998Mutation::SilosTanksTank(match name {
                    "open" => Tank::OpenTankShellAssessment(serde_json::from_value::<OpenTankShellAssessment>(wire).unwrap()),
                    "document" => Tank::DocumentTankShellSection(serde_json::from_value::<DocumentTankShellSection>(wire).unwrap()),
                    _ => Tank::RecordTankShellBasis(serde_json::from_value::<RecordTankShellBasis>(wire).unwrap()),
                });
                let label = format!("{} {name}{pointer}={value}", limit["kind"]);
                let outcome = event.diff(&base);
                let codes: Vec<&str> = outcome.messages().iter().map(|message| message.code.0.as_str()).collect();
                assert_eq!(codes, if accepted { vec![] } else { vec![vectors["code"].as_str().unwrap()] }, "{label}");
                assert_eq!(event.inverse(&base).unwrap().is_empty(), !accepted, "{label}");
                if !accepted { assert_eq!(protocol::apply_diff_cold(outcome.diff(), &base).unwrap(), base, "{label}"); }
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn tank_shell_inspector_seeds_and_records_basis_and_course_edits() {
    use semio_framework_value::ToValue;
    use semio_s_plugin_norm_app_surface::NormEdit;
    let mut snapshot = En1998Snapshot::full_showcase();
    let edits = vec![
        NormEdit::InsertItem { path: "tankShellAssessments".into(), index: 0, value: None },
        NormEdit::SetField { path: "tankShellAssessments[0].scope".into(), value: "cylindrical-steel".to_string().to_value() },
        NormEdit::SetField { path: "tankShellAssessments[0].rosterSource".into(), value: "drawing".to_string().to_value() },
        NormEdit::InsertItem { path: "tankShellAssessments[0].sections".into(), index: 0, value: None },
        NormEdit::SetField { path: "tankShellAssessments[0].sections[0].thicknessM".into(), value: 0.012_f64.to_value() },
    ];
    for edit in edits {
        let mutations = resolve_edit(&snapshot, &edit).expect("inspector edit resolves");
        assert_eq!(mutations.len(), 1);
        snapshot = protocol::apply_diff_cold(mutations[0].diff(&snapshot).diff(), &snapshot).expect("inspector event applies");
    }
    let assessment = &snapshot.tank_shell_assessments[0];
    assert_eq!(assessment.tank_id, snapshot.tanks[0].id);
    assert_eq!(assessment.scope, "cylindrical-steel");
    assert_eq!(assessment.roster_source, "drawing");
    assert_eq!(assessment.sections[0].top_m, snapshot.tanks[0].height_m);
    assert_eq!(assessment.sections[0].thickness_m, 0.012);
    assert_eq!(assessment.sections[0].quality, "unconfirmed");
}
