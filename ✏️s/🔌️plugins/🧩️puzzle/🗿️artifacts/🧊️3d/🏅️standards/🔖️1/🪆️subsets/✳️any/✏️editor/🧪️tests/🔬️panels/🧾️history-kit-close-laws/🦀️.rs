/// 🧾️ History, kit and close laws: the history edit reference chips, the kit in-port, the backbone convergence and the terminal close witness.

//#region 🔖️HistoryEditReferences
/// 🪧️ N3 (design §16.4): a history-edit reference chip names a puzzle 3d entity as the outliner does — an unlabelled
/// object by its kind's catalog label, a vortex as `<object> · <vortex>`, an attraction as `<object> → <object>` — and
/// leaves target volumes, undeclared kinds and unknown ids to the framework's generic `<Kind> <short id>`.
#[test]
fn history_edit_reference_chips_name_entities_as_the_outliner_does() {
    use semio_s_artifact_puzzle_3d_model::io::text::snapshot::parse_dsl;
    let mut snapshot = parse_dsl(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../📚️examples/🌲️concrete-forest/🖼️assets/🌲️forest/🗣️.dsl.semio")).expect("committed example reads")).expect("the example parses");
    let object = snapshot.objects[0].id.clone();
    let vortex = puzzle3d_vortex_full_id(&object, &snapshot.objects[0].vortices[0].id);
    let vortex_label = snapshot.objects[0].vortices[0].label.clone().expect("the example labels its vortices");
    let kind = snapshot.objects[0].object_kind.clone().expect("the seed names its kind");
    snapshot.objects[0].label = None;
    snapshot.meta.kind_catalogs.as_mut().expect("the example ships its kind catalogs").objects.iter_mut().find(|entry| entry.id == kind).expect("the seed's kind is catalogued").label = "Forest Left".into();
    snapshot.attractions.push(semio_s_artifact_puzzle_3d_model::Puzzle3dAttraction { id: "attraction-chip".into(), attracting: vortex.clone(), attracted: vortex.clone(), gap: 0.0, shift: 0.0, rise: 0.0, rotation: 0.0, turn: 0.0, tilt: 0.0, x: 0.0, y: 0.0 });
    let chip = |kinds: &[&str], id: &str| puzzle3d_entity_label(&snapshot, &kinds.iter().map(|kind| kind.to_string()).collect::<Vec<_>>(), id).map(|label| label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string());
    assert_eq!(chip(&[PUZZLE3D_GRANULARITY_OBJECT, PUZZLE3D_GRANULARITY_TARGET_VOLUME], &object).as_deref(), Some("Forest Left"), "an unlabelled object reads its kind's catalog label");
    assert_eq!(chip(&[PUZZLE3D_GRANULARITY_VORTEX], &vortex), Some(format!("Forest Left \u{b7} {vortex_label}")), "a vortex reads its object and its own label");
    assert_eq!(chip(&[PUZZLE3D_GRANULARITY_ATTRACTION], "attraction-chip").as_deref(), Some("Forest Left \u{2192} Forest Left"), "an attraction reads its two objects");
    assert_eq!(chip(&[PUZZLE3D_GRANULARITY_TARGET_VOLUME], &object), None, "an id outside the reference's declared kinds keeps the generic label");
    assert_eq!(chip(&[], "ghost"), None, "an unknown id keeps the generic label");
}

/// 🔗️ N3 (design §16.4): while a history edit of a gesture is open, the world paints exactly the objects its draft
/// references highlighted (one changed instance record, so the delta lane carries it) — and none once the edit exits.
#[semio_framework_async_macros::async_test]
async fn a_history_edit_draft_highlights_exactly_the_objects_it_references() {
    let (mut app, object_id) = gumball_app().await;
    let (result, settled) = dispatch_reporting(&mut app, "translateSelection", Some(&json!({ "ids": [object_id.as_str()], "dx": 1.0, "dy": 0.0, "dz": 0.0 })), None).await;
    result.expect("the drag commits");
    let mutation_id = edit_rows(&settled).first().and_then(|row| row.mutations.first()).map(|mutation| mutation.mutation_id.clone()).expect("the drag is one editable mutation");
    let highlighted = |node: &Value| instances_of(node).into_iter().filter(|instance| instance.get("highlighted").and_then(Value::as_bool) == Some(true)).filter_map(|instance| instance.get("id").and_then(Value::as_str).map(str::to_string)).collect::<Vec<_>>();
    assert!(highlighted(&render_composite(&mut app).await).is_empty(), "nothing is highlighted before a draft opens");
    let admitted = dispatch_reserved_unsettled(&mut app, semio_framework_time_travel_actions::HISTORY_EDIT_BEGIN_ACTION_ID, Some(&json!({ "mutationId": mutation_id })), None).await.expect("historyEditBegin admits");
    settle_reserved(&mut app, admitted).await.expect("historyEditBegin settles");
    assert_eq!(highlighted(&render_composite(&mut app).await), vec![object_id.clone()], "the draft's target is painted highlighted");
    let admitted = dispatch_reserved_unsettled(&mut app, semio_framework_time_travel_actions::HISTORY_EDIT_EXIT_ACTION_ID, None, None).await.expect("historyEditExit admits");
    settle_reserved(&mut app, admitted).await.expect("historyEditExit settles");
    assert!(highlighted(&render_composite(&mut app).await).is_empty(), "closing the edit clears the highlight");
}
//#endregion 🔖️HistoryEditReferences

//#region 🔖️KitInPort
/// 🔌️ The flagship `kit:in` seam: feeding a `kit.catalog` fragment shaped exactly like block3d's
/// `puzzle3d_catalog_fragment` (`objectKinds`/`vortexKinds`, camelCase) through
/// `Puzzle3dPlayApp::import_media` must normalize `objectKinds` → `objects` / `vortexKinds` →
/// `vortices` and, after applying the returned operations, land that object kind inside
/// `meta.kind_catalogs.objects` (and the vortex kind inside `.vortices`).
#[semio_framework_async_macros::async_test]
async fn kit_in_import_media_upserts_object_and_vortex_kinds_into_meta_kind_catalogs() {
    let projection = Puzzle3dPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&projection, &history);

    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let media = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Intrinsic { schema: "kit.catalog".into(), value: semio_framework_value::DslValue::String(fixture["wire"].to_string()) } };

    let emit = Puzzle3dPlayApp::import_media("kit:in", &media, &doc).expect("kit:in import_media succeeds");
    assert!(!emit.artifact_mutations.is_empty(), "importing a non-empty fragment must emit real operations");

    let mut next_projection = projection.typed().clone();
    for operation in &emit.artifact_mutations {
        next_projection = protocol::apply_diff_cold(protocol::ColdMutation::<semio_s_artifact_puzzle_3d_model::snapshot::Puzzle3dSnapshot>::diff(operation, &next_projection).diff(), &next_projection).expect("valid mutation diff");
    }

    let catalogs = next_projection.meta.kind_catalogs.as_ref().expect("imported catalogs");
    let capsule = catalogs.objects.iter().find(|row| row.id == "capsule").expect("imported kind");
    assert_eq!(capsule.representations.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ["notes", "main", "alternate"]);
    let expected_kind = &fixture["wire"]["objectKinds"][0];
    for (index, row) in capsule.representations.iter().enumerate() {
        let expected = &expected_kind["representations"][index];
        assert_eq!(Some(row.url.as_str()), expected["url"].as_str());
        assert_eq!(Some(row.mime.as_str()), expected["mime"].as_str());
        assert_eq!(row.lod.as_deref(), expected["lod"].as_str());
    }
    assert_eq!(capsule.vortices[0].point, [-1.25, 2.5, 0.125]);
    assert_eq!(capsule.vortices[0].direction, [0.0, 1.0, 0.0]);
    assert_eq!(capsule.vortices[0].vortex_kind.as_deref(), Some("door"));
    assert_eq!(capsule.attributes[0].key, "family");
    assert_eq!(capsule.authors[0].email, "author@example.test");
    assert!(catalogs.vortices.iter().any(|entry| entry.id == "door"));
    assert!(next_projection.meta.kind_compatibility.iter().any(|entry| entry.source == "door" && entry.target == "door"));

    let updated = Puzzle3dPlaySnapshot::new(next_projection);
    let doc = ArtifactView::new(&updated, &history);
    assert!(Puzzle3dPlayApp::import_media("kit:in", &media, &doc).unwrap().artifact_mutations.is_empty());
    let wrong = Media { media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type }, payload: semio_plugin::MediaPayload::Intrinsic { schema: "kit.unrelated".into(), value: semio_framework_value::DslValue::String(fixture["wire"].to_string()) } };
    assert!(Puzzle3dPlayApp::import_media("kit:in", &wrong, &doc).is_err());
}

