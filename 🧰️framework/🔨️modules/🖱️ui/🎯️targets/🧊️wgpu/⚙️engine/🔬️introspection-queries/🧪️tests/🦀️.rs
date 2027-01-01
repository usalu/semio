use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn clock() -> Option<u64> { Some(1000) }

#[test]
fn resource_generation_rejects_stale_uninitialized_and_closing_windows() {
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("resource-window").unwrap();
    assert!(!ui.accepts_resource_generation("resource-window", 0));
    assert!(!ui.accepts_resource_generation("missing", 7));
    {
        let window = ui.windows.get_token_mut(surface).unwrap();
        window.presented_ready = true;
        window.presented_accessibility_generation = 7;
        window.accessibility_generation = 8;
    }
    assert!(ui.accepts_resource_generation("resource-window", 7));
    assert!(!ui.accepts_resource_generation("resource-window", 6));
    assert!(!ui.accepts_resource_generation("resource-window", 8));
    let header = ui_contract::UiDocumentLeaseHeader { generation: 8, surface: ui_contract::SurfaceId::try_from("resource-window").unwrap(), revision: ui_contract::UiRevision(1), root: ui_contract::UiNodeId(1), layout_epoch: 1, node_count: 1 };
    let document = semio_ui_retained_tree::tree::UiDocumentTree::new(header).unwrap();
    assert!(ui.windows.get_token_mut(surface).unwrap().tree.publish_document(document).is_none());
    assert!(ui.accepts_resource_generation("resource-window", 8));
    assert!(ui.accepts_resource_generation("resource-window", 7));
    assert!(ui.begin_surface_close(surface));
    assert!(!ui.accepts_resource_generation("resource-window", 7));
    assert!(!ui.accepts_resource_generation("resource-window", 8));
    ui.windows.get_token_mut(surface).unwrap().tree.take_document();
}

#[test]
fn ordinary_empty_document_does_not_create_resource_authority() {
    let stock = RetainedCloneGrant { maximum_items: 10000, maximum_copy_bytes: 1_000_000, maximum_capacity_bytes: 1_000_000, maximum_release_bytes: 1_000_000, maximum_depth: 64 };
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("ordinary-window").unwrap();
    let header = ui_contract::UiDocumentLeaseHeader { generation: 1, surface: ui_contract::SurfaceId::try_from("ordinary-window").unwrap(), revision: ui_contract::UiRevision(1), root: ui_contract::UiNodeId(1), layout_epoch: 1, node_count: 0 };
    let document = semio_ui_retained_tree::tree::UiDocumentTree::new(header).unwrap();
    let window = ui.windows.get_token_mut(surface).unwrap();
    window.accessibility_generation = 1;
    assert!(window.tree.publish_document(document).is_none());
    assert!(!ui.candidate_needs_scene_resource_probe("ordinary-window"));
    ui.windows.get_token_mut(surface).unwrap().candidate_resource_marker = true;
    assert!(!ui.candidate_needs_scene_resource_probe("ordinary-window"));
    ui.windows.get_token_mut(surface).unwrap().candidate_scene_resource_lane = true;
    assert!(ui.candidate_needs_scene_resource_probe("ordinary-window"));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97148), Generation(17), stock, clock, 3_600_000_000, 2_000_000);
    caller.turn(stock, |cx| { assert_eq!(ui.candidate_scene_resource_probe("ordinary-window", 1, 0, cx), SceneResourceProbe::End); Ok(()) }).unwrap();
    assert!(ui.windows.get_token(surface).unwrap().scene_authority.is_none());
    ui.windows.get_token_mut(surface).unwrap().tree.take_document();
    caller.retire(stock);
}

#[test]
fn resource_hold_excludes_only_its_candidate_from_sealing() {
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let held = ui.try_admit_surface("held-window").unwrap();
    let other = ui.try_admit_surface("other-window").unwrap();
    { let window = ui.windows.get_token_mut(held).unwrap(); window.presented_ready = true; window.candidate_ready = false; window.scene_resource_visibility_hold = true; }
    ui.windows.get_token_mut(other).unwrap().candidate_ready = true;
    assert!(ui.seal_presented_input_candidate(42, &["held-window".into(), "other-window".into()]));
    assert!(!ui.candidate_is_sealed_for("held-window", 42));
    assert!(ui.candidate_is_sealed_for("other-window", 42));
}

