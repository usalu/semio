use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::schema::mutations::GisMapMutation;
use semio_s_artifact_gis_gismap_gis2d::{GisMapSnapshot, MapFeature};
use semio_framework_value::DslValue;
use serde_json::json;
#[allow(unused_imports)]
use semio_s_artifact_gis_gismap_gis2d::{mutations::create_position, mutations::create_region, mutations::create_route, mutations::delete_position, mutations::delete_region, mutations::delete_route, mutations::remove_position_property, mutations::remove_region_property, mutations::remove_route_property, mutations::replace_position_data, mutations::set_position_property, mutations::set_region_property, mutations::set_route_property};
#[allow(unused_imports)]
use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::gis_map_document_from_descriptor_json;
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
#[allow(unused_imports)]
use semio_framework_value_derive::{FromValue, ToValue};
#[allow(unused_imports)]
use serde_json::Value;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::features::{property_edit_operations, collection_patch_operations};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::features::*;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::transfer::{copy_fragment, paste_operations};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::commands::view::go_to;
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::geometry::operations::Operation;
use crate::unit_tests::context::{app, assert_two_instances_converge, close, dispatch};
use semio_s_artifact_gis_gismap_gis2d::editor::gis2d::Gis2dCommand;

const ROUTE_A: &str = "bg_holz_fassade_botanique:bw_institut_botanique_ulg:0";
const ROUTE_B: &str = "bg_stahl_mehrere_lycee_profiles_canopy:bw_lycee_block_3000:0";