/// 🔁️ Redelivered catalog media commits once and follows the editor's undo path.
#[semio_framework_async_macros::async_test]
async fn kit_in_import_media_is_idempotent_on_repeated_wire_delivery() {
    use semio_framework_value::{DslValue, ToValue};
    use semio_plugin::{MediaArtifact, MediaArtifactDescriptor, MediaWireFormat, artifact_app_laws::consume_media};
    let fragment = json!({
        "schema": "manifest",
        "objectKinds": [{ "id": "test-kit", "name": "Test kit", "label": "Test kit", "representations": [], "vortices": [] }],
        "vortexKinds": [],
        "cableKinds": [],
        "attractionKinds": [],
        "kindCompatibility": [],
    });
    let descriptor = MediaArtifactDescriptor {
        edge_id: None, port_id: Some("catalog:out".into()), kind_id: Some("kit.catalog".into()),
        media_type: Some(MediaType { class: MediaClass::Kit, form: MediaForm::Type }),
        wire: MediaWireFormat::Intrinsic { schema: "kit.catalog".into() }, blob_hash: None,
    };
    let envelope = store::pack_rt::encode_wire_value(&descriptor.to_value());
    let media = MediaArtifact {
        descriptor: FromValue::from_value(store::pack_rt::decode_wire_value(&envelope).unwrap()).unwrap(),
        data: store::pack_rt::encode_wire_value(&DslValue::String(fragment.to_string())),
    };
    let mut app = app().await;
    let before = projection_of(&app);
    let (raw, cx) = app.parts();
    consume_media(raw, "kit:in", media.clone(), cx).await.expect("apply catalog media");
    let committed = projection_of(&app);
    let rows = committed.pointer("/meta/kindCatalogs/objects").and_then(Value::as_array).unwrap();
    assert_eq!(rows.iter().filter(|row| row["id"].as_str() == Some("test-kit")).count(), 1);
    let (raw, cx) = app.parts();
    consume_media(raw, "kit:in", media, cx).await.expect("duplicate media is accepted");
    assert_eq!(projection_of(&app), committed);
    dispatch(&mut app, "undo", None, None).await.expect("undo live catalog edit");
    assert_eq!(projection_of(&app), before);
}
/// 📂️ A browser file import merges one catalog into the open scene and undoes the entire edit.
#[semio_framework_async_macros::async_test]
async fn puzzle3d_catalog_file_merges_geometry_and_retains_the_current_scene() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut app = app().await;
    dispatch(&mut app, "setActiveExample", Some(&json!({ "exampleId": "" })), None).await.unwrap();
    dispatch(&mut app, "addObjectKind", Some(&json!({ "objectKind": "Object", "origin": [3.0, 0.0, 0.0] })), None).await.unwrap();
    let initial = projection_of(&app);
    let download = &fixture["download"];
    let name = download["filename"].as_str().unwrap();
    assert_eq!(download["maximumBytes"].as_u64(), Some(semio_s_plugin_puzzle_retained::PUZZLE_IMPORT_TOTAL_BYTES as u64));
    let payload = |wire: &Value| format!("data:application/json;base64,{}", semio_framework_io_base64::base64_standard_encode(wire.to_string().as_bytes()));
    let wire = &fixture["wire"];
    for invalid in fixture["refusals"].as_array().unwrap().iter().map(|case| &case["wire"]) {
        dispatch(&mut app, "importSnapshot", Some(&json!({ "payload": payload(invalid), "name": name })), None).await.unwrap();
        assert_eq!(projection_of(&app), initial, "a malformed batch leaves the whole document unchanged");
    }
    let import = json!({ "payload": payload(wire), "name": name });
    dispatch(&mut app, "importSnapshot", Some(&import), None).await.unwrap();
    let merged = projection_of(&app);
    assert_eq!(merged["objects"], initial["objects"]);
    let capsule = merged.pointer("/meta/kindCatalogs/objects").and_then(Value::as_array).unwrap().iter().find(|row| row["id"].as_str() == Some("capsule")).unwrap();
    assert_eq!(capsule["representations"][1]["url"], wire["objectKinds"][0]["representations"][1]["url"]);
    assert_eq!(capsule["vortices"][0]["point"], wire["objectKinds"][0]["vortices"][0]["point"]);
    dispatch(&mut app, "importSnapshot", Some(&import), None).await.unwrap();
    assert_eq!(projection_of(&app), merged);
    let rule_id = |snapshot: &Value| snapshot.pointer("/meta/kindCompatibility/0/id").and_then(Value::as_str).map(str::to_owned);
    assert_eq!(rule_id(&merged).as_deref(), wire["kindCompatibility"][0]["id"].as_str());
    let mut renamed = wire.clone();
    let row = &mut renamed.get_mut("kindCompatibility").and_then(Value::as_array_mut).unwrap()[0];
    *row.get_mut("id").unwrap() = Value::String("rule-door-renamed".into());
    let rename = json!({ "payload": payload(&renamed), "name": name });
    dispatch(&mut app, "importSnapshot", Some(&rename), None).await.unwrap();
    let updated = projection_of(&app);
    assert_eq!(rule_id(&updated).as_deref(), Some("rule-door-renamed"));
    dispatch(&mut app, "undo", None, None).await.unwrap();
    assert_eq!(projection_of(&app), merged);
    dispatch(&mut app, "redo", None, None).await.unwrap();
    assert_eq!(projection_of(&app), updated);
    dispatch(&mut app, "undo", None, None).await.unwrap();
    dispatch(&mut app, "undo", None, None).await.unwrap();
    assert_eq!(projection_of(&app), initial);
}