#[test]
fn presented_tree_alias_returns_under_a_new_work_slice_deadline() {
    let stock = RetainedCloneGrant { maximum_items: 10000, maximum_copy_bytes: 1_000_000, maximum_capacity_bytes: 1_000_000, maximum_release_bytes: 1_000_000, maximum_depth: 64 };
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("accepted-window").unwrap();
    let mut tree = Some(UiTree::new());
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(97146), Generation(17), stock, clock, 3_600_000_000, 2_000_000);
    caller.turn(stock, |cx| {
        assert!(ui.donate_original_presented_fixture_tree(surface, &mut tree, cx)?);
        let mut admitted = None;
        cx.with_original_work_loan(cx.fuel_remaining(), 2000, |same| { admitted = ui.admit_presented_tree_source(surface, same)?; Ok(()) })?;
        let mut loan = admitted.unwrap();
        let returned = cx.with_original_work_loan(cx.fuel_remaining(), 3000, |same| ui.return_presented_tree_source(&mut loan, same));
        if returned.is_err() { assert!(cx.with_original_work_loan(cx.fuel_remaining(), 2000, |same| ui.return_presented_tree_source(&mut loan, same))?); }
        assert!(returned?);
        assert!(ui.take_original_presented_fixture_tree(surface, &mut tree, cx)?);
        Ok(())
    }).unwrap();
    caller.retire(stock);
    drop(tree);
}

#[test]
fn presented_tree_alias_rejects_a_different_original_caller() {
    let stock = RetainedCloneGrant { maximum_items: 10000, maximum_copy_bytes: 1_000_000, maximum_capacity_bytes: 1_000_000, maximum_release_bytes: 1_000_000, maximum_depth: 64 };
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("accepted-window").unwrap();
    let mut tree = Some(UiTree::new());
    let mut owner = OriginalJobFixtureCaller::admit(OperationId(97146), Generation(17), stock, clock, 3_600_000_000, 2_000_000);
    let mut other = OriginalJobFixtureCaller::admit(OperationId(97147), Generation(17), stock, clock, 3_600_000_000, 2_000_000);
    owner.turn(stock, |cx| {
        assert!(ui.donate_original_presented_fixture_tree(surface, &mut tree, cx)?);
        let mut loan = ui.admit_presented_tree_source(surface, cx)?.unwrap();
        other.turn(stock, |foreign| { assert!(ui.return_presented_tree_source(&mut loan, foreign).is_err()); Ok(()) }).unwrap();
        assert!(ui.return_presented_tree_source(&mut loan, cx)?);
        assert!(ui.take_original_presented_fixture_tree(surface, &mut tree, cx)?);
        Ok(())
    }).unwrap();
    owner.retire(stock);
    other.retire(stock);
    drop(tree);
}


#[test]
fn resource_probe_requires_matching_surface_family_and_scene() {
    for row in include_str!("surface-pair.csv").lines().skip(1) {
        let fields:Vec<_>=row.split(',').collect();
        let contract=match fields[0] {"world"=>ui_contract::SurfaceKind::World3d,"canvas"=>ui_contract::SurfaceKind::Canvas2d,"board"=>ui_contract::SurfaceKind::Board2d,"icon"=>ui_contract::SurfaceKind::IconRender,_=>ui_contract::SurfaceKind::Table};
        let declaration=match fields[1] {"world"=>semio_ui_declaration::ui::SurfaceKind::World3d,"canvas"=>semio_ui_declaration::ui::SurfaceKind::Canvas2d,"board"=>semio_ui_declaration::ui::SurfaceKind::Board2d,"icon"=>semio_ui_declaration::ui::SurfaceKind::IconRender,_=>semio_ui_declaration::ui::SurfaceKind::Table};
        assert_eq!(resource_scene_matches(contract,declaration,fields[2]=="1",fields[3]=="1",fields[4]=="1",fields[5]=="1"),fields[6]=="1","{row}");
    }
}

