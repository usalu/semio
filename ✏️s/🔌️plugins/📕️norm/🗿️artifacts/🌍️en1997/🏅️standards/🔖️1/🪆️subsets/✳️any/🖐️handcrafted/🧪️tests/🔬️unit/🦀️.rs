use super::*;
use semio_s_artifact_norm_en1997_model::ApproachChoice;
use semio_s_plugin_norm_compliance::AnnexChoice;

fn document() -> En1997Snapshot {
    En1997Snapshot::example(AnnexChoice::De)
}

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
    assert!(workspace(false).roles().contains(&"properties"));
}

#[test]
fn the_window_ids_and_body_keys_follow_the_variant() {
    assert_eq!(workspace(false).window_id(ROLE_FOOTING), "norm-en1997-footing");
    assert_eq!(blocks::body_key(VARIANT, false, ROLE_FOOTING), "norm.en1997.play.footing");
    assert_eq!(signature_window_definitions().len(), SIGNATURE_ROLES.len());
}

#[test]
fn the_approach_names_its_partial_factor_sets_without_inventing_values() {
    assert_eq!(design_approach::combinations(ApproachChoice::Da2Star)[0].2, "A1 + M1 + R2");
    assert_eq!(design_approach::combinations(ApproachChoice::Da1Str)[0].2, "A1 + M1 + R1");
    assert_eq!(design_approach::combinations(ApproachChoice::Da1Geo)[0].2, "A2 + M2 + R1");
    assert_eq!(blocks::token(&ApproachChoice::Da2Star), "da2Star");
}

#[test]
fn the_soil_log_binds_the_groundwater_grip_and_lists_every_layer_in_its_table_twin() {
    let document = document();
    let log = soil_profile::diagram(&document).expect("soil log");
    assert_eq!(log.id, "soil-profile:log");
    let bound: Vec<String> = log.markers.iter().filter_map(|marker| marker.binding.as_ref().map(|binding| binding.path.clone())).collect();
    assert_eq!(bound, vec!["groundwaterLevel".to_owned()]);
    assert_eq!(soil_profile::layer_path("L1", "gamma"), "layers[id=L1].gamma");
}

#[test]
fn the_contact_pressure_is_trapezoidal_inside_the_kern_and_never_negative() {
    let document = document();
    for footing in &document.footings {
        if let Some((_, contact)) = footing::contact(footing) {
            assert!(contact.q_max_kpa >= contact.q_min_kpa);
            assert!(contact.q_min_kpa >= 0.0);
            assert!(contact.contact_width_m > 0.0);
            assert_eq!(contact.inside_kern, contact.contact_width_m >= footing.width - 1e-9);
        }
    }
}

#[test]
fn the_paths_the_rows_commit_name_rows_by_id() {
    assert_eq!(footing::footing_path("F1", "width"), "footings[id=F1].width");
    assert_eq!(retaining_wall::wall_path("W1", "height"), "retainingWalls[id=W1].height");
}

#[test]
fn the_contact_diagram_mirrors_with_the_load_moment() {
    let mut document = document();
    let footing = &mut document.footings[0];
    footing.load_cases.truncate(1);
    let case = &mut footing.load_cases[0];
    case.vertical_permanent = 1_000_000.0;
    case.vertical_variable = 0.0;
    case.moment_variable = 0.0;
    for eccentricity in [document.footings[0].width / 12.0, document.footings[0].width / 4.0] {
        let moment = 1_000_000.0 * eccentricity;
        document.footings[0].load_cases[0].moment_permanent = moment;
        let positive = footing::diagrams(&document).remove(0);
        document.footings[0].load_cases[0].moment_permanent = -moment;
        let negative = footing::diagrams(&document).remove(0);
        let q_positive = &positive.table_twin.columns[1].values;
        let q_negative = &negative.table_twin.columns[1].values;
        let x_positive = &positive.table_twin.columns[0].values;
        let x_negative = &negative.table_twin.columns[0].values;
        assert!(q_positive[0] < q_positive[1]);
        assert_eq!(q_positive[0], q_negative[1]);
        assert_eq!(q_positive[1], q_negative[0]);
        assert_eq!(x_positive[0], -x_negative[1]);
        assert_eq!(x_positive[1], -x_negative[0]);
    }
}

#[test]
fn a_resultant_outside_the_base_has_no_compressive_contact_solution() {
    let mut document = document();
    let footing = &mut document.footings[0];
    footing.load_cases.truncate(1);
    let case = &mut footing.load_cases[0];
    case.vertical_permanent = 1_000_000.0;
    case.vertical_variable = 0.0;
    case.moment_permanent = 1_000_000.0 * footing.width / 2.0;
    case.moment_variable = 0.0;
    assert!(footing::contact(footing).is_none());
}