#[path = "../../../../../../../../../../../🧱️block/🔨️modules/🔀️exchange/🎒️catalog-bundles/🦀️.rs"]
mod portable_catalog_bundle;

/// 📦️ Large catalog files and intrinsic bytes share one reversible catalog edit.
#[semio_framework_async_macros::async_test]
async fn puzzle3d_catalog_file_and_kit_in_import_media_restore_portable_glbs() {
    use portable_catalog_bundle as bundle;
    use semio_framework_pack_json::{JsonMemberPolicy, parse};
    use semio_framework_value::{DslValue, ToValue};
    use semio_plugin::{MediaArtifact, MediaArtifactDescriptor, MediaWireFormat, artifact_app_laws::consume_media};

    let fixture = parse(include_str!("../../../../../../../../../../../🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🗜️document-zip.json"), JsonMemberPolicy::Reject).unwrap();
    let wire = parse(include_str!("../../../../../../../../../../../🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json"), JsonMemberPolicy::Reject).unwrap();
    let mesh = bundle::fixture_triangle(&fixture["portableCatalog"]["mesh"]);
    let expected_mesh = bundle::mesh_data_url(&mesh).unwrap();
    let shared = fixture["portableCatalog"]["portableUrl"].as_str().unwrap();
    let mut fragment = wire["wire"].clone();
    let metadata = &wire["metadataTransfer"];
    let object = &mut fragment.get_mut("objectKinds").and_then(Value::as_array_mut).unwrap()[0];
    object.as_object_mut().unwrap().insert("variant", metadata["variant"].clone());
    let representations = object.get_mut("representations").and_then(Value::as_array_mut).unwrap();
    representations[1].as_object_mut().unwrap().insert("attributes", metadata["representationAttributes"].clone());
    *representations[1].get_mut("url").unwrap() = Value::String(bundle::reference(1));
    let mut external = representations[2].clone();
    *external.get_mut("id").unwrap() = Value::String("shared".into());
    *external.get_mut("url").unwrap() = Value::String(shared.into());
    *representations[2].get_mut("url").unwrap() = Value::String(bundle::reference(3));
    representations.insert(2, external);
    let vortex_kind = &mut fragment.get_mut("vortexKinds").and_then(Value::as_array_mut).unwrap()[0];
    *vortex_kind.get_mut("name").unwrap() = metadata["vortexKindName"].clone();
    let mut misplaced = fragment.clone();
    let kind = &mut misplaced.get_mut("objectKinds").and_then(Value::as_array_mut).unwrap()[0];
    let misplaced_rows = kind.get_mut("representations").and_then(Value::as_array_mut).unwrap();
    *misplaced_rows[1].get_mut("url").unwrap() = Value::String(bundle::reference(3));
    let encode = |value: &Value| bundle::CatalogBundle {
        catalog: value.to_string(),
        meshes: std::collections::BTreeMap::from([(1, mesh.clone()), (3, mesh.clone())]),
    }.encode(bundle::PUZZLE3D_MANIFEST_BYTES).unwrap();
    let archive = encode(&fragment);
    let bad_archive = encode(&misplaced);
    assert!(archive.len() > bundle::PUZZLE3D_MANIFEST_BYTES);

    let mut app = app().await;
    dispatch(&mut app, "setActiveExample", Some(&json!({ "exampleId": "" })), None).await.unwrap();
    dispatch(&mut app, "addObjectKind", Some(&json!({ "objectKind": "Object", "origin": [3.0, 0.0, 0.0] })), None).await.unwrap();
    let initial = projection_of(&app);
    let file = |bytes: &[u8]| json!({
        "name": "capsule.puzzle-catalog.zip",
        "payload": format!("data:application/zip;base64,{}", semio_framework_io_base64::base64_standard_encode(bytes)),
    });
    dispatch(&mut app, "importSnapshot", Some(&file(&bad_archive)), None).await.unwrap();
    assert_eq!(projection_of(&app), initial, "a misplaced attachment cannot commit a catalog change");
    dispatch(&mut app, "importSnapshot", Some(&file(&archive)), None).await.unwrap();
    let merged = projection_of(&app);
    assert_eq!(merged["objects"], initial["objects"]);
    let rule_id = merged.pointer("/meta/kindCompatibility/0/id").and_then(Value::as_str);
    assert_eq!(rule_id, fragment["kindCompatibility"][0]["id"].as_str());
    let capsule = merged.pointer("/meta/kindCatalogs/objects").and_then(Value::as_array).unwrap().iter().find(|row| row["id"].as_str() == Some("capsule")).unwrap();
    let rows = capsule["representations"].as_array().unwrap();
    assert_eq!(rows.iter().map(|row| row["id"].as_str().unwrap()).collect::<Vec<_>>(), ["notes", "main", "shared", "alternate"]);
    assert_eq!(capsule["variant"], metadata["variant"]);
    assert_eq!(rows[1]["attributes"][0]["key"], metadata["representationAttributes"][0]["key"]);
    assert_eq!(rows[1]["attributes"][1]["value"], metadata["representationAttributes"][1]["value"]);
    let kinds = merged.pointer("/meta/kindCatalogs/vortices").and_then(Value::as_array).unwrap();
    let door = kinds.iter().find(|row| row["id"].as_str() == Some("door")).unwrap();
    assert_eq!(door["name"], metadata["vortexKindName"]);
    assert_eq!(rows[1]["url"].as_str(), Some(expected_mesh.as_str()));
    assert_eq!(rows[2]["url"].as_str(), Some(shared));
    assert_eq!(rows[3]["url"].as_str(), Some(expected_mesh.as_str()));
    assert_eq!(capsule["vortices"][0]["point"], fragment["objectKinds"][0]["vortices"][0]["point"]);
    dispatch(&mut app, "undo", None, None).await.unwrap();
    assert_eq!(projection_of(&app), initial);

    let descriptor = MediaArtifactDescriptor {
        edge_id: None, port_id: Some("catalog:out".into()), kind_id: Some("kit.catalog".into()),
        media_type: Some(MediaType { class: MediaClass::Kit, form: MediaForm::Type }),
        wire: MediaWireFormat::Intrinsic { schema: "kit.catalog".into() }, blob_hash: None,
    };
    let envelope = store::pack_rt::encode_wire_value(&descriptor.to_value());
    let media = |bytes| MediaArtifact {
        descriptor: FromValue::from_value(store::pack_rt::decode_wire_value(&envelope).unwrap()).unwrap(),
        data: store::pack_rt::encode_wire_value(&DslValue::Bytes(bytes)),
    };
    {
        let (raw, cx) = app.parts();
        assert!(consume_media(raw, "kit:in", media(bad_archive), cx).await.is_err());
    }
    assert_eq!(projection_of(&app), initial);
    {
        let (raw, cx) = app.parts();
        consume_media(raw, "kit:in", media(archive.clone()), cx).await.unwrap();
        consume_media(raw, "kit:in", media(archive), cx).await.unwrap();
    }
    assert_eq!(projection_of(&app), merged, "both entry points author the same catalog");
    dispatch(&mut app, "undo", None, None).await.unwrap();
    assert_eq!(projection_of(&app), initial, "the repeated intrinsic delivery adds no history row");
}


