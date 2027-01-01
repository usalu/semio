use super::*;

//#region 🪟️WindowLaws
use semio_s_artifact_raster_raster_model::{RasterTransform, retire_raster_value_cold};
use semio_plugin::{TreeWindowRequest, ViewModel, TREE_WINDOW_DEFAULT_ROWS};

fn pixel_layer(id: &str, name: &str) -> RasterLayerNode {
    RasterLayerNode::Pixel { id: id.into(), name: name.into(), visible: true, locked: false, clipping: false, alpha_locked: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, width: Some(64), height: Some(64), image_key: None, content: None, style: None }
}

/// 🪟️ A document an order of magnitude past one viewport, whose FIRST layer is a group holding
/// `nested` children — so every law below covers the nested container too, not only the section.
fn oversized_document(top: usize, nested: usize) -> RasterDocument {
    let children = (0..nested).rev().map(|index| pixel_layer(&format!("nested-{index}"), &format!("Nested {index}"))).collect();
    let group = RasterLayerNode::Group { id: "group-0".into(), name: "Group 0".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children, style: None };
    let mut layers: Vec<_> = (1..top).rev().map(|index| pixel_layer(&format!("pixel-{index}"), &format!("Pixel {index}"))).collect();
    layers.push(group);
    RasterDocument { layers, ..Default::default() }
}

/// 🪟️ The panel body exactly as the host reads it, for the host-known windows in `requests`.
fn window_body(document: &RasterDocument, requests: Vec<TreeWindowRequest>) -> String {
    let view = ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let node = render(document, &RasterConfig::default(), &RasterPlayLabels::NATIVE_EN, &TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS)).expect("render the raster layer tree");
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).expect("project the raster layer tree")
}

fn open(node_key: &str, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: RASTER_PLAY_BODY_LAYERS.into(), node_key: node_key.into(), open: Some(true), offset, rows }
}

fn closed(node_key: &str) -> TreeWindowRequest {
    TreeWindowRequest { body_key: RASTER_PLAY_BODY_LAYERS.into(), node_key: node_key.into(), open: Some(false), offset: 0, rows: 0 }
}

/// 🔑️ A windowed container nested inside the section is addressed by its **window path** — the
/// enclosing windowed containers' keys, outermost first, then its own key, joined by
/// `TREE_WINDOW_PATH_SEPARATOR` (`TreeWindows::path_of`). A bare node key only ever matches a
/// top-level container, so the nested laws below file the path the host really sends.
fn nested_key(node_key: &str) -> String {
    format!("{RASTER_TREE_PREFIX}{}{node_key}", ui::TREE_WINDOW_PATH_SEPARATOR)
}

/// 🪟️ Law (a): the section AND the nested group stamp their FULL extent, materialise at most one
/// viewport between them, and never grow a `+N` continuation row.
#[test]
fn oversized_document_stamps_totals_and_never_a_continuation_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = window_body(&oversized_document(300, 40), Vec::new());
    assert!(json.contains("\"total\":300"), "the section stamps exactly the layers: {json}");
    assert!(json.contains("\"total\":40"), "the nested group stamps its own full extent: {json}");
    assert!(!json.contains(".more"), "no continuation row survives: {json}");
    assert!(!json.contains("\"+"), "no `+N` label survives: {json}");
    assert!(json.matches("\"granularity\":\"layer\"").count() <= TREE_WINDOW_DEFAULT_ROWS as usize, "first paint materialises about one viewport: {json}");
}

/// 🪟️ Law (b): a container the host closed stamps its total and materialises nothing — at both levels.
#[test]
fn closed_containers_stamp_totals_and_materialise_no_children() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let document = oversized_document(300, 40);
    let json = window_body(&document, vec![closed(RASTER_TREE_PREFIX)]);
    assert!(json.contains("\"total\":300"), "a closed section still stamps its extent: {json}");
    assert!(!json.contains("pixel-1\""), "a closed section materialises no rows: {json}");

    let nested = window_body(&document, vec![open(RASTER_TREE_PREFIX, 0, 1), closed(&nested_key("group-0"))]);
    assert!(nested.contains("\"total\":40"), "a closed group still stamps its extent: {nested}");
    assert!(!nested.contains("nested-0"), "a closed group materialises no children: {nested}");
}

