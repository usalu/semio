//! 🔌️ Kit in-port, clipboard maximum and window and config lane verb tests of the puzzle 5d editor. See [`super`].
use crate::editor::puzzle5d::catalog::puzzle5d_normalize_kind_weight_group;
use semio_framework_test_fixtures::fixture_text;

use super::*;

//#region 🔖️KitInPort
#[semio_framework_async_macros::async_test]
async fn add_node_uses_native_catalog_mesh_and_asymmetric_grip_template() {
    let input = parse(include_str!("🧫️fixtures/🧩️add-node-native.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("placement fixture");
    let mut app = app_with_registry();
    let args = semio_framework_pack_json::json!({ "payload": input.get("document").cloned().expect("fixture document") });
    let imported = dispatch_through_action(&mut app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)).expect("fixture import");
    let (pack, spr) = imported.requested_effects.iter().find_map(|effect| match effect {
        Effect::LoadDocument { pack, spr } => Some((pack.clone(), spr.clone())),
        _ => None,
    }).expect("fixture load effect");
    let files = store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() };
    semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load native catalog fixture");
    dispatch(&mut app, "addNode", input.get("command"), None).expect("mounted addNode");
    let projection = projection_of(&app);
    let part = projection.get("parts").and_then(Value::as_array).and_then(|parts| parts.last()).expect("placed part");
    let expected = input.get("expected").expect("expected result");
    assert_eq!(part.get("3d").and_then(|value| value.get("meshUrl")), expected.get("meshUrl"));
    let grip = part.get("grips").and_then(Value::as_array).and_then(|grips| grips.first()).expect("placed grip");
    assert_eq!(grip, expected.get("grip").expect("expected grip"));
}

#[semio_framework_async_macros::async_test]
async fn kit_in_preserves_existing_directional_compatibility() {
    let mut app = app_with_registry();
    let fixture = parse(include_str!("🧫️fixtures/compatibility-preservation.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("compatibility fixture");
    let seed = parse(include_str!("🧫️fixtures/🧩️add-node-native.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native seed");
    let mut document = seed.get("document").cloned().expect("seed document");
    document.as_object_mut().unwrap().insert("kindCompatibility".into(), fixture.get("kindCompatibility").cloned().unwrap());
    document.get_mut("kindCatalogs").and_then(|v| v.get_mut("grips")).and_then(Value::as_array_mut).unwrap().push(semio_framework_pack_json::json!({ "id": "socket-b", "label": "Socket B" }));
    let args = semio_framework_pack_json::json!({ "payload": document });
    let imported = dispatch_through_action(&mut app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)).expect("seed import");
    let (pack, spr) = imported.requested_effects.iter().find_map(|effect| match effect { Effect::LoadDocument { pack, spr } => Some((pack.clone(), spr.clone())), _ => None }).expect("seed load effect");
    let files = store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() };
    semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load seed");
    let payload: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧩️block5d-catalog.json")).unwrap();
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: payload.to_string() } };
    let mut operation = mount_original_import(&mut app, "kit:in", media).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("import catalog");
    assert_eq!(projection_of(&app).get("kindCompatibility"), fixture.get("kindCompatibility"));
}

#[semio_framework_async_macros::async_test]
async fn kit_in_block5d_profile_keeps_ordered_representation_identity_and_rejects_unknown_fields() {
    let mut app = app_with_registry();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧩️block5d-catalog.json")).expect("5d catalog fixture");
    let media = |value: &serde_json::Value| Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: value.to_string() } };
    let mut operation = mount_original_import(&mut app, "kit:in", media(&fixture)).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("5d catalog import");
    let after = projection_of(&app);
    let snapshot: Puzzle5dSnapshot = semio_framework_pack_json::from_json_str(&after.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("5d snapshot");
    let catalogs = crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&snapshot.kind_catalogs, &snapshot.kind_catalogs_extra).expect("5d catalog");
    let part = catalogs.parts.iter().find(|row| row.id == "part-a").expect("source part");
    assert_eq!(part.representations.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), vec!["rep-primary", "rep-alt"]);
    assert_eq!(part.representations.iter().map(|row| row.url.as_str()).collect::<Vec<_>>(), vec!["/mesh/🧊️capsule_J.glb", "/mesh/🧊️base.glb"]);
    assert!(part.representations.iter().all(|row| row.mime.is_empty()));
    assert_eq!(part.description, "Fixture part");
    assert_eq!(part.unit, "mm");
    assert_eq!(part.representations[0].name, "Primary");
    assert_eq!(part.representations[0].tags, vec!["detail"]);
    assert_eq!(part.representations[0].lod.as_deref(), Some("high"));
    assert_eq!(part.representations[0].description, "Primary mesh");
    let grip = catalogs.grips.iter().find(|row| row.id == "grip-kind-b").expect("unplaced grip kind");
    assert_eq!(grip.code.as_deref(), Some("Unplaced"));
    assert_eq!(grip.label.as_deref(), Some("Unplaced B"));
    assert_eq!(grip.color, "#fedcba");
    let mut repeat = mount_original_import(&mut app, "kit:in", media(&fixture)).await;
    finish_original_import(&mut app, "kit:in", &mut repeat).await.expect("5d catalog redelivery");
    assert_eq!(projection_of(&app), after);
    let mut unknown = fixture.clone();
    unknown["parts"][0]["angle"] = serde_json::json!(1.0);
    let mut duplicate = fixture.clone();
    duplicate["parts"][0]["representations"][1]["id"] = duplicate["parts"][0]["representations"][0]["id"].clone();
    let mut conflict = fixture.clone();
    conflict["parts"][0]["name"] = serde_json::json!("conflicting identity");
    let mut empty_url = fixture.clone();
    empty_url["parts"][0]["representations"][1]["url"] = serde_json::json!("");
    let mut rope = fixture.clone();
    rope["grips"][1]["defaultRopeKind"] = serde_json::json!("unsupported-rope");
    for invalid in [unknown, duplicate, conflict, empty_url, rope] {
        let mut rejected = mount_original_import(&mut app, "kit:in", media(&invalid)).await;
        finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("invalid 5d catalog must fail");
        assert_eq!(projection_of(&app), after, "rejection cannot publish partial catalog");
    }
}


#[semio_framework_async_macros::async_test]
async fn kit_in_block5d_resolves_existing_rope_and_fastener_atomically() {
    let mut app = app_with_registry();
    let seed = parse(include_str!("🧫️fixtures/🧩️add-node-native.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut document = seed.get("document").cloned().unwrap();
    let catalogs = document.get_mut("kindCatalogs").unwrap();
    catalogs.as_object_mut().unwrap().insert("ropes".into(), semio_framework_pack_json::json!([{ "id": "rope-a", "name": "Rope", "label": "Rope A", "defaultFastenerKind": "fastener-a" }]));
    catalogs.as_object_mut().unwrap().insert("fasteners".into(), semio_framework_pack_json::json!([{ "id": "fastener-a", "name": "Fastener", "label": "Fastener A" }]));
    let args = semio_framework_pack_json::json!({ "payload": document });
    let imported = dispatch_through_action(&mut app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)).unwrap();
    let (pack, spr) = imported.requested_effects.iter().find_map(|effect| match effect { Effect::LoadDocument { pack, spr } => Some((pack.clone(), spr.clone())), _ => None }).unwrap();
    let files = store::os_store::serialization::ArtifactPackFiles { pack, spr, ops: String::new() };
    semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    let before = projection_of(&app);
    let mut fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧩️block5d-catalog.json")).unwrap();
    fixture["grips"][1]["defaultRopeKind"] = serde_json::json!("rope-a");
    let media = |value: &serde_json::Value| Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: value.to_string() } };
    let mut operation = mount_original_import(&mut app, "kit:in", media(&fixture)).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("resolve destination rope");
    let after = projection_of(&app);
    let snapshot: Puzzle5dSnapshot = semio_framework_pack_json::from_json_str(&after.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let catalog = crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&snapshot.kind_catalogs, &snapshot.kind_catalogs_extra).unwrap();
    assert_eq!(catalog.grips.iter().find(|row| row.id == "grip-kind-b").unwrap().default_rope_kind, "rope-a");
    assert_eq!(catalog.ropes.iter().find(|row| row.id == "rope-a").unwrap().default_fastener_kind, "fastener-a");
    assert_eq!(catalog.fasteners.iter().filter(|row| row.id == "fastener-a").count(), 1);
    let mut repeat = mount_original_import(&mut app, "kit:in", media(&fixture)).await;
    finish_original_import(&mut app, "kit:in", &mut repeat).await.expect("redelivery");
    assert_eq!(projection_of(&app), after);
    fixture["grips"][1]["defaultRopeKind"] = serde_json::json!("missing");
    let mut rejected = mount_original_import(&mut app, "kit:in", media(&fixture)).await;
    finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("unknown rope");
    assert_eq!(projection_of(&app), after);
    fixture["grips"][1]["defaultRopeKind"] = serde_json::json!("");
    let mut conflict = mount_original_import(&mut app, "kit:in", media(&fixture)).await;
    finish_original_import(&mut app, "kit:in", &mut conflict).await.expect_err("conflicting binding");
    assert_eq!(projection_of(&app), after);
    dispatch(&mut app, "undo", None, None).expect("undo catalog import");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn block_catalog_geometry_file_merges_through_the_mounted_import_action() {
    let fixture = parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let name = fixture["download"]["filename"].as_str().unwrap();
    let dispatch_catalog = |app: &mut _, text: String| {
        let args = semio_framework_pack_json::json!({"name": name, "payload": text});
        dispatch_through_action(app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args))
    };
    let json = fixture["wire"].to_string();
    let mime = fixture["download"]["mimeType"].as_str().unwrap();
    let encoded = semio_framework_io_base64::base64_standard_encode(json.as_bytes());
    let imported = dispatch_catalog(&mut app, format!("data:{mime};base64,{encoded}")).expect("mounted catalog import");
    assert!(!imported.requested_effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. })));
    let committed = projection_of(&app);
    assert_eq!(committed.get("parts"), before.get("parts"));
    let typed = app.snapshot().expect("imported catalog");
    let state = typed.typed();
    let catalog = crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).unwrap();
    let part = catalog.parts.iter().find(|row| row.id == "part-a").expect("imported catalog kind");
    assert_eq!(part.presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
    let view = part.block_source.as_ref().expect("imported Block preview context");
    assert_eq!(view.compatibility.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), ["compatibility-0", "symmetric-join"]);
    assert!(state.kind_compatibility.iter().any(|rule| rule.source == "gk-a" && rule.target == "gk-b" && !rule.bidirectional));
    assert!(state.kind_compatibility.iter().any(|rule| rule.source == "gk-b" && rule.target == "gk-a" && rule.bidirectional));
    assert_eq!(view.camera2d[0].to_bits(), (-0.0f64).to_bits());
    assert_eq!(view.camera3d, [30.0, -30.0, 20.0, 7.0, 0.0, 3.0, 3.0]);
    assert_eq!(view.description, "Preview étagère");
    assert_eq!(view.variant.as_deref(), Some("édition 🧊"));
    assert_eq!(part.attributes.iter().map(|attribute| attribute.value.as_str()).collect::<Vec<_>>(), ["béton", "secondary"]);
    assert_eq!(part.authors.iter().map(|author| author.email.as_deref()).collect::<Vec<_>>(), [None, Some(""), Some("example@example.com")]);
    drop(typed);
    dispatch_catalog(&mut app, fixture["wire"].to_string()).expect("idempotent file import");
    dispatch_catalog(&mut app, "{\"schema\":0}".into()).expect("malformed file is refused by the action");
    assert_eq!(projection_of(&app), committed);
    dispatch(&mut app, "undo", None, None).expect("one undo removes the imported catalog");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn staged_large_geometry_catalog_retains_exact_root_and_undoes_atomically() {
    use crate::editor::puzzle5d::session::geometry::geometry_bundle_fixture;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    let (manifest, _, _) = geometry_bundle_fixture(1);
    let url = format!("semio-blob:{}:1440388b", "a".repeat(64));
    let assets = format!(r#"{{"1":"{url}"}}"#);
    let args = semio_framework_pack_json::json!({"name": "bracket.puzzle-catalog.zip", "payload": manifest, "fileCatalog": "block5d.catalog.geometry.v2", "fileCatalogAssets": assets});
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let imported = dispatch_through_action(&mut app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)).expect("staged catalog import");
    assert!(!imported.requested_effects.iter().any(|effect| matches!(effect, Effect::LoadDocument { .. })));
    let committed = projection_of(&app);
    let snapshot = app.snapshot().expect("imported catalog");
    let state = snapshot.typed();
    let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).expect("catalog");
    let part = catalog.parts.iter().find(|row| row.id == "part-a").expect("imported part");
    assert_eq!(part.representations[1].url, url);
    drop(snapshot);
    dispatch_through_action(&mut app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)).expect("idempotent staged import");
    assert_eq!(projection_of(&app), committed);
    dispatch(&mut app, "undo", None, None).expect("undo staged catalog");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn staged_catalog_refusal_is_attributed_and_leaves_the_document_unchanged() {
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let assets = format!(r#"{{"1":"semio-blob:{}:1440388b"}}"#, "a".repeat(64));
    for (payload, code) in [("{}".to_owned(), "puzzle5d.catalog.invalid"), ("x".repeat(16 * 1024 + 1), "puzzle5d.catalog.capacity")] {
        let args = semio_framework_pack_json::json!({"name":"bracket.puzzle-catalog.zip", "payload":payload, "fileCatalog":"block5d.catalog.geometry.v2", "fileCatalogAssets":assets.clone()});
        let fault = match dispatch_through_action(&mut app, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)) {
            Ok(_) => panic!("staged catalog refusal was accepted"),
            Err(fault) => fault,
        };
        assert_eq!(fault.origin, semio_plugin::FaultOrigin::App);
        assert_eq!(fault.code.as_str(), code);
        assert_eq!(projection_of(&app), before);
    }
}