#[test]
fn resource_hold_cannot_release_an_unfinished_candidate() {
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("lane-window").unwrap();
    let header = ui_contract::UiDocumentLeaseHeader { generation: 7, surface: ui_contract::SurfaceId::try_from("lane-window").unwrap(), revision: ui_contract::UiRevision(11), root: ui_contract::UiNodeId(1), layout_epoch: 1, node_count: 0 };
    let document = semio_ui_retained_tree::tree::UiDocumentTree::new(header).unwrap();
    { let window = ui.windows.get_token_mut(surface).unwrap(); assert!(window.tree.publish_document(document).is_none()); window.presented_ready = true; window.candidate_ready = true; }
    ui.set_candidate_resource_hold("lane-window", true);
    ui.set_candidate_resource_hold("lane-window", false);
    assert!(!ui.windows.get_token(surface).unwrap().scene_resource_visibility_hold);
    ui.windows.get_token_mut(surface).unwrap().candidate_scene_resource_lane = true;
    assert!(ui.candidate_needs_scene_resource_probe("lane-window"));
    ui.set_candidate_resource_hold("lane-window", false);
    assert!(ui.windows.get_token(surface).unwrap().scene_resource_visibility_hold);
    assert!(ui.select_candidate_resource_surface("lane-window", ui_contract::UiNodeId(1)));
    ui.set_candidate_resource_hold("lane-window", false);
    assert!(ui.windows.get_token(surface).unwrap().scene_resource_visibility_hold);
    ui.windows.get_token_mut(surface).unwrap().scene_resource_visibility_hold = false;
    assert!(ui.seal_presented_input_candidate(42, &["lane-window".into()]));
    assert!(!ui.candidate_is_sealed_for("lane-window", 42));
    ui.windows.get_token_mut(surface).unwrap().tree.take_document();
}

#[test]
fn undiscovered_scene_cannot_seal_without_a_marker() {
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("pending-window").unwrap();
    let header = ui_contract::UiDocumentLeaseHeader { generation: 1, surface: ui_contract::SurfaceId::try_from("pending-window").unwrap(), revision: ui_contract::UiRevision(1), root: ui_contract::UiNodeId(1), layout_epoch: 1, node_count: 0 };
    let document = semio_ui_retained_tree::tree::UiDocumentTree::new(header).unwrap();
    { let window = ui.windows.get_token_mut(surface).unwrap(); assert!(window.tree.publish_document(document).is_none()); window.candidate_ready = true; window.candidate_scene_resource_lane = true; }
    assert!(ui.seal_presented_input_candidate(42, &["pending-window".into()]));
    assert!(!ui.candidate_is_sealed_for("pending-window", 42));
    ui.windows.get_token_mut(surface).unwrap().tree.take_document();
}

#[test]
fn inline_candidate_clears_an_obsolete_resource_selection() {
    let mut ui = Ui::new(semio_ui_locale::Locale::En);
    let surface = ui.try_admit_surface("inline-window").unwrap();
    let header = ui_contract::UiDocumentLeaseHeader { generation: 8, surface: ui_contract::SurfaceId::try_from("inline-window").unwrap(), revision: ui_contract::UiRevision(12), root: ui_contract::UiNodeId(1), layout_epoch: 1, node_count: 0 };
    let document = semio_ui_retained_tree::tree::UiDocumentTree::new(header).unwrap();
    { let window = ui.windows.get_token_mut(surface).unwrap(); assert!(window.tree.publish_document(document).is_none()); window.candidate_resource_marker = true; window.candidate_scene_resource_lane = true; }
    assert!(ui.select_candidate_resource_surface("inline-window", ui_contract::UiNodeId(1)));
    ui.set_candidate_resource_hold("inline-window", false);
    assert!(ui.windows.get_token(surface).unwrap().scene_resource_visibility_hold);
    assert!(!ui.discard_candidate_scene_resources_if_present("inline-window"));
    ui.set_candidate_resource_hold("inline-window", false);
    assert!(!ui.windows.get_token(surface).unwrap().scene_resource_visibility_hold);
    ui.windows.get_token_mut(surface).unwrap().tree.take_document();
}

#[test]
fn carrier_visibility_matches_neutral_law() {
    let law: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️carrier-visibility.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let shape = match row["child"].as_str() { None => None, Some("text") => Some((false, false)), Some("container") | Some("inline") => Some((true, false)), Some("marker") => Some((true, true)), _ => panic!("unknown shape") };
        let actual = match classify_scene_carrier(row["count"].as_u64().unwrap() as usize, shape) { CarrierState::Unresolved => "unresolved", CarrierState::Inline => "inline", CarrierState::Resource => "resource" };
        assert_eq!(actual, row["expected"].as_str().unwrap(), "{}", row["id"]);
    }
}