/// 🪟️ Law (c): a host window materialises exactly `[offset, offset + rows)`, keyed by the raw row id —
/// asserted on the section and, independently, on the nested group container.
#[test]
fn host_windows_materialise_exactly_their_slice() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let document = oversized_document(300, 40);
    let json = window_body(&document, vec![open(RASTER_TREE_PREFIX, 100, 10)]);
    assert!(json.contains("\"offset\":100"), "the section reports its offset: {json}");
    for index in 100..110 {
        assert!(json.contains(&format!("pixel-{index}\"")), "row {index} is inside the window: {json}");
    }
    assert!(!json.contains("pixel-99\""), "the row before the window stays out: {json}");
    assert!(!json.contains("pixel-110\""), "the row after the window stays out: {json}");

    let nested = window_body(&document, vec![open(RASTER_TREE_PREFIX, 0, 1), open(&nested_key("group-0"), 12, 4)]);
    assert!(nested.contains("\"offset\":12"), "the nested group reports its offset: {nested}");
    for index in 12..16 {
        assert!(nested.contains(&format!("nested-{index}\"")), "nested child {index} is inside the window: {nested}");
    }
    assert!(!nested.contains("nested-11\""), "the nested child before the window stays out: {nested}");
    assert!(!nested.contains("nested-16\""), "the nested child after the window stays out: {nested}");
}

/// 🪟️ Law (d): the tree carries exactly ONE `interactionSelect` binding for the `"layers"` domain and
/// every layer row — nested rows included — is a pick target through its `granularity` alone, and no row
/// carries a command verb.
#[test]
fn domain_bound_rows_carry_granularity_and_one_tree_binding() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let json = window_body(&oversized_document(3, 2), Vec::new());
    assert!(json.contains("\"interactionDomain\":\"layers\""), "the tree binds the layers domain: {json}");
    assert_eq!(json.matches("interactionSelect").count(), 1, "exactly one tree-level pick binding exists: {json}");
    assert_eq!(json.matches("\"granularity\":\"layer\"").count(), 5, "every layer row, nested ones included, is a pick target: {json}");
    assert!(!json.contains("addLayer"), "no row dispatches addLayer: {json}");
}
//#endregion 🪟️WindowLaws

const COMMAND_VERBS: [&str; 5] = ["addLayer", "importPng", "exportPng", "flattenLayers", "activation"];

#[test]
fn artifact_panel_carries_no_command_rows_in_either_language() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let flatten: serde_json::Value = serde_json::from_str(include_str!("../../../../🎮️commands/🥞️flatten-layers/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let creation: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/➕️layer-creation/🔣️.json")).unwrap();
    let export: serde_json::Value = serde_json::from_str(include_str!("../../../../📤️export/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
    let import: serde_json::Value = serde_json::from_str(include_str!("../../../../🎮️commands/📥️import-png/🧪️tests/fixture.json")).unwrap();
    for (locale, labels) in [("en", &RasterPlayLabels::NATIVE_EN), ("de", &RasterPlayLabels::NATIVE_DE)] {
        for empty in [true, false] {
            let document = if empty { semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot() } else { oversized_document(2, 2) };
            let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
            let node = render(&document, &RasterConfig::default(), labels, &TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS)).unwrap();
            let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
            for verb in COMMAND_VERBS {
                assert!(!json.contains(verb), "{verb} is a command, not a tree row: {json}");
            }
            let mut forbidden = vec![flatten["labels"][locale]["action"].as_str().unwrap(), export["download"][locale].as_str().unwrap(), import["labels"][locale].as_str().unwrap()];
            forbidden.extend(creation["actions"].as_array().unwrap().iter().map(|action| action[locale].as_str().unwrap()));
            for label in forbidden {
                assert!(!json.contains(label), "{label} is not an artifact row: {json}");
            }
            let projection: serde_json::Value = serde_json::from_str(&json).unwrap();
            let mut pending = vec![&projection];
            while let Some(row) = pending.pop() {
                assert!(row["component"]["target"].get("activation").is_none(), "{} carries an activation verb", row["key"]);
                pending.extend(row["children"].as_array().into_iter().flatten());
            }
            if empty { semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document); }
        }
    }
}