/// 💾️ A staged 5D catalog keeps its byte root and placed mesh across actual app saves.
#[semio_framework_async_macros::async_test]
async fn staged_catalog_placement_and_root_survive_app_save_and_reopen() {
    use crate::editor::puzzle5d::session::geometry::geometry_bundle_fixture;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    let law: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/catalog-byte-save.json")).unwrap();
    let (manifest, _, _) = geometry_bundle_fixture(law["ordinal"].as_u64().unwrap() as usize);
    let root = law["rootHex"].as_str().unwrap();
    let size = law["byteSize"].as_u64().unwrap();
    let url = format!("semio-blob:{root}:{size}b");
    let assets = format!(r#"{{"{}":"{url}"}}"#, law["ordinal"].as_u64().unwrap());
    let args = semio_framework_pack_json::json!({"name":"bracket.puzzle-catalog.zip", "payload":manifest, "fileCatalog":"block5d.catalog.geometry.v2", "fileCatalogAssets":assets});
    let mut original = app_with_registry();
    dispatch_through_action(&mut original, "importSnapshot", &semio_framework_pack_json::to_dsl_value(&args)).expect("import staged catalog");
    let placement = semio_framework_pack_json::json!({"partKind":law["partKind"].as_str().unwrap(), "x":law["x"].as_f64().unwrap(), "y":law["y"].as_f64().unwrap()});
    dispatch(&mut original, "addPartKind", Some(&placement), None).expect("place imported kind");
    let expected = projection_of(&original);
    for form in ["text", "pack"] {
        let mut reopened = app_with_registry();
        if form == "text" {
            let saved = original.document_text().await.expect("save text");
            semio_plugin::artifact_app_laws::load_document_text(&mut reopened.0, &saved, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.expect("reopen text");
        } else {
            let saved = original.document_pack().await.expect("save pack");
            semio_plugin::artifact_app_laws::load_document(&mut reopened.0, &saved, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await.expect("reopen pack");
        }
        assert_eq!(projection_of(&reopened), expected, "{form} preserves the imported catalog and placement");
        let snapshot = reopened.snapshot().expect("reopened snapshot");
        let state = snapshot.typed();
        let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).expect("reopened catalog");
        let kind = catalog.parts.iter().find(|row| row.id == law["partKind"].as_str().unwrap()).expect("reopened kind");
        assert_eq!(kind.representations[law["ordinal"].as_u64().unwrap() as usize].url, url);
        let placed = state.parts.last().expect("reopened placed part");
        assert_eq!(state.part_mesh_url(placed), Some(url.as_str()));
        let mut roots = [semio_os_kernel::ByteReference { root: [0; 32], byte_size: 0 }; 8];
        let count = Puzzle5dPlayApp::snapshot_byte_references(&snapshot, &mut roots, &mut |_| true).expect("byte-root scan");
        assert!(roots[..count].iter().any(|reference| reference.root == [0xaa; 32] && reference.byte_size == size));
        drop(snapshot);
        close_app(&mut reopened);
    }
    close_app(&mut original);
}

#[semio_framework_async_macros::async_test]
async fn block_catalog_geometry_bundle_mounts_binary_mesh_into_the_catalog() {
    use crate::editor::puzzle5d::session::geometry::geometry_bundle_fixture;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    let (_, original, bundle) = geometry_bundle_fixture(1);
    let params = |bytes: &[u8]| {
        let payload = format!("data:application/zip;base64,{}", semio_framework_io_base64::base64_standard_encode(bytes));
        semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({"name":"bracket.puzzle-catalog.zip","payload":payload}))
    };
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let invalid = geometry_bundle_fixture(0).2;
    dispatch_through_action(&mut app, "importSnapshot", &params(&invalid)).expect("refuse a differently owned asset");
    assert_eq!(projection_of(&app), before);
    dispatch_through_action(&mut app, "importSnapshot", &params(&bundle)).expect("mount catalog archive");
    let snapshot = app.snapshot().expect("imported catalog");
    let state = snapshot.typed();
    let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).unwrap();
    let part = catalog.parts.iter().find(|row| row.id == "part-a").expect("mounted catalog kind");
    let url = &part.representations[1].url;
    let encoded = url.strip_prefix("data:model/gltf-binary;base64,").unwrap();
    assert_eq!(semio_framework_io_base64::base64_standard_decode(encoded).unwrap(), original);
    drop(snapshot);
    dispatch(&mut app, "undo", None, None).expect("undo complete archive import");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn kit_in_geometry_bundle_transfers_intrinsic_bytes_and_is_undoable() {
    use crate::editor::puzzle5d::session::geometry::{geometry_bundle_fixture, media::{GEOMETRY_BUNDLE_SCHEMA, GEOMETRY_MEDIA_SCHEMA}};
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    use semio_framework_value::{DslValue, ToValue};
    use semio_plugin::{MediaArtifact, MediaArtifactDescriptor, MediaWireFormat, artifact_app_laws::consume_media};
    let (_, original, bundle) = geometry_bundle_fixture(1);
    let kind = MediaType { class: MediaClass::Kit, form: MediaForm::Type };
    let wire = |schema: &str, value: DslValue| {
        let descriptor = MediaArtifactDescriptor {
            edge_id: None, port_id: Some("geometry:out".into()), kind_id: None,
            media_type: Some(kind), wire: MediaWireFormat::Intrinsic { schema: schema.into() }, blob_hash: None,
        };
        let descriptor_wire = store::pack_rt::encode_wire_value(&descriptor.to_value());
        let transported = store::pack_rt::decode_wire_value(&descriptor_wire).unwrap();
        MediaArtifact {
            descriptor: semio_framework_value::FromValue::from_value(transported).unwrap(),
            data: store::pack_rt::encode_wire_value(&value),
        }
    };
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let malformed = wire(GEOMETRY_BUNDLE_SCHEMA, DslValue::String("not archive bytes".into()));
    assert!(consume_media(&mut app.0, "kit:in", malformed, app.1.cx()).await.is_err());
    assert_eq!(projection_of(&app), before);
    let bundled = wire(GEOMETRY_BUNDLE_SCHEMA, DslValue::Bytes(bundle));
    let mut malformed_pack = bundled.clone();
    malformed_pack.data.push(0);
    assert!(consume_media(&mut app.0, "kit:in", malformed_pack, app.1.cx()).await.is_err());
    assert_eq!(projection_of(&app), before);
    consume_media(&mut app.0, "kit:in", bundled.clone(), app.1.cx()).await.expect("import live ZIP media");
    let committed = projection_of(&app);
    let snapshot = app.snapshot().expect("imported catalog");
    let state = snapshot.typed();
    let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).unwrap();
    let part = catalog.parts.iter().find(|row| row.id == "part-a").expect("imported part");
    let encoded = part.representations[1].url.strip_prefix("data:model/gltf-binary;base64,").unwrap();
    assert_eq!(semio_framework_io_base64::base64_standard_decode(encoded).unwrap(), original);
    assert!(state.kind_compatibility.iter().any(|rule| rule.source == "gk-a" && rule.target == "gk-b"));
    drop(snapshot);
    consume_media(&mut app.0, "kit:in", bundled, app.1.cx()).await.expect("repeated archive media is idempotent");
    assert_eq!(projection_of(&app), committed);
    dispatch(&mut app, "undo", None, None).expect("undo complete live archive import");
    assert_eq!(projection_of(&app), before);

    let fixture = parse(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let inline = wire(GEOMETRY_MEDIA_SCHEMA, DslValue::String(fixture["wire"].to_string()));
    consume_media(&mut app.0, "kit:in", inline, app.1.cx()).await.expect("import live inline JSON");
    let snapshot = app.snapshot().expect("inline catalog");
    let state = snapshot.typed();
    let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).unwrap();
    let part = catalog.parts.iter().find(|row| row.id == "part-a").expect("inline part");
    assert_eq!(part.representations[1].url, fixture["wire"]["representations"][1]["url"].as_str().unwrap());
    drop(snapshot);
    dispatch(&mut app, "undo", None, None).expect("undo complete inline import");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn catalog_bundle_input_mounts_intrinsic_bytes_and_refuses_other_bindings() {
    use crate::editor::puzzle5d::session::geometry::{geometry_bundle_fixture, media::{GEOMETRY_5D_PORT, GEOMETRY_BUNDLE_PORT, GEOMETRY_BUNDLE_SCHEMA, GEOMETRY_MEDIA_SCHEMA}};
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    use semio_framework_value::DslValue;

    let (_, original, bundle) = geometry_bundle_fixture(1);
    let media_type = MediaType { class: MediaClass::Kit, form: MediaForm::Type };
    let media = |schema: &str, value| Media { media_type, payload: semio_plugin::MediaPayload::Intrinsic { schema: schema.into(), value } };
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let refused = [
        (GEOMETRY_5D_PORT, media(GEOMETRY_BUNDLE_SCHEMA, DslValue::Bytes(bundle.clone()))),
        (GEOMETRY_BUNDLE_PORT, media(GEOMETRY_MEDIA_SCHEMA, DslValue::String("{}".into()))),
        (GEOMETRY_BUNDLE_PORT, media(GEOMETRY_BUNDLE_SCHEMA, DslValue::Bytes(geometry_bundle_fixture(0).2))),
    ];
    for (port, payload) in refused {
        let mut operation = mount_original_import(&mut app, port, payload).await;
        finish_original_import(&mut app, port, &mut operation).await.expect_err("the port, schema and attachment owner must match");
        assert_eq!(projection_of(&app), before);
    }
    let mut operation = mount_original_import(&mut app, GEOMETRY_BUNDLE_PORT, media(GEOMETRY_BUNDLE_SCHEMA, DslValue::Bytes(bundle))).await;
    finish_original_import(&mut app, GEOMETRY_BUNDLE_PORT, &mut operation).await.expect("publish typed 5D bundle");
    let snapshot = app.snapshot().unwrap();
    let state = snapshot.typed();
    let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).unwrap();
    let part = catalog.parts.iter().find(|row| row.id == "part-a").unwrap();
    let encoded = part.representations[1].url.strip_prefix("data:model/gltf-binary;base64,").unwrap();
    assert_eq!(semio_framework_io_base64::base64_standard_decode(encoded).unwrap(), original);
    assert!(state.kind_compatibility.iter().any(|rule| rule.source == "gk-a" && rule.target == "gk-b"));
}