#[semio_framework_async_macros::async_test]
async fn patch_routes_emits_route_patch_ops_and_updates_document() {
    let mut app = app().await;
    let result = dispatch(&mut app, Gis2dCommand::PatchRoute(patch_route::PatchRoute { route_id: ROUTE_A.into(), field: "label".into(), value: "Renamed Route".into() })).await;
    assert_eq!(result.artifact_publication_count(), 1, "one matching route publishes one patch operation");
    let document = app.snapshot().expect("projection");
    let route = document.routes.iter().find(|route| route.id == ROUTE_A).expect("route");
    assert_eq!(route.data.get("label").and_then(|value| value.as_str()), Some("Renamed Route"));
    drop(document);
    drop(result);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn patch_positions_diffs_the_incoming_array_into_granular_operations() {
    let mut app = app().await;
    dispatch(&mut app, Gis2dCommand::PatchPositions(patch_positions::PatchPositions { positions_json: r#"[{"id":"patched-1","lon":1.0,"lat":2.0}]"#.into() })).await;
    let document = app.snapshot().expect("projection");
    assert!(document.positions.iter().any(|feature| feature.id == "patched-1"), "the incoming array is diffed into a granular add");
    assert_eq!(document.positions.len(), 1, "features absent from the incoming array are removed");
    drop(document);
    close(&mut app);
}

/// 🤝️ Definitional merge proof: two instances on one backbone patch DIFFERENT routes; after
/// exchanging operations both converge and keep both edits — impossible under whole-map LWW snapshots.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_on_disjoint_route_edits() {
    let command_a = Gis2dCommand::PatchRoute(patch_route::PatchRoute { route_id: ROUTE_A.into(), field: "label".into(), value: "A".into() });
    let command_b = Gis2dCommand::PatchRoute(patch_route::PatchRoute { route_id: ROUTE_B.into(), field: "label".into(), value: "B".into() });
    let label = |document: &GisMapSnapshot, id: &str| document.routes.iter().find(|route| route.id == id).and_then(|route| route.data.get("label").and_then(|value| value.as_str().map(str::to_string)));
    assert_two_instances_converge("mem://gis2d-convergence", command_a, command_b, |app| {
        let document = app.snapshot().expect("projection");
        (label(&document, ROUTE_A), label(&document, ROUTE_B))
    })
    .await;
}

/// ♻️ An added feature on a whole coordinate reads back from a stored history with other bytes and is still the same edit, so
/// its replay after a lost acknowledgement is no conflict; another place is one.
#[test]
fn a_whole_coordinate_read_back_is_the_same_edit() {
    use semio_os_kernel::OpBinary as _;
    let added = |lon: f64| {
        let data = DslValue::object([("id".to_string(), DslValue::String("p".into())), ("lon".to_string(), DslValue::float(lon)), ("lat".to_string(), DslValue::float(47.0))]);
        create_operation("positions", 0, MapFeature { id: "p".into(), data }).expect("position").encode_op().expect("encode")
    };
    let sent = added(8.0);
    let stored = GisMapMutation::decode_op(&sent).expect("decode").encode_op().expect("encode");
    assert_ne!(sent, stored, "a whole float is stored as an integer");
    let same = semio_os_kernel::os_store::StoreLog::<GisMapSnapshot, GisMapMutation>::same_operation_payload;
    assert!(same(&sent, &stored) && same(&stored, &sent));
    assert!(!same(&sent, &added(9.0)) && !same(&stored, b"damaged"));
}

//#region 🗺️FeatureEditingVerbs
/// 🔎️ `(count, newest id)` of one collection — the probe the undo/redo round trips compare.
fn collection_witness(document: &GisMapSnapshot, collection: &str) -> (usize, Option<String>) {
    let features = match collection {
        "routes" => &document.routes,
        "regions" => &document.regions,
        _ => &document.positions,
    };
    (features.len(), features.last().map(|feature| feature.id.clone()))
}

fn number_at(value: &DslValue, index: usize) -> f64 {
    value.as_array().and_then(|pair| pair.get(index)).and_then(DslValue::as_f64).expect("numeric vertex component")
}

#[semio_framework_async_macros::async_test]
async fn add_feature_appends_a_position_and_undo_redo_round_trips() {
    let mut app = app().await;
    let before = collection_witness(&app.snapshot().expect("projection"), "positions");
    let after = (before.0 + 1, Some("position-1".to_string()));
    semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, Gis2dCommand::AddFeature(add_feature::AddFeature { collection: "positions".into(), label: "Depot".into(), lon: 7.5, lat: 51.0, span: 0.01 }), |app| collection_witness(&app.snapshot().expect("projection"), "positions"), before, after, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
    .await;
    let document = app.snapshot().expect("projection");
    let minted = document.positions.last().expect("minted position");
    assert_eq!(minted.data.get("label").and_then(|value| value.as_str()), Some("Depot"), "the staged label reaches the document");
    assert_eq!(minted.data.get("lon").and_then(|value| value.as_f64()), Some(7.5));
    assert_eq!(minted.data.get("lat").and_then(|value| value.as_f64()), Some(51.0));
    drop(document);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn add_feature_mints_drawable_geometry_for_routes_and_regions() {
    let mut app = app().await;
    dispatch(&mut app, Gis2dCommand::AddFeature(add_feature::AddFeature { collection: "routes".into(), label: String::new(), lon: 1.0, lat: 2.0, span: 0.5 })).await;
    dispatch(&mut app, Gis2dCommand::AddFeature(add_feature::AddFeature { collection: "regions".into(), label: String::new(), lon: 1.0, lat: 2.0, span: 0.5 })).await;
    let document = app.snapshot().expect("projection");
    let route = document.routes.last().expect("minted route");
    assert_eq!(route.id, "route-1", "an unstaged label falls back to the minted id");
    let route_points = route.data.get("points").expect("route polyline");
    assert_eq!(route_points.as_array().map(<[DslValue]>::len), Some(2), "a route is a real two-vertex segment, never a degenerate point");
    let region_points = document.regions.last().expect("minted region").data.get("ring").expect("region ring");
    assert_eq!(region_points.as_array().map(<[DslValue]>::len), Some(4), "a region is a closed quad");
    drop(document);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn move_feature_translates_a_route_polyline_whole() {
    let mut app = app().await;
    let document = app.snapshot().expect("projection");
    let original = document.routes.iter().find(|route| route.id == ROUTE_A).expect("route").data.get("points").expect("polyline").clone();
    let vertices = original.as_array().expect("points");
    let span = (number_at(&vertices[1], 0) - number_at(&vertices[0], 0), number_at(&vertices[1], 1) - number_at(&vertices[0], 1));
    drop(document);
    dispatch(&mut app, Gis2dCommand::MoveFeature(move_feature::MoveFeature { collection: "routes".into(), feature_id: ROUTE_A.into(), lon: 0.0, lat: 0.0 })).await;
    let document = app.snapshot().expect("projection");
    let moved = document.routes.iter().find(|route| route.id == ROUTE_A).expect("route").data.get("points").expect("polyline").clone();
    let points = moved.as_array().expect("points");
    assert!(number_at(&points[0], 0).abs() < 1e-9 && number_at(&points[0], 1).abs() < 1e-9, "the anchor lands exactly on the staged coordinate");
    assert!((number_at(&points[1], 0) - span.0).abs() < 1e-9 && (number_at(&points[1], 1) - span.1).abs() < 1e-9, "the polyline keeps its shape — a move translates, it does not collapse");
    drop(document);
    close(&mut app);
}

/// 📍️ Nested coordinate lists with every number read as a float: the wire reads a whole float back as an integer.
fn as_coordinates(value: &DslValue) -> DslValue {
    match value.as_array() {
        Some(items) => DslValue::Array(items.iter().map(as_coordinates).collect()),
        None => value.as_f64().map_or_else(|| value.clone(), DslValue::float),
    }
}

#[semio_framework_async_macros::async_test]
async fn move_imported_polygon_groups_exterior_and_holes_for_undo_redo() {
    use semio_plugin::PluginApp as _;
    use semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::text::snapshot::print_dsl;
    let fixture: Value = serde_json::from_str(include_str!("move-polygon.json")).expect("fixture");
    let close_ring = |ring: &Value| {
        let mut points = ring.as_array().expect("ring").clone();
        points.push(points[0].clone());
        points
    };
    let mut rings = vec![close_ring(&fixture["ring"])];
    rings.extend(fixture["holes"].as_array().expect("holes").iter().map(close_ring));
    let geojson = json!({
        "type": "FeatureCollection",
        "features": [{
            "type": "Feature",
            "id": "polygon",
            "properties": {},
            "geometry": { "type": "Polygon", "coordinates": rings },
        }],
    });
    let snapshot = semio_s_artifact_gis_gismap_gis2d::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::geojson::deserialize_bytes(geojson.to_string().as_bytes()).expect("import polygon");
    let mut app = app().await;
    let booted = app.0.document_text().await.expect("booted document");
    let document = semio_os_kernel::os_store::text_format::ArtifactTextFiles { dsl: print_dsl(&snapshot), ops: booted.ops };
    let mut identity = semio_plugin::artifact_app_laws::fixture_identity();
    semio_plugin::artifact_app_laws::load_document_text(&mut app.0, &document, &mut identity, app.1.cx()).await.expect("polygon loads");
    let probe = |app: &crate::unit_tests::context::Gis2dApp| {
        let snapshot = app.snapshot().expect("projection");
        let data = &snapshot.regions.iter().find(|region| region.id == "polygon").expect("polygon").data;
        (as_coordinates(data.get("ring").expect("ring")), as_coordinates(data.get("holes").expect("holes")))
    };
    let before = (as_coordinates(&DslValue::from(&fixture["ring"])), as_coordinates(&DslValue::from(&fixture["holes"])));
    let after = (as_coordinates(&DslValue::from(&fixture["expectedRing"])), as_coordinates(&DslValue::from(&fixture["expectedHoles"])));
    let command = Gis2dCommand::MoveFeature(move_feature::MoveFeature {
        collection: "regions".into(),
        feature_id: "polygon".into(),
        lon: fixture["target"][0].as_f64().unwrap(),
        lat: fixture["target"][1].as_f64().unwrap(),
    });
    semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(
        &mut app.0, command, probe, before, after.clone(),
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut identity, app.1.cx(),
    ).await;
    let saved = app.0.document_text().await.expect("save document");
    semio_plugin::artifact_app_laws::load_document_text(&mut app.0, &saved, &mut identity, app.1.cx()).await.expect("reload document");
    assert_eq!(probe(&app.0), after);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn rename_feature_retitles_the_addressed_position_and_leaves_geometry_alone() {
    let mut app = app().await;
    let document = app.snapshot().expect("projection");
    let target = document.positions.first().expect("position").id.clone();
    let lon = document.positions.first().expect("position").data.get("lon").and_then(|value| value.as_f64());
    drop(document);
    dispatch(&mut app, Gis2dCommand::RenameFeature(rename_feature::RenameFeature { collection: "positions".into(), feature_id: target.clone(), label: "Harbour".into() })).await;
    let document = app.snapshot().expect("projection");
    let feature = document.positions.iter().find(|feature| feature.id == target).expect("position");
    assert_eq!(feature.data.get("label").and_then(|value| value.as_str()), Some("Harbour"));
    assert_eq!(feature.data.get("name").and_then(|value| value.as_str()), Some("Harbour"), "a payload that carries `name` keeps it in step with `label`");
    assert_eq!(feature.data.get("lon").and_then(|value| value.as_f64()), lon, "renaming never touches geometry");
    drop(document);
    close(&mut app);
}

/// 🧹️ A selection spanning collections deletes each named feature once and ignores ids the document does not hold.
#[semio_framework_async_macros::async_test]
async fn delete_features_removes_every_named_feature_across_collections() {
    let document = gis_map_document_from_descriptor_json(&json!({ "positions": [{ "id": "a", "lon": 1, "lat": 2 }, { "id": "b", "lon": 3, "lat": 4 }], "routes": [{ "id": "r", "points": [[1, 2], [3, 4]] }], "regions": [{ "id": "g", "points": [[0, 0], [1, 0], [1, 1]] }] }).to_string());
    let emit = delete_features(&document, &["b".to_string(), "g".to_string(), "r".to_string(), "absent".to_string()]);
    let deleted: Vec<String> = emit.artifact_mutations.iter().map(|mutation| match mutation {
        GisMapMutation::DeletePosition(delete) => format!("position:{}", delete.id),
        GisMapMutation::DeleteRoute(delete) => format!("route:{}", delete.id),
        GisMapMutation::DeleteRegion(delete) => format!("region:{}", delete.id),
        other => panic!("unexpected mutation {other:?}"),
    }).collect();
    assert_eq!(deleted, ["position:b", "route:r", "region:g"]);
}

#[semio_framework_async_macros::async_test]
async fn delete_feature_undo_redo_round_trips() {
    let mut app = app().await;
    let document = app.snapshot().expect("projection");
    let target = document.positions.first().expect("position").id.clone();
    let before = document.positions.len();
    drop(document);
    semio_plugin::artifact_app_laws::assert_undo_redo_round_trip(&mut app.0, Gis2dCommand::DeleteFeature(delete_feature::DeleteFeature { collection: "positions".into(), feature_id: target }), |app| app.snapshot().expect("projection").positions.len(), before, before - 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx())
    .await;
    close(&mut app);
}

/// 🚫️ Every refused edit of the neutral fixture answers with its coded fault, every accepted one with its mutation count.
#[test]
fn feature_edits_are_refused_with_coded_faults_as_the_neutral_fixture_states() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture");
    let document = gis_map_document_from_descriptor_json(&fixture["document"].to_string());
    for case in fixture["cases"].as_array().expect("cases") {
        let args = &case["args"];
        let text = |key: &str| args[key].as_str().unwrap_or_default().to_string();
        let emit = match case["command"].as_str().expect("command") {
            "addFeature" => add_feature::apply(&add_feature::AddFeature { collection: text("collection"), label: text("label"), lon: 0.0, lat: 0.0, span: 0.01 }, &document),
            "moveFeature" => move_feature::apply(&move_feature::MoveFeature { collection: text("collection"), feature_id: text("featureId"), lon: 0.0, lat: 0.0 }, &document),
            "renameFeature" => rename_feature::apply(&rename_feature::RenameFeature { collection: text("collection"), feature_id: text("featureId"), label: text("label") }, &document),
            "deleteFeature" => delete_feature::apply(&delete_feature::DeleteFeature { collection: text("collection"), feature_id: text("featureId") }, &document),
            "setFeatureProperty" => set_feature_property::apply(&set_feature_property::SetFeatureProperty { collection: text("collection"), feature_id: text("featureId"), key: text("key"), value: text("value") }, &document),
            "addFeatureProperty" => add_feature_property::apply(&add_feature_property::AddFeatureProperty { collection: text("collection"), feature_id: text("featureId"), key: text("key"), kind: text("kind"), value: text("value") }, &document),
            "removeFeatureProperty" => remove_feature_property::apply(&remove_feature_property::RemoveFeatureProperty { collection: text("collection"), feature_id: text("featureId"), key: text("key") }, &document),
            "patchPositions" => patch_positions::apply(&patch_positions::PatchPositions { positions_json: text("positionsJson") }, &document),
            "patchRoute" => patch_routes_operations(&document, &[text("routeId")], &text("field"), &text("value")),
            other => panic!("unknown command {other}"),
        };
        match (emit, case["fault"].as_str()) {
            (Ok(emit), None) => assert_eq!(emit.artifact_mutations.len() as u64, case["mutations"].as_u64().expect("mutation count"), "{}", case["id"]),
            (Err(fault), Some(code)) => assert_eq!(fault.code.as_str(), code, "{}", case["id"]),
            (Ok(_), Some(code)) => panic!("{} must be refused with {code}", case["id"]),
            (Err(fault), None) => panic!("{} must be accepted, got {fault:?}", case["id"]),
        }
    }
}
/// 🏷️ New attributes keep the kind their value is written in, and one-field entries split at the first `=`.
#[test]
fn new_attributes_follow_the_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture");
    let document = gis_map_document_from_descriptor_json(&fixture["document"].to_string());
    for case in fixture["attributeValues"].as_array().expect("cases") {
        let payload = add_feature_property::AddFeatureProperty { collection: "positions".into(), feature_id: "p".into(), key: "new".into(), kind: case["kind"].as_str().expect("kind").into(), value: case["text"].as_str().expect("text").into() };
        let emit = add_feature_property::apply(&payload, &document).expect("accepted");
        let [GisMapMutation::SetPositionProperty(set)] = emit.artifact_mutations.as_slice() else { panic!("one property creation") };
        assert_eq!(Value::from(&set.value), case["value"], "{case}");
    }
    for case in fixture["attributeEntries"].as_array().expect("cases") {
        let (key, value) = attribute_entry(None, case["input"].as_str().expect("input").into());
        assert_eq!((key.as_str(), value.as_str()), (case["key"].as_str().expect("key"), case["value"].as_str().expect("value")));
    }
}

/// ✂️ Splitting keeps every attribute on both halves, joining keeps the first selected route's.
#[test]
fn route_splits_and_joins_follow_the_neutral_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("fixture");
    let edits = &fixture["routeEdits"];
    let document = gis_map_document_from_descriptor_json(&edits["document"].to_string());
    let selection = |case: &Value| -> Vec<String> { case["selected"].as_array().into_iter().flatten().map(|id| id.as_str().expect("id").to_string()).collect() };
    let points = |value: &DslValue| Value::from(value).as_array().expect("points").iter().map(|point| [point[0].as_f64().expect("lon"), point[1].as_f64().expect("lat")]).collect::<Vec<_>>();
    let expected = |value: &Value| serde_json::from_value::<Vec<[f64; 2]>>(value.clone()).expect("points");
    for case in edits["split"].as_array().expect("cases") {
        let payload = split_route::SplitRoute { feature_id: case["featureId"].as_str().unwrap_or_default().into(), vertex: case["vertex"].as_u64().unwrap_or_default() as u32, place: case["place"].as_str().unwrap_or_default().into() };
        match (split_route::apply(&payload, &document, &selection(case)), case["fault"].as_str()) {
            (Err(fault), Some(code)) => assert_eq!(fault.code.as_str(), code, "{}", case["id"]),
            (Ok(emit), None) => {
                let [GisMapMutation::SetRouteProperty(cut), GisMapMutation::CreateRoute(rest)] = emit.artifact_mutations.as_slice() else { panic!("{} cuts and creates", case["id"]) };
                assert_eq!(points(&cut.value), expected(&case["first"]), "{}", case["id"]);
                assert_eq!(points(rest.item.data.get("points").expect("points")), expected(&case["second"]), "{}", case["id"]);
                assert_eq!(rest.index, 1);
                for key in ["label", "color", "surface"] {
                    assert_eq!(rest.item.data.get(key), document.routes[0].data.get(key), "{} {key}", case["id"]);
                }
            }
            (result, expected) => panic!("{}: {:?} against {expected:?}", case["id"], result.map(|emit| emit.artifact_mutations)),
        }
    }
    for case in edits["join"].as_array().expect("cases") {
        match (join_selected_routes(&document, &selection(case)), case["fault"].as_str()) {
            (Err(fault), Some(code)) => assert_eq!(fault.code.as_str(), code, "{}", case["id"]),
            (Ok(emit), None) => {
                let [GisMapMutation::SetRouteProperty(kept), GisMapMutation::DeleteRoute(gone)] = emit.artifact_mutations.as_slice() else { panic!("{} extends and deletes", case["id"]) };
                assert_eq!((kept.feature.as_str(), gone.id.as_str()), (case["selected"][0].as_str().expect("first"), case["selected"][1].as_str().expect("second")), "{}", case["id"]);
                assert_eq!(points(&kept.value), expected(&case["points"]), "{}", case["id"]);
            }
            (result, expected) => panic!("{}: {:?} against {expected:?}", case["id"], result.map(|emit| emit.artifact_mutations)),
        }
    }
}
//#endregion 🗺️FeatureEditingVerbs

/// 🧱️ A payload edit resolves to per-key property kinds — removals first, then changed or new keys, a new key inserted
/// before the old key that follows it — and never to a whole-payload replacement.
#[test]
fn property_edits_resolve_to_per_key_kinds() {
    let payload = |entries: &[(&str, DslValue)]| DslValue::Object(entries.iter().map(|(key, value)| ((*key).to_string(), value.clone())).collect());
    let text = |value: &str| DslValue::String(value.into());
    let before = payload(&[("kind", text("marker")), ("label", text("a")), ("lon", DslValue::from(&json!(1)))]);
    let after = payload(&[("kind", text("marker")), ("zone", text("x")), ("label", text("b"))]);
    let operations = property_edit_operations("positions", "p", &before, &after);
    assert_eq!(operations.len(), 3, "{operations:?}");
    assert!(matches!(&operations[0], GisMapMutation::RemovePositionProperty(removed) if removed.key == "lon"));
    assert!(matches!(&operations[1], GisMapMutation::SetPositionProperty(added) if added.key == "zone" && added.before.as_deref() == Some("label")));
    assert!(matches!(&operations[2], GisMapMutation::SetPositionProperty(changed) if changed.key == "label" && changed.before.is_none()));
    assert!(property_edit_operations("routes", "r", &before, &before).is_empty(), "an unchanged payload emits nothing");
    let whole = property_edit_operations("regions", "g", &DslValue::Null, &after);
    assert!(matches!(whole.as_slice(), [GisMapMutation::ReplaceRegionData(_)]), "a non-object payload is replaced whole");
}

/// 🧱️ A collection patch deletes omitted features, creates new ones at their index and edits present ones by property.
#[test]
fn collection_patches_resolve_to_concrete_feature_kinds() {
    let feature = |id: &str, label: &str| MapFeature { id: id.into(), data: DslValue::from(&json!({ "id": id, "label": label })) };
    let before = vec![feature("keep", "a"), feature("gone", "b")];
    let after = vec![feature("keep", "changed"), feature("new", "c")];
    let operations = collection_patch_operations("positions", &before, &after);
    assert!(operations.iter().any(|operation| matches!(operation, GisMapMutation::DeletePosition(payload) if payload.id == "gone")));
    assert!(operations.iter().any(|operation| matches!(operation, GisMapMutation::SetPositionProperty(payload) if payload.feature == "keep" && payload.key == "label")));
    assert!(operations.iter().any(|operation| matches!(operation, GisMapMutation::CreatePosition(payload) if payload.item.id == "new")));
    assert!(!operations.iter().any(|operation| matches!(operation, GisMapMutation::ReplacePositionData(_))), "no whole-payload replacement for object payloads");
    assert!(collection_patch_operations("routes", &before, &before).is_empty(), "an unchanged collection produces no operations");
}

//#region 🧰️MapToolVerbs
/// 🧫️ The neutral map tool cases and the document they edit.
fn map_tool_cases() -> (Value, GisMapSnapshot) {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🧰️map-tools/🔣️.json")).expect("fixture");
    let document = gis_map_document_from_descriptor_json(&fixture["document"].to_string());
    (fixture, document)
}

/// 🌐️ `vertices` as the third-party `geojson` crate reads and writes them, for the geometry `kind`.
fn geojson_coordinates(kind: &str, vertices: &Value) -> Value {
    let coordinates = match kind {
        "Point" => vertices[0].clone(),
        "Polygon" => {
            let mut ring = vertices.as_array().expect("ring").clone();
            ring.push(ring[0].clone());
            json!([ring])
        }
        _ => vertices.clone(),
    };
    let geometry: geojson::Geometry = serde_json::from_value(json!({ "type": kind, "coordinates": coordinates })).expect("geojson geometry");
    serde_json::to_value(geometry).expect("geojson value")["coordinates"].clone()
}

/// ✍️ Every drawn geometry is stored vertex for vertex, or refused with its coded fault.
#[test]
fn drawn_features_follow_the_neutral_fixture() {
    let (fixture, document) = map_tool_cases();
    for case in fixture["draw"].as_array().expect("cases") {
        let payload = draw_feature::DrawFeature { collection: case["collection"].as_str().expect("collection").into(), coordinates: case["coordinates"].to_string(), label: String::new() };
        match (draw_feature::apply(&payload, &document), case["fault"].as_str()) {
            (Err(fault), Some(code)) => assert_eq!(fault.code.as_str(), code, "{}", case["id"]),
            (Ok(emit), None) => {
                let ([GisMapMutation::CreatePosition(create_position::CreatePosition { item, .. })] | [GisMapMutation::CreateRoute(create_route::CreateRoute { item, .. })] | [GisMapMutation::CreateRegion(create_region::CreateRegion { item, .. })]) = emit.artifact_mutations.as_slice() else {
                    panic!("{} must emit one creation", case["id"]);
                };
                let expected = &case["expected"];
                assert_eq!(item.id, expected["id"].as_str().expect("id"), "{}", case["id"]);
                let data = Value::from(&item.data);
                assert_eq!(data["label"], expected["id"], "{}: an empty label falls back to the id", case["id"]);
                let stored = expected["key"].as_str().map_or_else(|| json!([[data["lon"], data["lat"]]]), |key| data[key].clone());
                let kind = expected["type"].as_str().expect("type");
                assert_eq!(geojson_coordinates(kind, &stored), geojson_coordinates(kind, &expected["vertices"]), "{}", case["id"]);
            }
            (result, expected) => panic!("{}: {:?} against {expected:?}", case["id"], result.map(|emit| emit.artifact_mutations)),
        }
    }
}

/// 📍️ Vertex edits keep altitudes and holes and refuse what would break the geometry.
#[test]
fn vertex_edits_follow_the_neutral_fixture() {
    let (fixture, document) = map_tool_cases();
    for case in fixture["vertex"].as_array().expect("cases") {
        let text = |key: &str| case[key].as_str().unwrap_or_default().to_string();
        let payload = edit_vertex::EditVertex { collection: text("collection"), feature_id: text("featureId"), operation: text("operation"), ring: case["ring"].as_u64().unwrap_or_default() as u32, index: case["index"].as_u64().expect("index") as u32, lon: case["lon"].as_f64().unwrap_or_default(), lat: case["lat"].as_f64().unwrap_or_default() };
        match (edit_vertex::apply(&payload, &document), case["fault"].as_str()) {
            (Err(fault), Some(code)) => assert_eq!(fault.code.as_str(), code, "{}", case["id"]),
            (Ok(emit), None) => {
                match emit.artifact_mutations.as_slice() {
                    [GisMapMutation::SetRouteProperty(set_route_property::SetRouteProperty { value, .. })] | [GisMapMutation::SetRegionProperty(set_region_property::SetRegionProperty { value, .. })] => assert_eq!(Value::from(value), case["vertices"], "{}", case["id"]),
                    [GisMapMutation::RemoveRegionProperty(_)] => assert!(case["vertices"].is_null(), "{} must not remove the holes", case["id"]),
                    _ => panic!("{} must change one geometry property", case["id"]),
                }
            }
            (result, expected) => panic!("{}: {:?} against {expected:?}", case["id"], result.map(|emit| emit.artifact_mutations)),
        }
    }
}

/// 🎨️ Styles are stored under their document keys, invalid values are refused.
#[test]
fn feature_styles_follow_the_neutral_fixture() {
    let (fixture, document) = map_tool_cases();
    for case in fixture["style"].as_array().expect("cases") {
        let text = |key: &str| case[key].as_str().unwrap_or_default().to_string();
        let payload = set_feature_style::SetFeatureStyle { collection: text("collection"), feature_id: text("featureId"), key: text("key"), value: text("value") };
        match (set_feature_style::apply(&payload, &document), case["fault"].as_str()) {
            (Err(fault), Some(code)) => assert_eq!(fault.code.as_str(), code, "{}", case["id"]),
            (Ok(emit), None) if case["mutations"] == 0 => assert!(emit.artifact_mutations.is_empty(), "{}", case["id"]),
            (Ok(emit), None) => {
                let ([GisMapMutation::SetRouteProperty(set_route_property::SetRouteProperty { key, value, .. })] | [GisMapMutation::SetRegionProperty(set_region_property::SetRegionProperty { key, value, .. })]) = emit.artifact_mutations.as_slice() else {
                    panic!("{} must set one property", case["id"]);
                };
                assert_eq!(key, case["property"].as_str().expect("property"), "{}", case["id"]);
                assert_eq!(Value::from(value), case["stored"], "{}", case["id"]);
            }
            (result, expected) => panic!("{}: {:?} against {expected:?}", case["id"], result.map(|emit| emit.artifact_mutations)),
        }
    }
}

/// 👯️ Every selected feature is copied once under a fresh id, offset from its original.
#[test]
fn duplicating_the_selection_follows_the_neutral_fixture() {
    let (fixture, document) = map_tool_cases();
    let ids: Vec<String> = serde_json::from_value(fixture["duplicate"]["ids"].clone()).expect("ids");
    let emit = duplicate_features(&document, &ids);
    let expected = fixture["duplicate"]["created"].as_array().expect("created");
    assert_eq!(emit.artifact_mutations.len(), expected.len());
    for (mutation, expected) in emit.artifact_mutations.iter().zip(expected) {
        let (collection, item) = match mutation {
            GisMapMutation::CreatePosition(create) => ("positions", &create.item),
            GisMapMutation::CreateRoute(create) => ("routes", &create.item),
            GisMapMutation::CreateRegion(create) => ("regions", &create.item),
            other => panic!("unexpected mutation {other:?}"),
        };
        assert_eq!((collection, item.id.as_str()), (expected["collection"].as_str().expect("collection"), expected["id"].as_str().expect("id")));
        let data = Value::from(&item.data);
        assert_eq!(data["id"], expected["id"]);
        let first = match collection {
            "positions" => [data["lon"].as_f64(), data["lat"].as_f64()],
            "routes" => [data["points"][0][0].as_f64(), data["points"][0][1].as_f64()],
            _ => [data["ring"][0][0].as_f64(), data["ring"][0][1].as_f64()],
        };
        for axis in 0..2 {
            assert!((first[axis].expect("ordinate") - expected["first"][axis].as_f64().expect("ordinate")).abs() < 1e-9, "{collection}: {first:?}");
        }
    }
}

/// 🧭️ A place query resolves to a feature by id or caption, or to a `latitude, longitude`.
#[test]
fn place_queries_follow_the_neutral_fixture() {
    let (fixture, document) = map_tool_cases();
    for case in fixture["goTo"].as_array().expect("cases") {
        let targets = go_to::targets(case["query"].as_str().expect("query"), &document);
        assert_eq!(serde_json::to_value(targets).expect("targets"), case["vertices"], "{}", case["query"]);
    }
}

/// 🔎️ Partial names are folded and ranked like the map host's place finder, by the fixture both read.
#[test]
fn place_search_follows_the_shared_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost/🧪️tests/🧫️fixtures/🔎️place-search/🔣️.json")).expect("fixture");
    let text = |value: &Value| value.as_str().expect("text").to_owned();
    for case in fixture["folds"].as_array().expect("folds") {
        assert_eq!(go_to::fold(&text(&case["text"])), text(&case["folded"]), "{case}");
    }
    let places: Vec<(String, Vec<String>)> = fixture["places"].as_array().expect("places").iter().map(|place| (text(&place["id"]), place["captions"].as_array().expect("captions").iter().map(text).collect())).collect();
    for case in fixture["cases"].as_array().expect("cases") {
        let ranked = go_to::ranked(&text(&case["query"]), places.iter().map(|(id, captions)| (id.as_str(), captions.iter().map(String::as_str).collect())));
        assert_eq!(ranked.iter().map(|(_, id)| (*id).to_owned()).collect::<Vec<_>>(), case["ids"].as_array().expect("ids").iter().map(text).collect::<Vec<_>>(), "{case}");
    }
}

/// 📋️ A copied selection is GeoJSON that pastes as new features under free ids.
#[test]
fn copied_features_paste_as_new_features() {
    let (fixture, document) = map_tool_cases();
    let ids: Vec<String> = serde_json::from_value(fixture["clipboard"]["ids"].clone()).expect("ids");
    let fragment = copy_fragment(&document, &ids).expect("fragment");
    let parsed: geojson::GeoJson = fragment.dsl_text.parse().expect("third-party GeoJSON");
    let geojson::GeoJson::FeatureCollection(collection) = parsed else { panic!("a feature collection") };
    let created = fixture["clipboard"]["created"].as_u64().expect("count") as usize;
    assert_eq!(collection.features.len(), created);
    let pasted = paste_operations(&document, &fragment).expect("paste");
    assert_eq!(pasted.len(), created);
    assert!(copy_fragment(&document, &[]).is_err(), "nothing selected copies nothing");
}

/// 🆔️ A geometry result never takes an id another collection holds, since a selection names features by id alone.
#[test]
fn geometry_results_take_ids_no_collection_holds() {
    let fixture: Value = serde_json::from_str(include_str!("../🧫️fixtures/🆔️fresh-ids/🔣️.json")).expect("fixture");
    let document = gis_map_document_from_descriptor_json(&fixture["document"].to_string());
    let selection: Vec<String> = serde_json::from_value(fixture["selection"].clone()).expect("selection");
    let emit = geometry_operations::apply(&document, Operation::Hull, &selection).expect("hull");
    let [GisMapMutation::CreateRegion(create_region::CreateRegion { item, .. })] = emit.artifact_mutations.as_slice() else { panic!("one region") };
    assert_eq!(item.id, fixture["created"].as_str().expect("created"));
    let union = &fixture["union"];
    let selection: Vec<String> = serde_json::from_value(union["selection"].clone()).expect("selection");
    let document = gis_map_document_from_descriptor_json(&union["document"].to_string());
    let emit = geometry_operations::apply(&document, Operation::Union, &selection).expect("union");
    let [GisMapMutation::CreateRegion(create_region::CreateRegion { item, .. })] = emit.artifact_mutations.as_slice() else { panic!("one region") };
    assert_eq!(item.data.get("label").and_then(DslValue::as_str), union["label"].as_str(), "a skipped selected position lends nothing");
}
//#endregion 🧰️MapToolVerbs