#[test]
fn protected_tree_rows_remain_selectable_and_disable_structural_actions() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🗺️surface/🎨️paint/🧪️tests/🧫️fixtures/🔒️protection/🔣️.json")).unwrap();
    let mut document=semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();document.layers=semio_framework_pack_json::from_json_str(&fixture["layers"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let roots = fixture["layers"].as_array().unwrap();
    for expanded in [true, false] {
        let group = |id| if expanded { open(&nested_key(id), 0, 20) } else { closed(&nested_key(id)) };
        let view = ViewModel {
            tree_windows: vec![open(RASTER_TREE_PREFIX, 0, 20), group("container"), group("locked-group")],
            ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        for labels in [&RasterPlayLabels::NATIVE_EN, &RasterPlayLabels::NATIVE_DE] {
            let tree = render(&document, &RasterConfig::default(), labels, &TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS)).unwrap();
            let mut pending = vec![&tree];
            let mut seen = 0;
            while let Some(node) = pending.pop() {
                if let Some(case) = cases.iter().find(|case| case["id"].as_str() == Some(node.key.as_str())) {
                    assert!(!node.disabled);
                    let semio_plugin::Component::TreeItem(props) = &node.component else { panic!("layer row") };
                    assert_eq!(props.draggable, Some(case["expected"]["structural"].as_bool().unwrap()));
                    seen += 1;
                }
                pending.extend(node.children.iter());
            }
            semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
            assert_eq!(seen, if expanded { cases.len() } else { roots.len() });
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}

/// 🧲️ Every row is a drop target for the tree's reorder payload, the top of the stack is listed first and an empty group offers a drop row.
#[test]
fn rows_run_top_down_and_carry_the_reorder_payload() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let group = RasterLayerNode::Group { id: "hollow".into(), name: "Hollow".into(), visible: true, locked: false, clipping: false, opacity: 1.0, blend_mode: Default::default(), transform: RasterTransform::default(), mask: None, children: Vec::new(), style: None };
    let document = RasterDocument { layers: vec![pixel_layer("bottom", "Bottom"), group, pixel_layer("top", "Top")], ..Default::default() };
    let json = window_body(&document, vec![open(RASTER_TREE_PREFIX, 0, 20), open(&nested_key("hollow"), 0, 20)]);
    assert!(json.find("\"Top\"").unwrap() < json.find("\"Bottom\"").unwrap(), "the top of the stack comes first: {json}");
    assert!(json.contains("hollow:empty"), "an empty group offers a drop row: {json}");
    assert_eq!(json.matches(ui::TREE_ROW_REORDER_MIME).count(), 4, "every row accepts the reorder payload: {json}");
    assert_eq!(json.matches(ui::TREE_ROW_NEST_MIME).count(), 1, "only the group row takes rows inside: {json}");
    assert!(json.contains("moveLayer"), "a drop dispatches moveLayer: {json}");
}


#[test]
fn layers_use_the_paid_exact_projection_without_a_source_scan() {
    use crate::thumbnail_work::{RasterThumbnailVersion, RasterThumbnailWork, session::RasterThumbnailSession};
    use semio_framework_value::RetainedCloneGrant;
    use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterImagePayload, retire_raster_value_cold, semio_image_from_rgba8};
    let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: 64 };
    let mut pixels = vec![0; 32 * 32 * 4];
    pixels[..4].copy_from_slice(&[235, 45, 19, 255]);
    let image = std::sync::Arc::new(semio_image_from_rgba8(32, 32, pixels));
    let payload = RasterImagePayload::from_shared(image.clone(), grant).result.ok().unwrap().0;
    let version = RasterThumbnailVersion { generation: 2, canonical_revision: [3; 32] };
    let (work, _) = RasterThumbnailWork::admit(payload, version, grant).result.ok().unwrap();
    let mut session = RasterThumbnailSession::default();
    assert!(session.start(9, "asset", work, grant).result.is_ok());
    while !session.is_complete(9) { assert!(session.advance(9, 17) > 0); }
    assert!(session.complete(9, version, image.as_ref(), grant).result.ok().unwrap().0);
    assert!(session.commit(9, 4, [5; 32], 7, false, grant).result.is_ok());
    let (projection, _) = session.project("asset", 4, &[5; 32], 7, image.as_ref(), grant).result.ok().unwrap().unwrap();
    assert!(session.project("asset", 4, &[5; 32], 8, image.as_ref(), grant).result.ok().unwrap().is_none());
    let mut child = semio_s_artifact_raster_raster_io::mint_raster_asset_child("asset", &RasterImageAsset { mime: "image/png".into(), data: Vec::new() });
    child.set_local_owner(image.clone());
    let mut document = RasterDocument::default();
    document.assets.insert("asset".into(), child).unwrap();
    let mut layer = pixel_layer("row", "row");
    let RasterLayerNode::Pixel { image_key, .. } = &mut layer else { unreachable!() };
    *image_key = Some("asset".into());
    let budget = std::cell::Cell::new(1);
    assert!(layer_thumbnail(&layer, &document, &budget, None, None, false).is_none());
    assert_eq!(budget.get(), 1);
    budget.set(0);
    assert!(layer_thumbnail(&layer, &document, &budget, None, None, true).is_none());
    let url = layer_thumbnail(&layer, &document, &budget, Some(&projection), None, true).unwrap();
    assert_eq!(thumbnail::decode(&url).unwrap()[0], [235, 45, 19, 64]);
    retire_raster_value_cold(session).unwrap();
    retire_raster_value_cold(layer).unwrap();
    retire_raster_value_cold(document).unwrap();
}