#[test]
fn catalog5d_input_contract_matches_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/catalog5d-port.json")).unwrap();
    let io = Puzzle5dPlayApp::io().unwrap();
    for row in fixture["ports"].as_array().unwrap() {
        let port = io.ports.iter().find(|port| port.id == row["id"].as_str().unwrap()).expect("declared input");
        assert_eq!(port.kind_id.as_deref(), row["kind"].as_str());
    }
    let media_type = MediaType { class: MediaClass::Kit, form: MediaForm::Type };
    for row in fixture["structured"].as_array().unwrap() {
        assert_eq!(Puzzle5dPlayApp::accepts_original_structured_media(row["port"].as_str().unwrap(), row["schema"].as_str().unwrap(), &media_type), row["accepted"].as_bool().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn catalog5d_input_mounts_exact_geometry_and_rejects_foreign_schema() {
    use crate::editor::puzzle5d::session::geometry::media::GEOMETRY_MEDIA_SCHEMA;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json")).unwrap();
    let media = |schema: &str| Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: schema.into(), json: fixture["wire"].to_string() } };
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let mut rejected = mount_original_import(&mut app, "catalog5d:in", media("kit.catalog")).await;
    finish_original_import(&mut app, "catalog5d:in", &mut rejected).await.expect_err("foreign schema must fail");
    assert_eq!(projection_of(&app), before);
    let mut operation = mount_original_import(&mut app, "catalog5d:in", media(GEOMETRY_MEDIA_SCHEMA)).await;
    finish_original_import(&mut app, "catalog5d:in", &mut operation).await.expect("publish 5D geometry");
    let snapshot = app.snapshot().unwrap();
    let state = snapshot.typed();
    let catalog = kind_catalogs_of(&state.kind_catalogs, &state.kind_catalogs_extra).unwrap();
    let part = catalog.parts.iter().find(|row| row.id == "part-a").unwrap();
    assert_eq!(part.representations[1].url, fixture["wire"]["representations"][1]["url"].as_str().unwrap());
    assert_eq!(part.block_source.as_ref().unwrap().compatibility.len(), 2);
}

#[semio_framework_async_macros::async_test]
async fn kit_in_exact_geometry_is_atomic_idempotent_and_undoable() {
    use crate::editor::puzzle5d::session::geometry::media::GEOMETRY_MEDIA_SCHEMA;
    use crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🖐️5d/🧪️tests/🔣️catalog-geometry.json")).unwrap();
    let wire = fixture["wire"].clone();
    let media_type = MediaType { class: MediaClass::Kit, form: MediaForm::Type };
    assert!(Puzzle5dPlayApp::accepts_original_structured_media("kit:in", GEOMETRY_MEDIA_SCHEMA, &media_type));
    let media = |wire: &serde_json::Value| Media { media_type, payload: semio_plugin::MediaPayload::Structured {
        schema: GEOMETRY_MEDIA_SCHEMA.into(), json: wire.to_string(),
    } };
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let mut operation = mount_original_import(&mut app, "kit:in", media(&wire)).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("publish exact geometry");

    let committed = projection_of(&app);
    let snapshot = app.snapshot().expect("live Puzzle document");
    let typed = snapshot.typed();
    let catalog = kind_catalogs_of(&typed.kind_catalogs, &typed.kind_catalogs_extra).expect("exact catalog");
    let part = catalog.parts.iter().find(|row| row.id == "part-a").expect("imported part");
    assert_eq!(part.presentation_2d.as_ref().unwrap().width.unwrap().to_bits(), (-0.0f64).to_bits());
    let view = part.block_source.as_ref().expect("imported Block preview context");
    assert_eq!(view.compatibility.iter().map(|rule| rule.id.as_str()).collect::<Vec<_>>(), ["compatibility-0", "symmetric-join"]);
    assert!(typed.kind_compatibility.iter().any(|rule| rule.source == "gk-a" && rule.target == "gk-b" && !rule.bidirectional));
    assert!(typed.kind_compatibility.iter().any(|rule| rule.source == "gk-b" && rule.target == "gk-a" && rule.bidirectional));
    assert_eq!(view.camera2d[0].to_bits(), (-0.0f64).to_bits());
    assert_eq!(view.camera3d, [30.0, -30.0, 20.0, 7.0, 0.0, 3.0, 3.0]);
    assert_eq!(view.description, "Preview étagère");
    assert_eq!(view.variant.as_deref(), Some("édition 🧊"));
    assert_eq!(part.attributes.iter().map(|attribute| attribute.value.as_str()).collect::<Vec<_>>(), ["béton", "secondary"]);
    assert_eq!(part.authors.iter().map(|author| author.email.as_deref()).collect::<Vec<_>>(), [None, Some(""), Some("example@example.com")]);
    assert_eq!(part.presentation_3d.as_ref().unwrap().scale, Some([2.0, 3.0, 4.0]));
    assert_eq!(part.representations.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["reference", "capsule-shell"]);
    assert!(part.representations[0].url.is_empty());
    assert_eq!(part.representations[0].attributes[0].value, "reference only");
    assert_eq!(part.representations[1].attributes[0].value, "émaillé");
    assert_eq!(part.representations[1].attributes[1].definition.as_deref(), Some(""));
    assert_eq!(part.representations[1].url, "/mesh/🧊️capsule_J.glb");
    assert_eq!(part.grips[0].id, "g-asym");
    drop(snapshot);

    let mut repeat = mount_original_import(&mut app, "kit:in", media(&wire)).await;
    finish_original_import(&mut app, "kit:in", &mut repeat).await.expect("identical import");
    assert_eq!(projection_of(&app), committed);
    let mut conflict = wire.clone();
    conflict["presentation2d"]["width"]["bits"] = serde_json::json!("0000000000000000");
    let mut rejected = mount_original_import(&mut app, "kit:in", media(&conflict)).await;
    finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("changed signed zero must conflict");
    assert_eq!(projection_of(&app), committed);
    let mut view_conflict = wire.clone();
    view_conflict["blockSource"]["camera2d"][0]["bits"] = serde_json::json!("0000000000000000");
    let mut rejected = mount_original_import(&mut app, "kit:in", media(&view_conflict)).await;
    finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("changed camera signed zero must conflict");
    assert_eq!(projection_of(&app), committed);
    let mut variant_conflict = wire.clone();
    variant_conflict["blockSource"]["variant"] = serde_json::json!("another edition");
    let mut rejected = mount_original_import(&mut app, "kit:in", media(&variant_conflict)).await;
    finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("changed Block variant must conflict");
    assert_eq!(projection_of(&app), committed);
    for (field, replacement) in [("target", serde_json::json!("unavailable-grip-kind")), ("bidirectional", serde_json::json!(true))] {
        let mut bad_rule = wire.clone();
        bad_rule["blockSource"]["compatibility"][0][field] = replacement;
        let mut rejected = mount_original_import(&mut app, "kit:in", media(&bad_rule)).await;
        finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("the invalid rule must refuse the whole import");
        assert_eq!(projection_of(&app), committed);
    }
    let mut unresolved_rope = wire;
    unresolved_rope["gripKinds"][0]["defaultRopeKind"] = serde_json::json!("absent-rope");
    let mut rejected = mount_original_import(&mut app, "kit:in", media(&unresolved_rope)).await;
    finish_original_import(&mut app, "kit:in", &mut rejected).await.expect_err("named rope must exist in the target catalog");
    assert_eq!(projection_of(&app), committed);

    let args = semio_framework_pack_json::json!({"kind": "part-a", "x": 180.0, "y": 120.0});
    dispatch(&mut app, "addNode", Some(&args), None).expect("place imported geometry");
    let snapshot = app.snapshot().expect("placed Puzzle part");
    let placed = snapshot.typed().parts.iter().last().expect("placed part");
    assert_eq!(placed.part_2d.shape.as_deref(), Some("rectangle"));
    assert_eq!(placed.part_2d.width.unwrap().to_bits(), (-0.0f64).to_bits());
    assert_eq!(placed.part_2d.height, Some(14.0));
    assert_eq!(placed.part_2d.icon_kind.as_deref(), Some("crown"));
    assert_eq!(placed.part_3d.mesh_url.as_deref(), Some("/mesh/🧊️capsule_J.glb"));
    assert_eq!(placed.part_3d.scale, Some(crate::standards::v1::subsets::any::schema::document_records::Puzzle5dScale::Vec3([2.0, 3.0, 4.0])));
    assert_eq!(placed.part_3d.orientation.unwrap()[2].to_bits(), 0x3fe6_a09e_667f_3bcd);
    assert_eq!(placed.grips[0].id, "g-asym");
    drop(snapshot);
    dispatch(&mut app, "undo", None, None).expect("revert part placement");
    assert_eq!(projection_of(&app), committed);

    dispatch(&mut app, "undo", None, None).expect("revert catalog import");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn kit_in_block5d_cancelled_mount_does_not_publish_catalog() {
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let fixture = include_str!("🧫️fixtures/🧩️block5d-catalog.json");
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: fixture.into() } };
    let mut operation = mount_original_import(&mut app, "kit:in", media).await;
    app.1.cx().original_cancel_token().cancel_now();
    let _ = finish_original_import(&mut app, "kit:in", &mut operation).await;
    assert_eq!(projection_of(&app), before, "cancelled import cannot publish catalog mutations");
}