/// 📥️ A host-staged catalog is one undoable edit and rejects incomplete asset maps.
#[semio_framework_async_macros::async_test]
async fn puzzle3d_host_staged_catalog_imports_only_bound_roots() {
    let fixture = semio_framework_pack_json::parse(include_str!("../../../../../../../../../../../🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧩️puzzle/📋️catalog.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let mut fragment = fixture["wire"].clone();
    let object = &mut fragment.get_mut("objectKinds").and_then(Value::as_array_mut).unwrap()[0];
    let rows = object.get_mut("representations").and_then(Value::as_array_mut).unwrap();
    *rows[1].get_mut("url").unwrap() = Value::String("semio-catalog:meshes/1.glb".into());
    let url = format!("semio-blob:{}:1440388b", "a".repeat(64));
    let payload = fragment.to_string();
    let mut app = app().await;
    let before = projection_of(&app);
    for (name, marker, assets) in [
        ("catalog.puzzle-catalog.zip", "manifest", "{}".to_owned()),
        ("catalog.json", "manifest", json!({"1": url}).to_string()),
        ("catalog.puzzle-catalog.zip", "other", json!({"1": url}).to_string()),
    ] {
        dispatch(&mut app, "importSnapshot", Some(&json!({"name": name, "payload": payload, "fileCatalog": marker, "fileCatalogAssets": assets})), None).await.unwrap();
        assert_eq!(projection_of(&app), before);
    }
    for bad in [
        json!({"name":"catalog.puzzle-catalog.zip", "payload":payload, "fileCatalog":"manifest"}),
        json!({"name":"catalog.puzzle-catalog.zip", "payload":"not JSON", "fileCatalog":"manifest", "fileCatalogAssets":json!({"1":url}).to_string()}),
    ] {
        dispatch(&mut app, "importSnapshot", Some(&bad), None).await.unwrap();
        assert_eq!(projection_of(&app), before);
    }
    let args = json!({"name":"catalog.puzzle-catalog.zip", "payload":payload, "fileCatalog":"manifest", "fileCatalogAssets":json!({"1":url}).to_string()});
    dispatch(&mut app, "importSnapshot", Some(&args), None).await.unwrap();
    let after = projection_of(&app);
    let kinds = after.pointer("/meta/kindCatalogs/objects").and_then(Value::as_array).unwrap();
    let capsule = kinds.iter().find(|row| row["id"].as_str() == Some("capsule")).unwrap();
    assert_eq!(capsule["representations"][1]["url"].as_str(), Some(url.as_str()));
    dispatch(&mut app, "undo", None, None).await.unwrap();
    assert_eq!(projection_of(&app), before);
}

//#endregion 🔖️KitInPort

//#region 🔖️Convergence
/// 🧪️ Definitional convergence proof: two instances on one backbone make DISJOINT object edits and,
/// after exchanging operations, both converge to contain BOTH objects — impossible under
/// whole-document `setSnapshot` snapshots, which would clobber one side.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_object_edits_via_backbone() {
    use semio_plugin::artifact_app_laws;
    use store::os_store::backbone::MemoryBackbone;
    let mut instance_a = app_for_actor("alice").await;
    let mut instance_b = app_for_actor("bob").await;
    let seeded = object_count(&instance_a);
    let (backbone_a, backbone_b) = MemoryBackbone::pair("mem://puzzle3d-convergence", "mem://puzzle3d-convergence").await;
    instance_a.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_a)).await.expect("attach a");
    instance_b.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_b)).await.expect("attach b");

    dispatch(&mut instance_a, "addObjectKind", Some(&json!({ "objectKind": "Object", "origin": [1.0, 0.0, 0.0] })), None).await.expect("a adds object");
    dispatch(&mut instance_b, "addObjectKind", Some(&json!({ "objectKind": "Object", "origin": [2.0, 0.0, 0.0] })), None).await.expect("b adds object");

    let ids = |app: &Puzzle3dApp| app.snapshot().expect("scene").typed().objects.iter().map(|object| object.id.clone()).collect::<std::collections::BTreeSet<_>>();
    let expected = ids(&instance_a).union(&ids(&instance_b)).cloned().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(expected.len(), seeded + 2, "the two actors authored distinct objects");
    for app in [&mut instance_a, &mut instance_b] {
        let (raw, cx) = app.parts();
        let mut delivery = None;
        for _ in 0..4096 {
            if !raw.original_atomic_outbound_pending() { break; }
            let grant = cx.original_turn_ceiling().0;
            artifact_app_laws::fixture_renew_turn(cx, artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("renew outbound turn");
            raw.advance_original_atomic_outbound(&mut delivery, [1; 32], cx).expect("advance memory queue");
        }
        assert!(!raw.original_atomic_outbound_pending(), "the local queue takes the committed edit");
    }
    for app in [&mut instance_a, &mut instance_b] {
        let (raw, cx) = app.parts();
        let grant = cx.original_turn_ceiling().0;
        artifact_app_laws::fixture_renew_turn(cx, artifact_app_laws::OriginalFixtureCaller::turn_fuel(), grant).expect("renew inbound turn");
        raw.tick_backbone(&mut artifact_app_laws::fixture_identity(), cx).await.expect("receive the peer edit");
        assert_eq!(ids(app), expected);
    }
    assert_eq!(object_count(&instance_a), seeded + 2, "instance A must contain both objects");
    assert_eq!(object_count(&instance_b), seeded + 2, "instance B must contain both objects");
}

