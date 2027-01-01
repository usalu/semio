//! 🧪️ The viewer renders both windows and declares nothing that writes.

use super::*;
use semio_ui_locale::Locale;

#[test]
fn linear_idle_preview_is_bounded_and_report_uses_the_same_result() {
    use crate::schema::snapshot::{Nest2dLinearElement, Nest2dLinearSnapshot};
    for row in include_str!("🧫️linear-preview.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        let count: usize = fields[0].parse().unwrap();
        let vertices: usize = fields[1].parse().unwrap();
        let expected: bool = fields[2].parse().unwrap();
        let mut document = Nest2dSnapshot::default();
        document.rules.linear = Some(Nest2dLinearSnapshot {
            priority: Default::default(),
            curve: (0..vertices).map(|i| [i as f64 * 2.0, 0.0]).collect(),
            elements: (0..count).map(|i| Nest2dLinearElement { part_id: "beam".into(), copy: i as u32, start: [0.0, 0.0], end: [1.0, 0.0], pinned_distance: None }).collect(),
            gap: 0.0,
        });
        assert_eq!(linear_result(&document).is_some(), expected);
        let rows = report::linear_rows(&document, Locale::En);
        assert_eq!(rows[0].0, if expected { "placed" } else { "phase" });
        if count == 1 && vertices == 2 {
            assert_eq!(rows[0].1[1], "1");
            assert_eq!(rows[1].1[1], "0");
            assert_eq!(rows[2].1[1], "2.0 mm");
            assert_eq!(rows[3].1[1], "1.0 mm");
            assert_eq!(rows[4].1[1], "50.0 %");
        }
    }
}

#[test]
fn both_windows_render_every_example() {
    for document in crate::examples::documents() {
        for body in [layout::BODY, report::BODY] {
            for locale in [Locale::En, Locale::De] {
                semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(render_body(body, &document, locale).expect("renders")).expect("projects");
            }
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<Nest2dViewer>>(create_nest2d_viewer).await;
}

#[test]
fn accepts_a_saved_layout_after_reopen_and_ignores_an_unsealed_or_stale_result() {
    use crate::schema::snapshot::{linear_source_identity, Nest2dLinearElement, Nest2dLinearResultStage, Nest2dLinearSnapshot, Nest2dStoredLinearResult};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/linear-result-wire.json")).unwrap();
    let fixture = &fixture["overIdlePreview"];
    let count = fixture["elements"].as_u64().unwrap() as u32;
    let size = fixture["elementLength"].as_f64().unwrap();
    let gap = fixture["gap"].as_f64().unwrap();
    let plan = Nest2dLinearSnapshot {
        priority: Default::default(),
        curve: vec![[0.0, 0.0], [fixture["targetLength"].as_f64().unwrap(), 0.0]],
        elements: (0..count).map(|copy| Nest2dLinearElement { part_id: "beam".into(), copy, start: [0.0, 0.0], end: [size, 0.0], pinned_distance: None }).collect(),
        gap,
    };
    let source = linear_source_identity(&plan);
    let result = crate::inferences::linear::solve(&plan, &mut || false).unwrap().unwrap();
    assert_eq!(result.placements.len(), count as usize);
    let mut document = Nest2dSnapshot::default();
    document.rules.linear = Some(plan);
    document.linear_stage = Some(Nest2dLinearResultStage {
        run_id: "draft".into(), source: source.clone(), placement_total: count, unplaced_total: 0,
        result: crate::inferences::linear::Nest2dLinearResult { placements: vec![result.placements[0].clone()], unplaced: Vec::new() },
    });
    assert!(linear_result(&document).is_none());
    document.linear_result = Some(Nest2dStoredLinearResult { run_id: "accepted".into(), source, result: result.clone() });
    let text = semio_framework_pack_json::to_json_string(&document);
    let mut reopened: Nest2dSnapshot = semio_framework_pack_json::from_json_str(&text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(linear_result(&reopened).as_deref(), Some(&result));
    assert!(report::linear_rows(&reopened, Locale::En).iter().any(|(id, cells)| id == "placed" && cells[1] == count.to_string()));
    reopened.rules.linear.as_mut().unwrap().gap = fixture["editedGap"].as_f64().unwrap();
    assert!(linear_result(&reopened).is_none());
}