#[semio_framework_async_macros::async_test]
async fn kit_in_retained_import_media_dispatches_the_exact_factory_and_applies_canonical_output() {
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let fragment = serde_json::json!({
        "schema": "manifest",
        "objectKinds": [{
            "id": "retained-capsule",
            "name": "retained-capsule",
            "label": "Retained Capsule",
            "meshUrl": "/mesh/retained-capsule.glb",
            "vortices": [{ "id": "v0", "vortexKind": "retained-door", "position": [0.0, 0.0, 0.0], "direction": [0.0, 1.0, 0.0], "radius": 0.3 }],
        }],
        "vortexKinds": [{ "id": "retained-door", "name": "retained-door", "label": "Retained Door", "color": "#ff0000", "defaultCableKind": "" }],
        "cableKinds": [],
        "attractionKinds": [],
        "kindCompatibility": [{ "source": "retained-door", "target": "retained-door", "bidirectional": true }],
    });
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: fragment.to_string() } };
    let mut operation = mount_original_import(&mut app, "kit:in", media).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("retained kit:in dispatch");
    let after = projection_of(&app);
    assert_ne!(after, before, "exact retained import must apply its completion output");
    let snapshot: Puzzle5dSnapshot = semio_framework_pack_json::from_json_str(&after.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("retained projection deserializes");
    let catalogs = crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&snapshot.kind_catalogs, &snapshot.kind_catalogs_extra).expect("retained catalog replacement applied");
    let part = catalogs.parts.iter().find(|part| part.id == "retained-capsule").expect("retained part catalog row");
    assert_eq!(part.grips.first().and_then(|grip| grip.grip_kind.as_deref()), Some("retained-door"));
    assert!(catalogs.grips.iter().any(|grip| grip.id == "retained-door"));
}

#[semio_framework_async_macros::async_test]
async fn kit_in_retained_import_media_enforces_exact_media_max_plus_one_before_decode() {
    let prefix = r#"{"objectKinds":[],"vortexKinds":[{"id":"grip","name":"Grip","label":""#;
    let suffix = r##"","color":"#fff","defaultCableKind":""}],"kindCompatibility":[]}"##;
    let label = "x".repeat(PUZZLE5D_IMPORT_MEDIA_BYTES.checked_sub(prefix.len() + suffix.len()).expect("retained max fixture shell"));
    let maximum = format!("{prefix}{label}{suffix}");
    assert_eq!(maximum.len(), PUZZLE5D_IMPORT_MEDIA_BYTES);
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let exact = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: maximum.clone() } };
    let mut operation = mount_original_import(&mut app, "kit:in", exact).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("exact media maximum retained dispatch");
    let after_exact = projection_of(&app);
    assert_ne!(after_exact, before, "exact media maximum applies the catalog edit");
    let plus_one = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: format!("{maximum} ") } };
    let mut operation = mount_original_import(&mut app, "kit:in", plus_one).await;
    let error = finish_original_import(&mut app, "kit:in", &mut operation).await.expect_err("media maximum plus one must fail before decoding");
    assert!(format!("{error:?}").contains("predecode cap"), "the plus-one refusal must be the predecode cap, got {error:?}");
    assert_eq!(projection_of(&app), after_exact, "rejected plus-one media must not mutate the document");
}

/// 🔌️ The flagship `kit:in` seam: feeding a `kit.catalog` fragment shaped exactly like
/// block3d's `puzzle3d_catalog_fragment` (`objectKinds`/`vortexKinds`, camelCase) through
/// the mounted media producer must normalize `objectKinds` into the typed
/// `kindCatalogs.parts` (with each per-object `vortices[]` entry becoming a grip template) and
/// `vortexKinds` into `kindCatalogs.grips`, and publish both in the document.
#[semio_framework_async_macros::async_test]
async fn kit_in_retained_import_media_upserts_part_and_grip_kinds_into_kind_catalogs() {
    let mut app = app_with_registry();
    let fragment = serde_json::json!({
        "schema": "manifest",
        "objectKinds": [{
            "id": "capsule",
            "name": "capsule",
            "label": "Capsule",
            "meshUrl": "/mesh/capsule.glb",
            "vortices": [{ "id": "v0", "vortexKind": "door", "position": [0.0, 0.0, 0.0], "direction": [0.0, 1.0, 0.0], "radius": 0.3 }],
        }],
        "vortexKinds": [{ "id": "door", "name": "door", "label": "Door", "color": "#ff0000", "defaultCableKind": "" }],
        "cableKinds": [],
        "attractionKinds": [],
        "kindCompatibility": [{ "source": "door", "target": "door", "bidirectional": true }],
    });
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: fragment.to_string() } };

    let before = projection_of(&app);
    let mut operation = mount_original_import(&mut app, "kit:in", media).await;
    finish_original_import(&mut app, "kit:in", &mut operation).await.expect("retained kit:in import succeeds");
    let next_projection = projection_of(&app);
    assert_ne!(next_projection, before, "importing a non-empty fragment must publish a document edit");

    let next_snapshot: Puzzle5dSnapshot = semio_framework_pack_json::from_json_str(&next_projection.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("next_projection deserializes as Puzzle5dSnapshot");
    let catalogs = crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&next_snapshot.kind_catalogs, &next_snapshot.kind_catalogs_extra).expect("parts catalog present");
    let capsule = catalogs.parts.iter().find(|entry| entry.id == "capsule").expect("the imported part kind must appear in kindCatalogs.parts");
    assert_eq!(capsule.representations.first().map(|representation| representation.url.as_str()), Some("/mesh/capsule.glb"));
    assert_eq!(capsule.grips.first().and_then(|grip| grip.grip_kind.as_deref()), Some("door"), "the per-part grip template keeps its gripKind after normalization");
    assert_eq!(capsule.grips.first().map(|grip| grip.point), Some([0.0, 0.0, 0.0]));
    assert_eq!(capsule.grips.first().map(|grip| grip.direction), Some([0.0, 1.0, 0.0]));
    assert_eq!(capsule.grips.first().and_then(|grip| grip.radius), Some(0.3));

    let door = catalogs.grips.iter().find(|entry| entry.id == "door").expect("the imported grip kind must appear in kindCatalogs.grips");
    assert_eq!(door.default_rope_kind.as_str(), "", "defaultCableKind maps onto defaultRopeKind (a naming judgment call — see import_media's doc comment)");

    let compatibility = next_projection.pointer("/kindCompatibility").and_then(Value::as_array).expect("kind compatibility present");
    assert!(compatibility.iter().any(|entry| entry.get("source").and_then(Value::as_str) == Some("door") && entry.get("target").and_then(Value::as_str) == Some("door")));
}

