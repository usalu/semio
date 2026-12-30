use super::*;
use semio_s_plugin_norm_compliance::{AnnexChoice, CheckStatus};

#[test]
fn the_editor_and_viewer_workspaces_hold_every_signature_window_once() {
    for viewer in [false, true] {
        let roles = workspace(viewer).roles();
        for role in SIGNATURE_ROLES {
            assert_eq!(roles.iter().filter(|candidate| **candidate == role).count(), 1, "{role} once in viewer={viewer}");
        }
    }
}

#[test]
fn the_viewer_drops_the_inspector_and_the_outliner() {
    let roles = workspace(true).roles();
    assert!(!roles.contains(&"properties") && !roles.contains(&"outliner"));
}

#[test]
fn the_window_ids_and_body_keys_follow_the_variant() {
    assert_eq!(workspace(false).window_id(ROLE_STOREY_STACK), "norm-en1998-storey-stack");
    assert_eq!(blocks::body_key(VARIANT, false, ROLE_STOREY_STACK), "norm.en1998.play.storey-stack");
    assert_eq!(signature_window_definitions().len(), SIGNATURE_ROLES.len());
}

#[test]
fn a_storey_status_is_pass_up_to_the_limit_and_fail_above_without_a_limit_none() {
    assert_eq!(storey_stack::ratio_status(5.0, 10.0), Some((CheckStatus::Pass, 0.5)));
    assert_eq!(storey_stack::ratio_status(10.0, 10.0).map(|status| status.0), Some(CheckStatus::Pass));
    assert_eq!(storey_stack::ratio_status(12.0, 10.0).map(|status| status.0), Some(CheckStatus::Fail));
    assert_eq!(storey_stack::ratio_status(1.0, 0.0), None);
}

#[test]
fn the_storey_stack_shows_the_combined_shears_of_the_modal_analysis_and_not_the_sums_of_the_forces() {
    use semio_s_artifact_norm_en1998_scene::response::{respond, site};
    let mut document = semio_s_artifact_norm_en1998_model::En1998Snapshot::compliant_de_office();
    document.buildings[0].analysis_method = semio_s_artifact_norm_en1998_model::AnalysisMethodChoice::Mrs;
    document.buildings[0].storeys.iter_mut().for_each(|storey| (storey.stiffness_x, storey.stiffness_y) = (2.0e8, 2.0e8));
    let systems = respond(&site(&document), &document.buildings[0]).systems;
    let shown = storey_stack::direction_shears(&systems);
    assert_eq!(shown.len(), systems.len());
    for (system, (direction, shears)) in systems.iter().zip(&shown) {
        assert_eq!((direction.as_str(), shears), (if system.along_y { "y" } else { "x" }, &system.shears));
        assert!(shears[0] > 0.0 && shears[0] < system.forces.iter().sum::<f64>() * (1.0 - 1.0e-6), "{direction}");
    }
}

#[test]
fn the_row_paths_name_storeys_and_members_by_id() {
    assert_eq!(storey_stack::storey_path("B1", "S1", "heightM"), "buildings[id=B1].storeys[id=S1].heightM");
    assert_eq!(elements::member_path("B1", "M1", "rho"), "buildings[id=B1].members[id=M1].rho");
}

#[test]
fn the_spectrum_choices_cover_the_grounds_the_standard_names() {
    assert_eq!(design_spectrum::ground_options().len(), 5);
    assert_eq!(design_spectrum::importance_options().len(), 4);
    assert_eq!(design_spectrum::combination_options().len(), 6);
    assert_eq!(blocks::token(&semio_s_artifact_norm_en1998_model::DeGroundCombo::AR), "A-R");
    let _ = AnnexChoice::En;
}