#[test]
fn retained_uri_moves_only_into_its_matching_visible_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut layer = pixel_layer("row", "row");
    let RasterLayerNode::Pixel { image_key, .. } = &mut layer else { unreachable!() };
    *image_key = Some("asset".into());
    let document = RasterDocument { layers: vec![layer], ..Default::default() };
    let view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let windows = TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS);
    let uri = thumbnail::data_url(&[[235, 45, 19, 64]; 256]);
    let owner = std::cell::RefCell::new(Some(UiText::try_from_str(&uri).unwrap()));
    let retained = RetainedThumbnail { row_pointer: &document.layers[0] as *const RasterLayerNode as usize, text: &owner };
    let node = render_with_retained_uri(&document, &RasterConfig::default(), &RasterPlayLabels::NATIVE_EN, &windows, &retained).unwrap();
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    assert!(json.contains(&uri));
    assert!(owner.borrow().is_none());
    let unused = std::cell::RefCell::new(Some(UiText::try_from_str(&uri).unwrap()));
    let retained = RetainedThumbnail { row_pointer: 0, text: &unused };
    let node = render_with_retained_uri(&document, &RasterConfig::default(), &RasterPlayLabels::NATIVE_EN, &windows, &retained).unwrap();
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    assert!(!json.contains(&uri));
    assert!(unused.borrow().is_some());
}

fn attach_thumbnail_source(document: &mut RasterDocument) {
    use semio_s_artifact_raster_raster_model::{RasterImageAsset, semio_image_from_rgba8};
    let mut child = semio_s_artifact_raster_raster_io::mint_raster_asset_child("asset", &RasterImageAsset { mime: "image/png".into(), data: Vec::new() });
    child.set_local_owner(std::sync::Arc::new(semio_image_from_rgba8(1, 1, vec![10, 20, 30, 255])));
    document.assets.insert("asset".into(), child).unwrap();
}

#[test]
fn candidate_is_the_first_materialized_available_image_row() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut document = RasterDocument { layers: vec![pixel_layer("a", "a"), pixel_layer("b", "b"), pixel_layer("c", "c")], ..Default::default() };
    for (index, layer) in document.layers.iter_mut().enumerate() {
        let RasterLayerNode::Pixel { image_key, .. } = layer else { unreachable!() };
        *image_key = Some(if index == 2 { "pending".into() } else { "asset".into() });
    }
    attach_thumbnail_source(&mut document);
    let view = ViewModel { tree_windows: vec![open(RASTER_TREE_PREFIX, 0, 2)], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let windows = TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS);
    let capture = RowCandidateCapture::new(&[], 8);
    let node = render_with_candidate(&document, &RasterConfig::default(), &RasterPlayLabels::NATIVE_EN, &windows, None, &capture).unwrap();
    assert_eq!(capture.row(), &document.layers[1] as *const RasterLayerNode as usize);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    retire_raster_value_cold(document).unwrap();
}

#[test]
fn candidate_probe_stops_after_its_prepaid_rows() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut document = RasterDocument { layers: (0..9).map(|i| pixel_layer(&format!("row-{i}"), "row")).collect(), ..Default::default() };
    let RasterLayerNode::Pixel { image_key, .. } = &mut document.layers[0] else { unreachable!() };
    *image_key = Some("asset".into());
    attach_thumbnail_source(&mut document);
    let view = ViewModel { tree_windows: vec![open(RASTER_TREE_PREFIX, 0, 9)], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let windows = TreeWindows::for_body(&view, RASTER_PLAY_BODY_LAYERS);
    let capture = RowCandidateCapture::new(&[], 8);
    let node = render_with_candidate(&document, &RasterConfig::default(), &RasterPlayLabels::NATIVE_EN, &windows, None, &capture).unwrap();
    assert_eq!(capture.row(), 0);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    retire_raster_value_cold(document).unwrap();
}