/// 🔁️ Re-importing the SAME fragment (simulating a second producer edge, or a redelivered
/// message on a `multiplicity: Many` port) must upsert idempotently — no duplicate rows.
#[semio_framework_async_macros::async_test]
async fn kit_in_retained_import_media_is_idempotent_on_repeated_delivery() {
    let mut app = app_with_registry();
    let fragment = serde_json::json!({
        "objectKinds": [{ "id": "capsule", "name": "capsule", "label": "Capsule", "meshUrl": "/mesh/capsule.glb", "vortices": [] }],
        "vortexKinds": [],
        "cableKinds": [],
        "attractionKinds": [],
        "kindCompatibility": [],
    });
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: fragment.to_string() } };

    let mut first = mount_original_import(&mut app, "kit:in", media.clone()).await;
    finish_original_import(&mut app, "kit:in", &mut first).await.expect("first kit import succeeds");
    let first_projection = projection_of(&app);
    let mut second = mount_original_import(&mut app, "kit:in", media).await;
    finish_original_import(&mut app, "kit:in", &mut second).await.expect("repeated kit import succeeds");
    let current = projection_of(&app);
    assert_eq!(current, first_projection, "repeated kit import preserves the canonical document");
    let current_snapshot: Puzzle5dSnapshot = semio_framework_pack_json::from_json_str(&current.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("current deserializes as Puzzle5dSnapshot");
    let catalogs = crate::standards::v1::subsets::any::schema::kind_catalogs::kind_catalogs_of(&current_snapshot.kind_catalogs, &current_snapshot.kind_catalogs_extra).expect("parts catalog present");
    assert_eq!(catalogs.parts.iter().filter(|entry| entry.id == "capsule").count(), 1, "repeated delivery of the same fragment must upsert, never duplicate");
}


#[semio_framework_async_macros::async_test]
async fn kit_in_keeps_the_catalog_member_in_the_native_archive() {
    use semio_plugin::{PluginApp, artifact_app_laws as laws};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️fixtures/🧰️catalog-archive.json")).expect("kit archive fixture");
    let port = fixture["port"].as_str().unwrap();
    let schema = fixture["schema"].as_str().unwrap();
    let mut app = app_with_registry();
    let mut members = Vec::new();
    for fragment in fixture["deliveries"].as_array().unwrap() {
        let media = Media {
            media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
            payload: semio_plugin::MediaPayload::Structured { schema: schema.into(), json: fragment.to_string() },
        };
        let mut operation = mount_original_import(&mut app, port, media).await;
        finish_original_import(&mut app, port, &mut operation).await.expect("catalog import publishes");
        let archive = app.0.document_archive().await.expect("native catalog archive");
        let [member] = archive.members.as_slice() else { panic!("catalog archive carries exactly one kit member") };
        assert_eq!(Some(member.owner.slot.as_str()), fixture["slot"].as_str());
        assert_eq!(Some(member.reference.artifact_kind.as_str()), fixture["dialect"]["artifactKind"].as_str());
        assert_eq!(Some(member.reference.standard.as_str()), fixture["dialect"]["standard"].as_str());
        assert_eq!(Some(member.reference.subset.as_str()), fixture["dialect"]["subset"].as_str());
        let snapshot = app.snapshot().expect("live catalog snapshot");
        let catalog = snapshot.typed().kind_catalogs.as_ref().expect("catalog child handle");
        assert_eq!(member.owner.child_id, catalog.child_id);
        assert_eq!(member.reference.artifact_id, catalog.target.artifact_id);
        assert!(!member.envelope_pack.is_empty());
        members.push(member.reference.artifact_id.clone());
    }
    assert_ne!(members[0], members[1], "updating the catalog replaces its content-addressed member");

    let archive = app.0.document_archive().await.expect("native catalog archive once settled");
    let mut reopened = app_with_registry();
    laws::admit_document_archive_load(&mut reopened.0, 91, archive, reopened.1.cx()).expect("admit catalog archive");
    laws::settle_document_archive_load(&mut reopened.0, 91, &mut laws::fixture_identity(), reopened.1.cx()).await.expect("restore catalog archive");
    assert_eq!(projection_of(&reopened), projection_of(&app));
    let restored = reopened.0.document_archive().await.expect("restored catalog archive");
    assert_eq!(restored.members.len(), 1);
    assert_eq!(restored.members[0].reference.artifact_id, members[1]);
}

#[semio_framework_async_macros::async_test]
async fn kit_in_port_is_declared_on_the_app_io() {
    let io = Puzzle5dPlayApp::io().expect("puzzle5d declares an AppIo");
    let kit_in = io.ports.iter().find(|port| port.id == "kit:in").expect("kit:in port declared");
    assert_eq!(kit_in.kind_id.as_deref(), Some("kit.catalog"));
    assert_eq!(kit_in.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Type });
    assert!(matches!(kit_in.multiplicity, PortMultiplicity::Many));
    let design_out = io.ports.iter().find(|port| port.id == "design:out").expect("design:out port declared");
    assert_eq!(design_out.kind_id.as_deref(), Some("5d.puzzle"));
    assert_eq!(design_out.media_type, MediaType { class: MediaClass::Kit, form: MediaForm::Design });
    assert!(matches!(design_out.multiplicity, PortMultiplicity::Many));
}
//#endregion 🔖️KitInPort

const REWRITE_FIXTURE: &str = include_str!("🧫️fixtures/♻️rewrite.json");
const REWRITE_MEDIA_SCHEMA: &str = "trinity.rewrite.invocation";
const REWRITE_MEDIA_TYPE: MediaType = MediaType { class: MediaClass::Computation, form: MediaForm::Value };

fn settle_import_media(app: &mut Puzzle5dTestApp) -> Result<(), semio_plugin::app::PluginLifecycleFailure> {
    use semio_plugin::artifact_app_laws::{fixture_mounted_policy, settle_registered_typed_operation};
    semio_plugin::with_authoring_identity!(|identity| ::semio_framework_async::poll::resolve_ready(
        settle_registered_typed_operation(&mut app.0, 1, fixture_mounted_policy(), &mut identity, app.1.cx())
    )).map(|_| ())
}

async fn mount_original_import(app: &mut Puzzle5dTestApp, port: &str, media: Media) -> semio_plugin::app::OriginalMediaImport {
    use semio_plugin::app::{OriginalMediaImport, PluginApp};
    use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, ensure_fixture_cancellation_issuer, fixture_mounted_policy, fixture_renew_turn, retain_original_ownership_receipts};

    let cx = app.1.cx();
    semio_framework_job::testkit::issue_initiating_event(cx, OriginalFixtureCaller::event_stock()).expect("issue the mounted import event");
    let grant = cx.original_turn_ceiling().0;
    ensure_fixture_cancellation_issuer(&mut app.0, cx).expect("mounted cancellation issuer");
    let action = meta("local");
    let mut media = Some(media);
    let mut progress = OriginalMediaImport::default();
    let mut receipts = Vec::new();
    let mut progressed_turns = 0;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("renew the original import turn");
        let before = (cx.retained_progress(), cx.fuel_remaining());
        assert!(!app.0.advance_original_media_import(port, &mut media, &action, &mut progress, cx).await.expect("original media import advances"));
        retain_original_ownership_receipts(&mut app.0, fixture_mounted_policy(), &mut receipts).expect("collect original mount receipts");
        progressed_turns += usize::from((cx.retained_progress(), cx.fuel_remaining()) != before);
        if progress.operation.is_some() {
            assert!(media.is_none());
            return progress;
        }
    }
    panic!(
        "original {port} import did not mount after {progressed_turns} progress turns, source consumed {}, receipts {}, pending operation {}, close {}",
        media.is_none(), receipts.len(), app.0.has_pending_typed_operations(), app.0.close_diagnostic(),
    );
}

async fn finish_original_import(
    app: &mut Puzzle5dTestApp,
    port: &str,
    progress: &mut semio_plugin::app::OriginalMediaImport,
) -> Result<(), semio_plugin::__job::OriginalTurnFailure> {
    use semio_plugin::app::PluginApp;
    use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, fixture_mounted_policy, fixture_renew_turn, retain_original_ownership_receipts};

    let policy = fixture_mounted_policy();
    let fuel = OriginalFixtureCaller::turn_fuel();
    let grant = app.1.cx().original_turn_ceiling().0;
    let mut receipts = Vec::new();
    let action = meta("local");
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renew the original import turn");
        if app.0.advance_original_media_import(port, &mut None, &action, progress, app.1.cx()).await? {
            return Ok(());
        }
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renew the publication turn");
        semio_plugin::with_authoring_identity!(|identity| ::semio_framework_async::poll::resolve_ready(
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx())
        )).expect("advance the mounted producer");
        if let Some(mut page) = semio_plugin::artifact_app_laws::take_fixture_result_page(&mut app.0, action.instance_id, policy.preparation, app.1.cx()).expect("present the mounted import result") {
            let token = semio_plugin::artifact_app_laws::close_fixture_result_page(&mut page, policy.close, app.1.cx()).expect("close original page");
            let mounted = progress.operation.expect("mounted import");
            assert_eq!((token.receiver, token.operation), (action.instance_id, mounted.operation.0));
        }
        retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("collect original publication receipts");
        fixture_renew_turn(app.1.cx(), fuel, grant).expect("renew the maintenance turn");
        app.0.maintenance_step(app.1.cx(), policy.maintenance).expect("maintain original publication");
        retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("collect original retirement receipts");
        while app.take_typed_operation_ui_progress().is_some() {}
        while app.take_typed_operation_completion().await.expect("drain completion").is_some() {}
    }
    panic!("the import failed to answer after publication and retirement: {}", app.0.close_diagnostic());
}