//#endregion 🔖️Convergence

//#region 🔖️Close
/// 🧹️ ticket 26/09/02/PUZZLE-3D-END-TO-END: the app-close contract, stated exactly once and asserted
/// by a test rather than by a destructor. `VcsArtifactApp::close_step` walks seven owned lanes in a
/// fixed order (`document-store`, `config-store`, `draft-store`, `presence-store`, `transient-store`,
/// window-transient, `interaction-store`) and every lane is mandatory: `drive_artifact_owned_disposer`
/// faults `interactive-job.close-owned-disposer-missing` the moment `A::build_<lane>_disposer()`
/// returned `None`. Until that holds for every lane, no puzzle3d instance can ever reach its
/// terminal-empty witness — in a test process OR in a host, where the same `close_step` runs on
/// shutdown and the framework-installed `ArtifactStoreCursorDisposer` members then panic in `Drop`.
#[semio_framework_async_macros::async_test]
async fn fixture_app_reaches_its_terminal_empty_close_witness() {
    match close_witness(&mut app().await) {
        Ok(true) => {}
        Ok(false) => panic!("close_step reported Complete without reaching terminal-empty ownership"),
        Err(fault) => panic!("every owned close lane must supply its bounded disposer, got {fault:?}"),
    }
}
//#endregion 🔖️Close