#[semio_framework_async_macros::async_test]
async fn rewrite_in_applies_one_native_edit_and_refuses_a_foreign_schema() {
    use semio_plugin::app::{MediaArtifact, MediaArtifactDescriptor, MediaConsumption, MediaWireFormat, PluginApp};
    use semio_plugin::artifact_app_laws::{self as laws, OriginalFixtureCaller, ensure_fixture_cancellation_issuer, fixture_renew_turn};

    let fixture: serde_json::Value = serde_json::from_str(REWRITE_FIXTURE).expect("rewrite fixture");
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let io = Puzzle5dPlayApp::io().expect("puzzle5d declares an AppIo");
    let port = io.ports.iter().find(|port| port.id == "rewrite:in").expect("rewrite:in port declared");
    assert_eq!(crate::editor::puzzle5d::create_puzzle5d_app().io, io);
    assert_eq!(port.media_type, REWRITE_MEDIA_TYPE);
    assert_eq!(port.kind_id.as_deref(), Some(REWRITE_MEDIA_SCHEMA));
    assert!(Puzzle5dPlayApp::accepts_original_structured_media(&port.id, REWRITE_MEDIA_SCHEMA, &REWRITE_MEDIA_TYPE));
    let media = Media {
        media_type: REWRITE_MEDIA_TYPE,
        payload: semio_plugin::MediaPayload::Structured { schema: "kit.catalog".into(), json: fixture["invocation"].to_string() },
    };
    let mut progress = mount_original_import(&mut app, "rewrite:in", media).await;
    let error = finish_original_import(&mut app, "rewrite:in", &mut progress).await.expect_err("foreign rule schema is refused");
    assert!(format!("{error:?}").contains("rewrite:in"), "{error:?}");
    assert_eq!(projection_of(&app), before);

    let mut app = app_with_registry();
    ensure_fixture_cancellation_issuer(&mut app.0, app.1.cx()).expect("mounted cancellation issuer");
    let invocation = parse(&fixture["invocation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native JSON decode");
    let artifact = MediaArtifact {
        descriptor: MediaArtifactDescriptor {
            edge_id: None,
            port_id: Some("rule:out".into()),
            kind_id: None,
            media_type: Some(REWRITE_MEDIA_TYPE),
            wire: MediaWireFormat::Intrinsic { schema: REWRITE_MEDIA_SCHEMA.into() },
            blob_hash: None,
        },
        data: store::pack_rt::encode_wire_value(&semio_framework_pack_json::to_dsl_value(&invocation)),
    };
    let cx = app.1.cx();
    let grant = cx.retained_grant();
    let mut artifact = Some(artifact);
    let mut result = None;
    for _ in 0..OriginalFixtureCaller::maximum_turns() {
        fixture_renew_turn(cx, OriginalFixtureCaller::turn_fuel(), grant).expect("renew the intrinsic media turn");
        result = app.0.consume_media(&port.id, &mut artifact, cx).await.expect("poll intrinsic media import");
        if result.is_some() {
            break;
        }
    }
    assert!(matches!(result, Some(MediaConsumption::Applied)), "intrinsic media import mounts");
    settle_import_media(&mut app).expect("rewrite applies");
    let path = fixture["path"].as_str().expect("changed part projection");
    let mut expected: serde_json::Value = serde_json::from_str(&before.to_string()).expect("independent projection decode");
    *expected.pointer_mut(path).expect("part position field") = fixture["expected"].clone();
    let after: serde_json::Value = serde_json::from_str(&projection_of(&app).to_string()).expect("independent projection decode");
    assert_eq!(after, expected);

    let archive = app.0.document_archive().await.expect("archive the rewritten document");
    let mut reopened = app_with_registry();
    let operation = laws::LAW_DOCUMENT_LOAD_OPERATION;
    laws::admit_document_archive_load(&mut reopened.0, operation, archive, reopened.1.cx()).expect("admit replay of the rewritten document");
    laws::settle_document_archive_load(&mut reopened.0, operation, &mut laws::fixture_identity(), reopened.1.cx()).await.expect("restore the rewritten document");
    let restored: serde_json::Value = serde_json::from_str(&projection_of(&reopened).to_string()).expect("independent restored projection decode");
    assert_eq!(restored, expected);

    dispatch(&mut app, "undo", None, None).expect("one undo restores the pre-rewrite document");
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn rewrite_in_cancellation_publishes_no_document_edit() {
    use semio_plugin::app::{CANCEL_TYPED_OPERATION_ACTION_ID, PluginApp};
    use semio_plugin::artifact_app_laws::{OriginalFixtureCaller, fixture_mounted_policy, fixture_renew_turn, retain_original_ownership_receipts};

    let mut fixture: serde_json::Value = serde_json::from_str(REWRITE_FIXTURE).expect("rewrite fixture");
    let rule = &mut fixture["invocation"]["rule"];
    let kind = rule["nodes"][0]["kind"].clone();
    rule["nodes"].as_array_mut().expect("rule nodes").push(serde_json::json!({"var": "seed", "kind": kind, "role": "create", "ensure": false, "ports": []}));
    rule["assignments"] = serde_json::json!([]);
    rule["strategy"]["mode"] = serde_json::json!("exhaustive");
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let media = Media {
        media_type: REWRITE_MEDIA_TYPE,
        payload: semio_plugin::MediaPayload::Structured { schema: REWRITE_MEDIA_SCHEMA.into(), json: fixture["invocation"].to_string() },
    };
    let progress = mount_original_import(&mut app, "rewrite:in", media).await;
    let operation = progress.operation.expect("exact mounted rewrite operation");
    assert!(app.has_pending_typed_operations());
    let policy = fixture_mounted_policy();
    let grant = app.1.cx().retained_grant();
    let mut receipts = Vec::new();
    for _ in 0..8 {
        fixture_renew_turn(app.1.cx(), OriginalFixtureCaller::turn_fuel(), grant).expect("renew the rewrite worker turn");
        semio_plugin::with_authoring_identity!(|identity| ::semio_framework_async::poll::resolve_ready(
            app.0.advance_typed_operation_publication(&mut identity, app.1.cx())
        )).expect("advance one rewrite turn");
        retain_original_ownership_receipts(&mut app.0, policy, &mut receipts).expect("collect original publication receipts");
    }
    assert!(app.has_pending_typed_operations());
    assert_eq!(projection_of(&app), before);
    let target = semio_plugin::__value::DslValue::Object(vec![
        ("operationId".into(), semio_plugin::__value::DslValue::String(format!("{:016x}", operation.operation.0))),
        ("generation".into(), semio_plugin::__value::DslValue::String(format!("{:016x}", operation.generation.0))),
    ]);
    dispatch_through_action(&mut app, CANCEL_TYPED_OPERATION_ACTION_ID, &target).expect("cancel pending rewrite");
    assert!(!app.has_pending_typed_operations());
    assert_eq!(projection_of(&app), before);
}

#[semio_framework_async_macros::async_test]
async fn rewrite_in_waits_for_its_original_publication_before_answering() {
    let fixture: serde_json::Value = serde_json::from_str(REWRITE_FIXTURE).expect("rewrite fixture");
    let invocation = parse(&fixture["invocation"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("native JSON decode");
    let media = Media {
        media_type: REWRITE_MEDIA_TYPE,
        payload: semio_plugin::MediaPayload::Intrinsic { schema: REWRITE_MEDIA_SCHEMA.into(), value: semio_framework_pack_json::to_dsl_value(&invocation) },
    };
    let mut app = app_with_registry();
    let before = projection_of(&app);
    let mut progress = mount_original_import(&mut app, "rewrite:in", media).await;
    assert_eq!(projection_of(&app), before, "a mounted producer has not published");
    finish_original_import(&mut app, "rewrite:in", &mut progress).await.expect("original media import completes");
    assert!(progress.complete);
    let after: serde_json::Value = serde_json::from_str(&projection_of(&app).to_string()).expect("independent projection decode");
    assert_eq!(after.pointer(fixture["path"].as_str().unwrap()), Some(&fixture["expected"]));
}

//#region 🔖️ClipboardMaximum
static CLIPBOARD_MAXIMUM_FIXTURE: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../🧪️tests/🧫️fixtures/📋️clipboard-maximum/🔣️.json"));

/// 📋️ LAW (language-neutral fixture): on the largest shipped example with every part selected, the copy fragment
/// carries every part, the cut removes every copied part and the paste of that fragment creates every part again.
/// Each verb runs as one step of its framework-reserved job (cost in `📓️wave-W2-B.md` §5).
#[test]
fn clipboard_verbs_cover_every_part_of_the_largest_example() {
    admit_capsule_dream_fixture();
    let fixture: serde_json::Value = serde_json::from_str((*CLIPBOARD_MAXIMUM_FIXTURE)).expect("clipboard fixture parses");
    assert_eq!(fixture["example"], PUZZLE5D_EXAMPLE_CAPSULE_DREAM);
    let offset = fixture["pasteOffset"].as_array().expect("offset").iter().map(|axis| axis.as_f64().expect("axis")).collect::<Vec<_>>();
    let document = capsule_dream_example_document();
    assert_eq!(document.parts.len() as u64, fixture["parts"].as_u64().expect("parts"));
    let snapshot = Puzzle5dPlaySnapshot::new(crate::editor::puzzle5d::entities::puzzle5d_snapshot_from_document(&document).expect("typed host document admits"));
    let history = semio_plugin::HistoryView::empty();
    let view = ArtifactView::new(&snapshot, &history);
    let part_ids: Vec<String> = document.parts.iter().map(|part| part.id.clone()).collect();
    let placement = PastePlacement { anchor: PasteAnchor::Original, position: Some([offset[0], offset[1], offset[2]]) };
    let fragment = puzzle5d_copy_fragment(&snapshot, &part_ids, &[]).expect("copy every part");
    let cut_operations = puzzle5d_cut_operations(&snapshot, &part_ids, &[]);
    let paste_operations = <Puzzle5dPlayApp as ArtifactEditor>::paste_operations(&view, &fragment, &placement).expect("paste every part");
    assert_eq!(fragment.label, format!("{} part(s)", document.parts.len()));
    assert_eq!(cut_operations.iter().filter(|operation| matches!(operation, Puzzle5dMutation::DeletePart(_))).count(), document.parts.len(), "the cut removes every copied part");
    assert_eq!(paste_operations.iter().filter(|operation| matches!(operation, Puzzle5dMutation::CreatePart(_))).count(), document.parts.len(), "the paste creates every fragment part");
}
//#endregion 🔖️ClipboardMaximum

//#region 🎚️WindowAndConfigLaneVerbs
/// 🪟️ The exact board pane partition `window_id` currently holds, projected typed out of the concrete
/// window registry — the same authority the retained route publishes into.
pub(super) async fn board_window_config(app: &mut Puzzle5dTestApp, window_id: &str) -> window_ownership::Puzzle5dBoardWindowConfig {
    let view = window_view(board2d::WINDOW_KIND_ID, window_id);
    semio_plugin::artifact_app_laws::capture_fixture_window_config::<window_ownership::Puzzle5dBoardWindowConfigOwner, _, _>(app, &view)
        .await
        .expect("board window config capture")
        .expect("the addressed board pane owns a partition")
}

/// 🌍️ The exact world pane partition `window_id` currently holds.
pub(super) async fn world_window_config(app: &mut Puzzle5dTestApp, window_id: &str) -> window_ownership::Puzzle5dWorldWindowConfig {
    let view = window_view(world3d::WINDOW_KIND_ID, window_id);
    semio_plugin::artifact_app_laws::capture_fixture_window_config::<window_ownership::Puzzle5dWorldWindowConfigOwner, _, _>(app, &view)
        .await
        .expect("world window config capture")
        .expect("the addressed world pane owns a partition")
}

/// 📜️ The declared lanes of one migrated tool id.
pub(super) fn declared_lanes(tool_id: &str) -> &'static [ArtifactToolPublicationLane] {
    <Puzzle5dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS
        .iter()
        .chain(<Puzzle5dExportCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS)
        .find(|contract| contract.tool_id == tool_id)
        .unwrap_or_else(|| panic!("{tool_id} declares a publication contract"))
        .lanes
}

/// 🧵️ LAW: every verb this slice migrated is a live retained tool — registered in the id list, in the
/// bounded first-step proofs, in the publication contracts, and classified `Migrated`. A
/// `BatchOnlyPendingRewrite` row here is the repo's known hard-dead runtime pattern: the click reaches
/// nothing and no fault surfaces.
#[test]
fn window_and_config_lane_verbs_are_registered_migrated_retained_tools() {
    let source = editor_source();
    let source = source.as_str();
    let production = source.split_once("//#region 🧪️UnitTests").map(|(production, _)| production).expect("production prefix");
    for tool_id in MIGRATED_WINDOW_LANE_VERBS.iter().chain(MIGRATED_CONFIG_LANE_VERBS) {
        assert!(PUZZLE5D_RETAINED_TOOL_IDS.contains(tool_id), "{tool_id} must be a retained tool id");
        assert!(production.contains(&format!(r#".action_interactive_job("{tool_id}", InteractiveJobClassification::Migrated)"#)), "{tool_id} must be classified Migrated");
        assert!(!production.contains(&format!(r#".action_interactive_job("{tool_id}", InteractiveJobClassification::BatchOnlyPendingRewrite)"#)), "{tool_id} must carry no BatchOnlyPendingRewrite row");
        assert!(!declared_lanes(tool_id).is_empty(), "{tool_id} must declare its publication lanes");
    }
    for tool_id in MIGRATED_WINDOW_LANE_VERBS {
        assert_eq!(declared_lanes(tool_id), &[ArtifactToolPublicationLane::WindowConfig], "{tool_id} publishes the addressed pane's window config alone");
    }
    for tool_id in MIGRATED_CONFIG_LANE_VERBS {
        assert_eq!(declared_lanes(tool_id), &[ArtifactToolPublicationLane::Config], "{tool_id} publishes the shared app config alone");
    }
    assert!(!production.contains("setObjectKindWeight") && !production.contains("setVortexKindWeight"), "the object/vortex weight verb ids are renamed to the 5d part/grip vocabulary");
}

/// 🪟️ The window-config-lane verbs this slice migrated.
const MIGRATED_WINDOW_LANE_VERBS: &[&str] =
    &["setCamera", "setCamera2d", "setCamera3d", "setGridFactor", "setGridSnapEnabled", "setLodMode", "setSuggestionOffset", "toggleSun", "setSunAzimuth", "setSunElevation", "setSunIntensity"];

/// 🎚️ The shared-app-config-lane verbs this slice migrated.
const MIGRATED_CONFIG_LANE_VERBS: &[&str] = &["setBrushPlacementContactTolerance", "setPartKindWeight", "setGripKindWeight"];

/// 📜️ LAW: the wire band the retained factory admits is the one its bounded first-step proofs declare —
/// a proof advertising more than the factory admits is a contract the runtime refuses, and the shared
/// 8 KiB puzzle default is too narrow for a Nakagin-sized document's command wire.
#[test]
fn retained_factory_contract_matches_its_declared_proof_band() {
    let contract = ToolJobFactory::execution_contract(&Puzzle5dRetainedCommandJobFactory::new("s.puzzle.puzzle5d@1/*#editor"));
    assert_eq!(contract.max_raw_wire_bytes, PUZZLE5D_RETAINED_RAW_BYTES);
    assert_eq!(PUZZLE5D_RETAINED_RAW_BYTES, crate::retained_command::PUZZLE_IMPORT_RAW_BYTES, "the retained route admits one whole import");
    assert_eq!(PUZZLE5D_RETAINED_DECODED_ITEMS, 16_384);
    assert!(PUZZLE5D_RETAINED_RAW_BYTES > crate::retained_command::PUZZLE_COMMAND_RAW_BYTES, "the retained route must admit more than the shared puzzle default it replaced");
}

/// 🎥️ LAW (camera family): `setCamera` is scoped by the ADDRESSED WINDOW, not by the payload shape —
/// the board pane writes the flat camera, the world pane the volume camera — and each pane publishes
/// only its own `WindowConfig`, leaving the document and the shared app config untouched.
#[semio_framework_async_macros::async_test]
async fn camera_verbs_publish_only_the_addressed_window_config() {
    let mut app = Box::new(app_with_registry());
    let board = "puzzle5d-camera-board";
    let world = "puzzle5d-camera-world";
    let document_before = projection_of(&app);
    let config_before = app.config_pack().await.expect("app config before camera publications");

    let flat = dispatch(&mut app, "setCamera", Some(&semio_framework_pack_json::json!({ "windowId": board2d::WINDOW_KIND_ID, "camera": { "x": 4.5, "y": -2.5, "zoom": 3.0 } })), Some(board)).expect("setCamera in the board pane");
    assert!(flat.mutations.is_empty(), "a camera pose is never a document edit");
    assert_eq!(board_window_config(&mut app, board).await.camera2d, Puzzle5dCamera2d { x: 4.5, y: -2.5, zoom: 3.0 }, "the board pane's setCamera wrote its own flat camera");

    let volume = dispatch(&mut app, "setCamera", Some(&semio_framework_pack_json::json!({ "windowId": world3d::WINDOW_KIND_ID, "camera": { "position": [1.0, 2.0, 3.0], "target": [4.0, 5.0, 6.0], "zoom": 2.0 } })), Some(world)).expect("setCamera in the world pane");
    assert!(volume.mutations.is_empty());
    let volume_camera = world_window_config(&mut app, world).await.camera3d;
    assert_eq!((volume_camera.position, volume_camera.target, volume_camera.zoom), ([1.0, 2.0, 3.0], [4.0, 5.0, 6.0], 2.0), "the world pane's setCamera wrote its own volume camera");

    dispatch(&mut app, "setCamera2d", Some(&semio_framework_pack_json::json!({ "windowId": board2d::WINDOW_KIND_ID, "camera": { "x": -8.0, "y": 9.0, "zoom": 0.5 } })), Some(board)).expect("setCamera2d");
    assert_eq!(board_window_config(&mut app, board).await.camera2d, Puzzle5dCamera2d { x: -8.0, y: 9.0, zoom: 0.5 });
    dispatch(&mut app, "setCamera3d", Some(&semio_framework_pack_json::json!({ "windowId": world3d::WINDOW_KIND_ID, "camera": { "position": [7.0, 7.0, 7.0], "target": [0.0, 0.0, 0.0], "zoom": 1.25 } })), Some(world)).expect("setCamera3d");
    assert_eq!(world_window_config(&mut app, world).await.camera3d.position, [7.0, 7.0, 7.0]);

    assert_eq!(projection_of(&app), document_before, "no camera verb touches the document lane");
    let config_after = app.config_pack().await.expect("app config after camera publications");
    assert_eq!((config_after.pack, config_after.spr), (config_before.pack, config_before.spr), "no camera verb touches the shared app config lane");
    close_app(&mut app);
}

/// 🧲️ LAW (grid family): the snap toggle reads its `pressed` state and flips without one — reading an
/// absent argument as `false` turned every press into an unconditional "off" — and the factor takes an
/// absolute `value` or a `delta` nudge, clamped into the declared band the window schema states as
/// `exclusiveMinimum: 0`.
#[semio_framework_async_macros::async_test]
async fn grid_verbs_publish_the_clamped_board_window_config() {
    let mut app = Box::new(app_with_registry());
    let board = "puzzle5d-grid-board";
    assert!(window_ownership::Puzzle5dBoardWindowConfig::default().grid_snap_enabled, "snap starts on");

    dispatch(&mut app, "setGridSnapEnabled", Some(&semio_framework_pack_json::json!({ "pressed": false })), Some(board)).expect("press the snap toggle off");
    assert!(!board_window_config(&mut app, board).await.grid_snap_enabled, "the pressed state is what persists");
    dispatch(&mut app, "setGridSnapEnabled", None, Some(board)).expect("argument-less snap toggle");
    assert!(board_window_config(&mut app, board).await.grid_snap_enabled, "an argument-less invocation flips the current state");

    dispatch(&mut app, "setGridFactor", Some(&semio_framework_pack_json::json!({ "value": 4.0 })), Some(board)).expect("absolute grid factor");
    assert_eq!(board_window_config(&mut app, board).await.grid_factor, 4.0);
    dispatch(&mut app, "setGridFactor", Some(&semio_framework_pack_json::json!({ "delta": -1.0 })), Some(board)).expect("grid factor stepper nudge");
    assert_eq!(board_window_config(&mut app, board).await.grid_factor, 3.0, "a delta nudges the current factor");
    dispatch(&mut app, "setGridFactor", Some(&semio_framework_pack_json::json!({ "value": 0.0 })), Some(board)).expect("grid factor below the band");
    assert_eq!(board_window_config(&mut app, board).await.grid_factor, PUZZLE5D_GRID_FACTOR_MIN, "the schema's exclusive minimum is what the clamp protects");
    dispatch(&mut app, "setGridFactor", Some(&semio_framework_pack_json::json!({ "value": 1_000.0 })), Some(board)).expect("grid factor above the band");
    assert_eq!(board_window_config(&mut app, board).await.grid_factor, PUZZLE5D_GRID_FACTOR_MAX);
    close_app(&mut app);
}

/// 🔭️🧭️ LAW (LOD + suggestion offset): both persist into the addressed board pane's own partition, and
/// the offset clamps into the band its slider declares whether it arrives absolute or as a nudge.
#[semio_framework_async_macros::async_test]
async fn lod_and_suggestion_offset_publish_the_board_window_config() {
    let mut app = Box::new(app_with_registry());
    let board = "puzzle5d-lod-board";
    dispatch(&mut app, "setLodMode", Some(&semio_framework_pack_json::json!({ "value": "manual" })), Some(board)).expect("setLodMode");
    assert_eq!(board_window_config(&mut app, board).await.lod_mode, "manual");
    dispatch(&mut app, "setLodMode", Some(&semio_framework_pack_json::json!({ "value": PUZZLE5D_LOD_MODE_AUTOMATIC })), Some(board)).expect("setLodMode back to automatic");
    assert_eq!(board_window_config(&mut app, board).await.lod_mode, PUZZLE5D_LOD_MODE_AUTOMATIC);

    dispatch(&mut app, "setSuggestionOffset", Some(&semio_framework_pack_json::json!({ "value": PUZZLE5D_SUGGESTION_OFFSET_MAX + 1.0 })), Some(board)).expect("setSuggestionOffset above the band");
    assert_eq!(board_window_config(&mut app, board).await.suggestion_offset, PUZZLE5D_SUGGESTION_OFFSET_MAX);
    dispatch(&mut app, "setSuggestionOffset", Some(&semio_framework_pack_json::json!({ "delta": -1.0 })), Some(board)).expect("setSuggestionOffset stepper nudge");
    assert_eq!(board_window_config(&mut app, board).await.suggestion_offset, PUZZLE5D_SUGGESTION_OFFSET_MAX - 1.0, "the settings stepper's delta nudges the current offset");
    dispatch(&mut app, "setSuggestionOffset", Some(&semio_framework_pack_json::json!({ "value": PUZZLE5D_SUGGESTION_OFFSET_MIN - 1.0 })), Some(board)).expect("setSuggestionOffset below the band");
    assert_eq!(board_window_config(&mut app, board).await.suggestion_offset, PUZZLE5D_SUGGESTION_OFFSET_MIN);
    close_app(&mut app);
}

/// ☀️ LAW (sun family): the four sun verbs publish the world pane's own partition and nothing else.
#[semio_framework_async_macros::async_test]
async fn sun_verbs_publish_the_world_window_config() {
    let mut app = Box::new(app_with_registry());
    let world = "puzzle5d-sun-world";
    let document_before = projection_of(&app);
    let enabled_before = window_ownership::Puzzle5dWorldWindowConfig::default().sun.enabled;
    dispatch(&mut app, "toggleSun", None, Some(world)).expect("toggleSun");
    assert_eq!(world_window_config(&mut app, world).await.sun.enabled, !enabled_before, "toggling the sun flips the world pane's own environment");
    dispatch(&mut app, "setSunAzimuth", Some(&semio_framework_pack_json::json!({ "value": 123.0 })), Some(world)).expect("setSunAzimuth");
    dispatch(&mut app, "setSunElevation", Some(&semio_framework_pack_json::json!({ "value": 41.0 })), Some(world)).expect("setSunElevation");
    dispatch(&mut app, "setSunIntensity", Some(&semio_framework_pack_json::json!({ "value": 0.25 })), Some(world)).expect("setSunIntensity");
    let sun = world_window_config(&mut app, world).await.sun;
    assert_eq!((sun.azimuth, sun.elevation, sun.intensity), (123.0, 41.0, 0.25));
    assert_eq!(projection_of(&app), document_before, "no sun verb touches the document lane");
    close_app(&mut app);
}

/// ⚖️🚧️ LAW (Config-lane family): the contact tolerance and both renamed kind-weight verbs are shared
/// app configuration, not window state — dispatched through the real retained factory they publish the
/// `Config` lane, preserve the addressed pane's window partition and never touch the
/// document.
#[semio_framework_async_macros::async_test]
async fn config_lane_verbs_publish_the_shared_app_config_only() {
    let mut app = Box::new(app_with_registry());
    let pane = "puzzle5d-config-pane";
    let view = window_view(world3d::WINDOW_KIND_ID, pane);
    dispatch(&mut app, "setGridVisible", Some(&semio_framework_pack_json::json!({ "pressed": false })), Some(pane)).expect("open the addressed window partition");
    let window_before = app.window_config_generation(&view).await.expect("window config generation").expect("the pane owns its config");
    let document_before = projection_of(&app);
    let mut config_before = app.config_pack().await.expect("app config before");

    let part_kind = projection_of(&app).get("parts").and_then(Value::as_array).and_then(|parts| parts.first()).and_then(|part| part.get("partKind")).and_then(Value::as_str).expect("the boot document carries a part kind").to_string();
    let grip_kind = projection_of(&app)
        .get("parts")
        .and_then(Value::as_array)
        .and_then(|parts| parts.iter().find_map(|part| part.get("grips").and_then(Value::as_array).and_then(|grips| grips.first()).and_then(|grip| grip.get("gripKind")).and_then(Value::as_str)))
        .expect("the boot document carries a grip kind")
        .to_string();

    for (tool_id, args) in [
        ("setBrushPlacementContactTolerance", semio_framework_pack_json::json!({ "value": 0.02 })),
        ("setPartKindWeight", semio_framework_pack_json::json!({ "kindId": part_kind.as_str(), "value": 0.75 })),
        ("setGripKindWeight", semio_framework_pack_json::json!({ "kindId": grip_kind.as_str(), "value": 0.25 })),
    ] {
        let result = dispatch(&mut app, tool_id, Some(&args), Some(pane))
            .unwrap_or_else(|fault| panic!("{tool_id} Config-lane dispatch through the retained factory: {fault:?}"));
        assert!(result.mutations.is_empty(), "{tool_id} is never a document edit");
        let after = app.config_pack().await.expect("app config after a Config-lane publication");
        assert_ne!((&after.pack, &after.spr), (&config_before.pack, &config_before.spr), "{tool_id} must be a real shared-app-config publication");
        assert_eq!(app.window_config_generation(&view).await.expect("window config generation"), Some(window_before), "{tool_id} must preserve the window partition");
        config_before = after;
    }

    assert_eq!(projection_of(&app), document_before, "no Config-lane verb touches the document lane");
    close_app(&mut app);
}

/// ⚖️ LAW: the group `setPartKindWeight`/`setGripKindWeight` re-normalize always sums to 1 and
/// redistributes the remainder across the siblings in proportion to what they already held — the pure
/// core both verbs share, so the retained route's law above only has to prove the lane.
#[test]
fn kind_weight_group_normalization_keeps_the_group_summing_to_one() {
    let ids = ["a".to_string(), "b".to_string(), "c".to_string()];
    let weights: Puzzle5dKindWeights = ids.iter().map(|id| (id.clone(), 1.0 / 3.0)).collect();
    let normalized = puzzle5d_normalize_kind_weight_group(&weights, &ids, "a", 0.5);
    assert!((normalized["a"] - 0.5).abs() < 1e-9, "the changed kind keeps exactly what was asked for");
    assert!((normalized.values().sum::<f64>() - 1.0).abs() < 1e-9, "the group sums to 1");
    assert!((normalized["b"] - normalized["c"]).abs() < 1e-9, "equal siblings stay equal");
    let skewed: Puzzle5dKindWeights = [("a", 0.2), ("b", 0.6), ("c", 0.2)].into_iter().map(|(id, weight)| (id.to_string(), weight)).collect();
    let normalized = puzzle5d_normalize_kind_weight_group(&skewed, &ids, "a", 0.5);
    assert!((normalized.values().sum::<f64>() - 1.0).abs() < 1e-9);
    assert!(normalized["b"] > normalized["c"], "the remainder is redistributed in proportion to what the siblings held");
    let single = [("only".to_string(), 1.0)].into_iter().collect::<Puzzle5dKindWeights>();
    let normalized = puzzle5d_normalize_kind_weight_group(&single, &["only".to_string()], "only", 0.0);
    assert!((normalized["only"] - 1.0).abs() < 1e-9, "a one-kind group is always the whole distribution");
}
//#endregion 🎚️WindowAndConfigLaneVerbs

#[test]
fn export_snapshot_alone_receives_document_byte_authority() {
    assert!(<Puzzle5dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::DOCUMENT_ORIGINAL_READ_TOOLS.is_empty());
    assert_eq!(<Puzzle5dExportCommandJobFactory as ArtifactOwnedToolJobFactory>::DOCUMENT_ORIGINAL_READ_TOOLS, &["exportSnapshot"]);
}


#[test]
fn export_snapshot_alone_has_the_segmented_output_contract() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️export-output-contract.json")).unwrap();
    let controller = law["controller"].as_str().unwrap();
    let export = Puzzle5dExportCommandJobFactory::new(controller);
    let standard = Puzzle5dRetainedCommandJobFactory::new(controller);
    let tool = law["exportTool"].as_str().unwrap();
    assert_eq!(ToolJobFactory::keys(&export), &[ToolFactoryKey::new(controller, tool)]);
    assert!(ToolJobFactory::keys(&standard).iter().all(|key| key.tool_id != tool));
    assert_eq!(ToolJobFactory::execution_contract(&standard).max_output_bytes as u64, law["contiguousBytes"].as_u64().unwrap());
    assert_eq!(ToolJobFactory::execution_contract(&export).max_output_bytes as u64, law["segmentedBytes"].as_u64().unwrap());
    assert_eq!(ToolJobFactory::execution_contract(&export).max_output_bytes, semio_plugin::app::ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
}
