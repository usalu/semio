//! 🧬️ Geometry media and owner tests of the CAD editor unit tests: the imported typed owners, the intrinsic and owned geometry media, the pricing and the parent operation pack. See [`super`].

use super::*;
use semio_framework_test_fixtures::fixture_path;

#[test]
fn cad_imported_geometry_batches_preserve_exact_typed_owners_and_controlled_close() {
    use semio_os_kernel::MemberStoreOwnedBatch;
    use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::RetireOwned};
    use {semio_s_artifact_stdio_semio_brep::schema::mutations::SemioBrepMutation, semio_s_artifact_stdio_semio_brep::schema::mutations::create_vertex::CreateVertex, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation, semio_s_artifact_stdio_semio_model::schema::mutations::insert_element::InsertElement};
    fn close<M: RetireOwned + semio_framework_value::ToValue>(operations: Vec<M>) {
        let pointer = operations.as_ptr();
        let oracle = serde_json::to_value(semio_framework_value::ToValue::to_value(&operations)).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 64, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let (mut batch, birth) = MemberStoreOwnedBatch::try_new(operations, grant).unwrap_or_else(|(error, _)| panic!("exact imported typed owner authority: {error:?}"));
        assert!(birth.fits(grant));
        assert_eq!(batch.mutations::<M>().unwrap().as_ptr(), pointer);
        assert_eq!(serde_json::to_value(semio_framework_value::ToValue::to_value(batch.mutations::<M>().unwrap())).unwrap(), oracle);
        assert_eq!(run_original_effect(RetainedCloneGrant::default(), |effect| batch.close_granted(effect)).expect("funded fixture effect").unwrap().progress(), Default::default());
        let mut idle = 0;
        for _ in 0..100000 {
            if batch.terminal_is_empty() { break; }
            let demand = batch.next_demands(64).unwrap();
            let turn = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes.max(demand.copy_bytes), maximum_capacity_bytes: grant.maximum_capacity_bytes.max(demand.capacity_bytes), maximum_release_bytes: grant.maximum_release_bytes.max(demand.release_bytes), maximum_depth: grant.maximum_depth.max(demand.depth), ..grant };
            let progress = run_original_effect(turn, |effect| batch.close_granted(effect)).expect("funded fixture effect").unwrap().progress();
            assert!(progress.fits(turn));
            idle = if progress == Default::default() { idle + 1 } else { 0 };
            assert!(idle < 64, "batch close made no progress with demand {demand:?} and grant {turn:?}");
        }
        assert!(batch.terminal_is_empty());
    }
    let text = std::fs::read_to_string(fixture_path!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj")).expect("../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj").leak();
    let imported = semio_s_artifact_cad_cad_io::import::deserializers::artifacts::obj::v3_0::any::deserialize_objects(text).unwrap().remove(0);
    let corpus: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json").leak()).unwrap();
    let mesh = semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(&imported.geometry).unwrap();
    assert_eq!(mesh.indices.len() / 3, corpus["intrinsicGeometry"]["triangleCount"].as_u64().unwrap() as usize);
    assert_eq!(imported.geometry.vertices.len(), corpus["intrinsicGeometry"]["analyticVertexCount"].as_u64().unwrap() as usize);
    let first = &imported.geometry.vertices[0];
    close(vec![SemioBrepMutation::CreateVertex(CreateVertex { id: first.id.clone(), point: first.point, tol: first.tol, at: None })]);
    close(vec![SemioModelMutation::InsertElement(InsertElement { element: imported.element, at: None })]);
}

#[test]
fn cad_imported_geometry_model_operation_wire_preserves_original_forward_inverse() {
    use protocol::OpBinary;
    use semio_os_kernel::{ArtifactPreparedOperationCursor, ArtifactPreparedOperationProgress};
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    use {semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelElement, semio_s_artifact_stdio_semio_model::schema::mutations::SemioModelMutation, semio_s_artifact_stdio_semio_model::schema::mutations::insert_element::InsertElement, semio_s_artifact_stdio_semio_model::schema::mutations::remove_element::RemoveElement, semio_s_artifact_stdio_semio_model::io::binary::mutations::prepared_operation_wire_source};
    let fixture: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/🚪️io/💾️binary/🧬️mutations/🫳️borrowed/🧪️tests/🧫️fixtures/🔣️.json")).expect("../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🏛️model/🚪️io/💾️binary/🧬️mutations/🫳️borrowed/🧪️tests/🧫️fixtures/🔣️.json").leak()).unwrap();
    for row in fixture["elements"].as_array().unwrap() {
        let element: SemioModelElement = semio_framework_pack_json::from_json_str(&serde_json::to_string(row).unwrap(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let inverse = SemioModelMutation::RemoveElement(RemoveElement { id: element.id.clone() });
        for operation in [SemioModelMutation::InsertElement(InsertElement { element, at: None }), inverse] {
            let expected = operation.encode_op().unwrap();
            assert!(prepared_operation_wire_source(&operation).is_some(), "original imported Model operation requires exact borrowed receipt authority");
            for maximum in [1, 3, 7, 64, 256] {
                let mut cursor = ArtifactPreparedOperationCursor::default();
                let mut actual = Vec::with_capacity(expected.len());
                for _ in 0..expected.len() * 4 + 128 {
                    let mut output = [0; 256];
                    let (denied, heap) = run_original_effect(RetainedCloneGrant::default(), |effect| semio_framework_io_sqlite_snapshot_testing_backing::measure(|| cursor.advance(prepared_operation_wire_source(&operation).unwrap(), &mut output, effect).unwrap())).expect("funded fixture effect");
                    assert_eq!(denied, ArtifactPreparedOperationProgress::default());
                    assert_eq!((heap.bytes, heap.released_bytes), (0, 0));
                    let grant = RetainedCloneGrant::one_payload_turn(maximum.max(cursor.next_minimum_copy_bytes()), 64);
                    let (progress, heap) = run_original_effect(grant, |effect| semio_framework_io_sqlite_snapshot_testing_backing::measure(|| cursor.advance(prepared_operation_wire_source(&operation).unwrap(), &mut output[..maximum.min(64)], effect).unwrap())).expect("funded fixture effect");
                    assert_eq!((heap.bytes, heap.released_bytes), (0, 0));
                    assert!(progress.written_bytes <= maximum.min(64) && progress.copied_bytes <= grant.maximum_copy_bytes);
                    actual.extend_from_slice(&output[..progress.written_bytes]);
                    if progress.complete { break; }
                }
                assert_eq!(actual, expected);
                assert_eq!(SemioModelMutation::decode_op(&actual).unwrap(), operation);
                let (closed, heap) = run_original_effect(RetainedCloneGrant { maximum_items: 1, ..Default::default() }, |effect| semio_framework_io_sqlite_snapshot_testing_backing::measure(|| cursor.close(effect).unwrap())).expect("funded fixture effect");
                assert!(closed.complete);
                assert_eq!((heap.bytes, heap.released_bytes), (0, 0));
            }
        }
    }
}

/// 🎞️ Actual CAD media import publishes its exact composed child and retains the file's geometry.
#[semio_framework_async_macros::async_test]
async fn cad_intrinsic_geometry_media_preserves_actual_file_owner() {
    use semio_plugin::app::ArtifactEditor;
    use semio_framework_value::DslValue;
    let corpus: Value = semio_framework_pack_json::from_json_str(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json").leak(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    assert_eq!(corpus["intrinsicGeometry"]["childPublication"], "insertElement");
    assert_eq!(corpus["intrinsicGeometry"]["geometryOwner"], "persistedArtifact");
    let text = std::fs::read_to_string(fixture_path!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj")).expect("../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj").leak();
    let mut mounted = new_app().await;
    let scene = mounted.snapshot().expect("mounted snapshot");
    let children = mounted.test_child_content_view();
    let history = empty_history();
    let media_type = MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh };
    let mut meshes = Vec::new();
    for (index, payload) in [
        MediaPayload::Structured { schema: "obj.3.0.geometry".into(), json: text.into() },
        MediaPayload::Intrinsic { schema: "obj.3.0.geometry".into(), value: DslValue::String(text.into()) },
        MediaPayload::Intrinsic { schema: "obj.3.0.geometry".into(), value: DslValue::Bytes(text.as_bytes().to_vec()) },
    ].into_iter().enumerate() {
        let operation = semio_plugin::AppOperationContext { app_instance_id: TEST_INSTANCE, parent_document_id: scene.id.clone(), operation_id: index as u64 + 1, generation: 1, canonical_base_revision: [0; 32], retained: UNBOUNDED_STEP_GRANT, authoring_seed: format!("cad-media-{index}") };
        let view = ArtifactView::with_children(&scene, &history, children.clone()).bound_to_operation(operation);
        let media = Media { media_type: media_type.clone(), payload };
        assert!(<CadPlayApp as ArtifactEditor>::import_media("geometry:in", &media, &ArtifactView::new(&scene, &history)).is_err(), "an uncomposed view cannot publish a geometry child");
        let mut cancelled = <CadPlayApp as ArtifactEditor>::import_media("geometry:in", &media, &view).expect("cancellable owned geometry import");
        let quoted = |demand: semio_framework_value::RetirementDemand, items: usize| semio_framework_value::RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes.max(65_536), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        let preparing = quoted(cancelled.child_preparation_demands(65_536).expect("child preparation quote"), 0);
        assert!(matches!(run_original_effect(preparing, |effect| cancelled.prepare_child_one(effect)).expect("funded fixture effect").unwrap(), semio_plugin::app::ChildEmitPreparationStep::Pending(progress) if progress == Default::default()));
        let closing = quoted(cancelled.child_close_demands(65_536).expect("child close quote").expect("a cancelled import still owns its geometry child"), 0);
        assert_eq!(run_original_effect(closing, |effect| cancelled.close_child_original(effect)).expect("funded fixture effect").unwrap(), Some(semio_plugin::PluginLifecycleStep::Progress(Default::default())));
        let mut retired = false;
        for _ in 0..4096 {
            let Some(demand) = cancelled.child_close_demands(65_536).expect("child close quote") else { retired = true; break; };
            let grant = quoted(demand, 1);
            match run_original_effect(grant, |effect| cancelled.close_child_original(effect)).expect("funded fixture effect").unwrap() {
                None => { retired = true; break; },
                Some(semio_plugin::PluginLifecycleStep::Progress(progress)) => { assert!(progress.copied_items <= 1 && progress.released_bytes <= grant.maximum_release_bytes); },
                Some(step) => panic!("cancelled geometry child must reach its exact empty witness: {step:?}"),
            }
        }
        assert!(retired && cancelled.child_preparations.is_empty() && cancelled.child_emits.is_empty());
        assert_eq!(mounted.snapshot().unwrap(), scene, "cancellation publishes no parent or child prefix");
        let mut emit = <CadPlayApp as ArtifactEditor>::import_media("geometry:in", &media, &view).expect("actual valid owned geometry file");
        assert_eq!(emit.artifact_mutations.len(), 1);
        let CadMutation::CreateBrep(created) = &emit.artifact_mutations[0] else { panic!("exact parent topology creation") };
        let created = created.clone();
        assert_eq!(created.target.dialect.subset, corpus["intrinsicGeometry"]["geometrySubset"].as_str().unwrap());
        assert!(emit.transaction.is_some());
        assert!(emit.config_mutations.is_empty());
        assert!(emit.effects.is_empty());
        let mut ready = false;
        let mut idle = 0;
        for _ in 0..4096 {
            let demand = emit.child_preview_preparation_demands(65_536).expect("child preparation quote");
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes.max(65_536), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
            match run_original_effect(grant, |effect| emit.prepare_child_preview_one(effect)).expect("funded fixture effect").expect("bounded media child preparation") {
                semio_plugin::app::ChildEmitPreparationStep::Ready(_) => { ready = true; break; },
                semio_plugin::app::ChildEmitPreparationStep::Pending(progress) => {
                    assert!(progress.fits(grant));
                    idle = if progress == Default::default() { idle + 1 } else { 0 };
                    assert!(idle < 64, "media preview stalled with demand {demand:?} and grant {grant:?}");
                },
                semio_plugin::app::ChildEmitPreparationStep::Refused(fault, _) => panic!("media child preparation: {}", fault.message),
            }
        }
        assert!(ready);
        assert_eq!(emit.child_emits.len(), corpus["intrinsicGeometry"]["atomicChildren"].as_u64().unwrap() as usize);
        let geometry_child = &emit.child_emits[0];
        assert_eq!(geometry_child.slot, corpus["intrinsicGeometry"]["geometrySlot"].as_str().unwrap());
        assert_eq!(geometry_child.child_id, created.child_id);
        assert!(geometry_child.ops.is_empty(), "the imported topology is the child's genesis, not an operation");
        let genesis = geometry_child.genesis.as_ref().expect("actual retained topology genesis");
        let geometry = <semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&genesis.initial_pack).expect("genesis carries the imported topology");
        let child = &emit.child_emits[1];
        assert_eq!(child.slot, corpus["intrinsicGeometry"]["childSlot"].as_str().unwrap());
        assert_eq!(child.child_id, semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, CadPaneId::Shape).unwrap().child_id);
        assert_eq!(child.ops.len(), 1);
        let mutation: SemioModelMutation = protocol::OpBinary::decode_op(&child.ops[0]).expect("canonical child operation");
        let SemioModelMutation::InsertElement(insert) = mutation else { panic!("exact insert-element media mutation") };
        assert_eq!(insert.element.geometry, semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef::Brep { brep_id: created.child_id.clone() });
        meshes.push(semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(&geometry).expect("retained topology projects after importer disposal"));
    }
    for payload in [
        MediaPayload::Intrinsic { schema: "obj.3.0.geometry".into(), value: DslValue::Null },
        MediaPayload::Intrinsic { schema: "obj.3.0.geometry".into(), value: DslValue::String("invalid geometry".into()) },
        MediaPayload::Binary { format_kind: "obj.3.0.geometry".into(), blob_hash: "addressed external owner".into() },
    ] {
        let media = Media { media_type: media_type.clone(), payload };
        assert!(<CadPlayApp as ArtifactEditor>::import_media("geometry:in", &media, &ArtifactView::new(&scene, &history)).is_err());
    }
    drop(children);
    close(&mut mounted);
    for mesh in meshes {
        assert_eq!(mesh.indices.len() / 3, corpus["intrinsicGeometry"]["triangleCount"].as_u64().unwrap() as usize);
        assert_eq!(mesh.indices.iter().copied().collect::<std::collections::BTreeSet<_>>().len(), corpus["intrinsicGeometry"]["positionCount"].as_u64().unwrap() as usize);
        assert_eq!(mesh.vertex_ids.iter().filter(|id| **id != u32::MAX).count(), corpus["intrinsicGeometry"]["analyticVertexCount"].as_u64().unwrap() as usize);
        assert_eq!(mesh.positions.len() / 3, (corpus["intrinsicGeometry"]["positionCount"].as_u64().unwrap() + corpus["intrinsicGeometry"]["analyticVertexCount"].as_u64().unwrap()) as usize);
        assert_eq!(mesh.face_ids.len(), mesh.indices.len() / 3);
        mesh.validate_component_references().unwrap();
        let bounds: Vec<Vec<f32>> = [false, true].into_iter().map(|maximum| (0..3).map(|axis| mesh.positions.chunks_exact(3).map(|point| point[axis]).reduce(|left, right| if maximum { left.max(right) } else { left.min(right) }).expect("owned imported positions")).collect()).collect();
        let expected_bounds: Vec<Vec<f32>> = serde_json::from_str(&corpus["intrinsicGeometry"]["bounds"].to_string()).unwrap();
        assert_eq!(bounds, expected_bounds, "geometry resolves after the import kernel is gone");
    }
}

/// 🧊️ The mounted import retains actual geometry as one undoable parent and two-child publication.
#[semio_framework_async_macros::async_test]
async fn cad_owned_geometry_media_settles_renders_and_undo_redoes_atomically() {
    use semio_plugin::PluginApp;
    let corpus: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json").leak()).unwrap();
    let mut app = new_app().await;
    let before = app.snapshot().unwrap();
    let before_model = pane_model(&app, CadPaneId::Shape).await;
    let text = std::fs::read_to_string(fixture_path!("../../../../../../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj")).expect("../../../../../🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj").leak();
    let pricing: serde_json::Value = serde_json::from_str(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎞️media-pricing.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎞️media-pricing.json").leak()).unwrap();
    let large_source = format!("{}{}", pricing["prefix"].as_str().unwrap().repeat(pricing["repeat"].as_u64().unwrap() as usize), text);
    assert!(large_source.len() > pricing["closeMaximumBytes"].as_u64().unwrap() as usize);
    let media = Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh }, payload: MediaPayload::Structured { schema: "obj.3.0.geometry".into(), json: large_source } };
    let outcome: Result<(), String> = async {
        import_media(&mut app.0, "geometry:in", media, &meta(semio_os_kernel::LOCAL_ACTOR_ID), app.1.cx()).await.map_err(|error| format!("{error:?}"))?;
        settle(&mut app).await;
        let after = app.snapshot().unwrap();
        if after.breps.len() != before.breps.len() + 1 { return Err("import did not create exactly one retained geometry sibling".into()); }
        let after_model = pane_model(&app, CadPaneId::Shape).await;
        if after_model.elements.len() != before_model.elements.len() + 1 { return Err("import did not insert exactly one model element".into()); }
        let geometry_id = after.breps.last().unwrap().child_id.clone();
        let element = after_model.elements.last().unwrap();
        if element.geometry != (semio_s_artifact_stdio_semio_model::schema::snapshot::GeometryRef::Brep { brep_id: geometry_id.clone() }) { return Err("model geometry reference escaped its exact retained sibling".into()); }
        let children = app.test_child_content_view();
        let expected = semio_s_artifact_cad_cad_io::import::deserializers::artifacts::obj::v3_0::any::deserialize_objects(text).ok_or("original OBJ fixture did not parse")?.remove(0).geometry;
        let actual = children.typed_read::<semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>("breps", &geometry_id).map_err(|error| format!("genesis child read failed: {error:?}"))?;
        if *actual != expected { return Err("published genesis child differs from the original imported topology".into()); }
        drop(actual);
        let panes = semio_s_artifact_cad_cad_play::CadComposedPanes::compose(&after, &children);
        let pane = panes.pane(CadPaneId::Shape);
        let object = pane.objects.iter().find(|object| object.id == element.id).ok_or("imported object is absent from composed rendering")?;
        let mesh = object_mesh_data(object, pane.geometry(CadPaneId::Shape));
        let positions = mesh.positions.chunks_exact(3).collect::<Vec<_>>();
        let bounds: Vec<Vec<f32>> = [false, true].into_iter().map(|maximum| (0..3).map(|axis| positions.iter().map(|point| point[axis]).reduce(|left, right| if maximum { left.max(right) } else { left.min(right) }).unwrap_or(f32::NAN)).collect()).collect();
        let witness = &corpus["intrinsicGeometry"];
        let expected_bounds: Vec<Vec<f32>> = serde_json::from_value(witness["bounds"].clone()).map_err(|error| format!("invalid OBJ bounds witness: {error}"))?;
        let triangles = mesh.indices.len() / 3;
        if triangles != witness["triangleCount"].as_u64().unwrap() as usize { return Err(format!("rendered OBJ triangle count differs: {triangles}")); }
        let indexed_positions = mesh.indices.iter().copied().collect::<std::collections::BTreeSet<_>>().len();
        let analytic_vertices = mesh.vertex_ids.iter().filter(|id| **id != u32::MAX).count();
        if indexed_positions != witness["positionCount"].as_u64().unwrap() as usize { return Err(format!("rendered OBJ indexed position count differs: {indexed_positions}")); }
        if analytic_vertices != witness["analyticVertexCount"].as_u64().unwrap() as usize { return Err(format!("rendered OBJ analytic vertex count differs: {analytic_vertices}")); }
        if bounds != expected_bounds { return Err(format!("rendered OBJ bounds differ: {bounds:?}, expected {expected_bounds:?}")); }
        let mut kernel = cad_brep_kernel();
        let solids = semio_s_artifact_cad_cad_inferences::pane_world_solids(&mut kernel, std::slice::from_ref(object), pane.geometry(CadPaneId::Shape));
        let export = export_solids_as(&mut kernel, &solids, "obj", "owned-geometry").ok_or("owned topology did not export")?;
        let exported = semio_s_artifact_cad_cad_io::import::deserializers::artifacts::obj::v3_0::any::deserialize_objects(export.data.as_str().ok_or("OBJ export was not text")?).ok_or("owned OBJ export did not parse")?.remove(0);
        let exported_mesh = semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(&exported.geometry)?;
        let exported_bounds: Vec<Vec<f32>> = [false, true].into_iter().map(|maximum| (0..3).map(|axis| exported_mesh.positions.chunks_exact(3).map(|point| point[axis]).reduce(|left, right| if maximum { left.max(right) } else { left.min(right) }).unwrap_or(f32::NAN)).collect()).collect();
        if exported_mesh.positions.len() / 3 != positions.len() || exported_bounds != bounds { return Err("OBJ export substituted geometry outside the exact retained topology child".into()); }
        let mut moved = object.clone();
        moved.origin = serde_json::from_value(witness["translation"].clone()).map_err(|error| format!("invalid OBJ translation witness: {error}"))?;
        let moved_solids = semio_s_artifact_cad_cad_inferences::pane_world_solids(&mut kernel, std::slice::from_ref(&moved), pane.geometry(CadPaneId::Shape));
        let moved_export = export_solids_as(&mut kernel, &moved_solids, "obj", "owned-geometry-moved").ok_or("translated open OBJ did not export")?;
        let moved_import = semio_s_artifact_cad_cad_io::import::deserializers::artifacts::obj::v3_0::any::deserialize_objects(moved_export.data.as_str().ok_or("translated OBJ export was not text")?).ok_or("translated OBJ export did not parse")?.remove(0);
        let moved_mesh = semio_s_artifact_cad_cad_model::geometry::mesh_from_owned_brep(&moved_import.geometry)?;
        let moved_bounds: Vec<Vec<f32>> = [false, true].into_iter().map(|maximum| (0..3).map(|axis| moved_mesh.positions.chunks_exact(3).map(|point| point[axis]).reduce(|left, right| if maximum { left.max(right) } else { left.min(right) }).unwrap_or(f32::NAN)).collect()).collect();
        let shifted: Vec<Vec<f32>> = serde_json::from_value(witness["translatedBounds"].clone()).map_err(|error| format!("invalid translated OBJ bounds witness: {error}"))?;
        if moved_bounds != shifted { return Err(format!("translated open OBJ bounds differ: {moved_bounds:?}, expected {shifted:?}")); }
        let mut unavailable = pane.geometry(CadPaneId::Shape).cloned().ok_or("owned pane geometry projection absent")?;
        unavailable.owned_breps.clear();
        unavailable.owned_meshes.insert(geometry_id.clone(), semio_framework_value::retirement::arc_custody::ArcLease::new(std::sync::Arc::new(semio_plugin::MeshData::default())));
        if !object_mesh_data(object, Some(&unavailable)).positions.is_empty() || !semio_s_artifact_cad_cad_inferences::pane_world_solids(&mut kernel, std::slice::from_ref(object), Some(&unavailable)).is_empty() { return Err("unavailable declared topology was replaced by invented typology geometry".into()); }
        drop(panes);
        drop(children);
        let rows = member_rows(&mut app).await;
        let geometry_store = format!("breps/{geometry_id}");
        if rows.len() != 1 || rows[0].mutations.len() != 2 || rows[0].mutations.iter().any(|mutation| mutation.store.as_deref() == Some(geometry_store.as_str())) { return Err(format!("import does not publish one atomic parent/model row without a synthetic genesis mutation: {rows:?}")); }
        settle_history_verb(&mut app.0, "undo", TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        if app.snapshot().unwrap() != before || pane_model(&app, CadPaneId::Shape).await != before_model { return Err("undo did not restore the exact parent and model before geometry creation".into()); }
        settle_history_verb(&mut app.0, "redo", TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        if app.snapshot().unwrap() != after || pane_model(&app, CadPaneId::Shape).await != after_model { return Err("redo did not restore the exact parent and model geometry ownership".into()); }
        let heads = PluginApp::child_head_packs(&app.0).await.map_err(|fault| format!("{fault:?}"))?.into_iter().map(|entry| (entry.slot, entry.child_id, entry.head_pack)).collect::<Vec<_>>();
        let archive = PluginApp::document_archive(&mut app.0).await.map_err(|fault| format!("{fault:?}"))?;
        if !archive.members.iter().any(|member| member.owner.slot == "breps" && member.owner.child_id == geometry_id) { return Err("recursive archive omitted the exact geometry owner".into()); }
        admit_document_archive_load(&mut app.0, 94, archive, app.1.cx()).map_err(|fault| format!("{fault:?}"))?;
        settle_document_archive_load(&mut app.0, 94, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.map_err(|fault| format!("geometry archive failed: {fault:?}"))?;
        let reloaded_heads = PluginApp::child_head_packs(&app.0).await.map_err(|fault| format!("{fault:?}"))?.into_iter().map(|entry| (entry.slot, entry.child_id, entry.head_pack)).collect::<Vec<_>>();
        if app.snapshot().unwrap() != after || pane_model(&app, CadPaneId::Shape).await != after_model || reloaded_heads != heads { return Err("archive reload did not preserve exact parent, model, and topology child heads".into()); }
        let children = app.test_child_content_view();
        let panes = semio_s_artifact_cad_cad_play::CadComposedPanes::compose(&after, &children);
        let pane = panes.pane(CadPaneId::Shape);
        let object = pane.objects.iter().find(|object| object.id == element.id).ok_or("reloaded geometry is absent from the composed pane")?;
        if object_mesh_data(object, pane.geometry(CadPaneId::Shape)) != mesh { return Err("archive reload altered actual rendered topology".into()); }
        drop(panes);
        drop(children);
        Ok(())
    }.await;
    close(&mut app);
    outcome.expect("mounted retained geometry media contract");
}

#[test]
fn cad_media_pricing_retains_exact_source_through_progress_cancel_and_refusal(){
 use semio_plugin::{artifact_app_laws::OriginalWorkFixture,plugin_app_close_prelude::ArtifactReservedWork};
 use semio_framework_value::{RetainedCloneProgress,RetainedWorkOutcome};
 fn media(caller:&mut OriginalWorkFixture,source:&str,form:&str)->Media{
  let _=caller;let schema="cad.pricing.test";let payload=match form{"intrinsicText"=>MediaPayload::Intrinsic{schema:schema.into(),value:semio_framework_value::DslValue::String(source.into())},"intrinsicBytes"=>MediaPayload::Intrinsic{schema:schema.into(),value:semio_framework_value::DslValue::Bytes(source.as_bytes().to_vec())},"structuredText"=>MediaPayload::Structured{schema:schema.into(),json:source.into()},_=>unreachable!()};
  Media{media_type:MediaType{class:MediaClass::ThreeD,form:MediaForm::Mesh},payload}
 }
 let fixture:serde_json::Value=serde_json::from_str(std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🎞️media-pricing.json")).unwrap().leak()).unwrap();
 let source=format!("{}{}",fixture["prefix"].as_str().unwrap().repeat(fixture["repeat"].as_u64().unwrap()as usize),fixture["suffix"].as_str().unwrap());let count=fixture["sourceBytes"].as_u64().unwrap()as usize;let checksum=fixture["sourceChecksum"].as_str().unwrap().parse::<u64>().unwrap();assert_eq!(source.len(),count);assert_eq!(serde_json::from_str::<String>(&serde_json::to_string(&source).unwrap()).unwrap(),source);let grant=OriginalWorkFixture::stock();
 for form in fixture["forms"].as_array().unwrap(){for cut in fixture["cancelAtBytes"].as_array().unwrap().iter().map(|row|row.as_u64().unwrap()as usize).chain(std::iter::once(count)){
  let mut caller=OriginalWorkFixture::new();let media=media(&mut caller,&source,form.as_str().unwrap());let pointer=CadMediaWork::borrowed_source(&media).unwrap().as_ptr();let mut work=CadMediaWork::default();
  caller.work_turn(grant,0,|cx|{let before=cx.retained_progress();assert!(!work.price_step(&media,cx).unwrap());assert_eq!(work.priced_bytes,0);assert_eq!(cx.retained_progress(),before);Ok(())}).unwrap();
  while work.priced_bytes<cut&&!work.pricing_complete{caller.work_turn(grant,1,|cx|{let before=work.priced_bytes;assert!(!work.price_step(&media,cx).unwrap());assert!(work.priced_bytes-before<=fixture["maximumUnitBytes"].as_u64().unwrap()as usize);assert_eq!(CadMediaWork::borrowed_source(&media).unwrap().as_ptr(),pointer);Ok(())}).unwrap();}
  if cut<count{caller.cancel().cancel_now();let error=caller.turn(grant,|cx|Ok(work.price_step(&media,cx).unwrap_err())).unwrap();assert_eq!(error.code.0,"interactive-job.cancelled");caller.retire_owned(error,grant);}else{assert_eq!(work.priced_bytes,count);assert_eq!(work.price_checksum,checksum);}
  work.begin_close();for _ in 0..64{if work.terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|work.close_step(cx))).unwrap();}assert!(work.terminal_is_empty());assert_eq!(CadMediaWork::borrowed_source(&media).unwrap().as_ptr(),pointer);caller.retire_owned(media,grant);caller.finish();
 }}
 let mut caller=OriginalWorkFixture::new();let source="x".repeat(fixture["refusedBytes"].as_u64().unwrap()as usize);let media=media(&mut caller,&source,"structuredText");let pointer=CadMediaWork::borrowed_source(&media).unwrap().as_ptr();let mut work=CadMediaWork::default();let error=caller.turn(grant,|cx|{let before=cx.retained_progress();let result=work.price_step(&media,cx);assert_eq!(cx.retained_progress(),before);Ok(result.unwrap_err())}).unwrap();assert_eq!(error.code.0,"cad.media.input-capacity");assert_eq!(CadMediaWork::borrowed_source(&media).unwrap().as_ptr(),pointer);assert_eq!(work.priced_bytes,0);caller.retire_owned(error,grant);work.begin_close();for _ in 0..64{if work.terminal_is_empty(){break}caller.turn(grant,|cx|cx.with_original_retirement(|cx|work.close_step(cx))).unwrap();}assert!(work.terminal_is_empty());caller.retire_owned(media,grant);caller.finish();
}

#[test]
fn cad_imported_geometry_parent_operation_pack_keeps_exact_forward_inverse_owners() {
    use semio_framework_value::retained_clone::RetainedCloneGrant;
    let factory=<CadPlayApp as ArtifactEditor>::build_artifact_store_one_item_preparation_factory().unwrap();
    let input=[
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/⚡create-energy-model/⚡️rehandles/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/⚡create-energy-model/⚡️rehandles/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/⚡create-energy-model/⚡️rehandles/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/⚡create-energy-model/⚡️rehandles/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕create-node/🌱️appends-node-3/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕create-node/🌱️appends-node-3/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕create-node/🌱️appends-node-3/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/➕create-node/🌱️appends-node-3/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏛️create-structure-classic-model/🏛️rehandles/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏛️create-structure-classic-model/🏛️rehandles/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏛️create-structure-classic-model/🏛️rehandles/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏛️create-structure-classic-model/🏛️rehandles/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏢create-building-model/🏢️rehandles/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏢create-building-model/🏢️rehandles/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏢create-building-model/🏢️rehandles/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏢create-building-model/🏢️rehandles/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏷️rename-node/🔤️relabels-the-root-node/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏷️rename-node/🔤️relabels-the-root-node/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏷️rename-node/🔤️relabels-the-root-node/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🏷️rename-node/🔤️relabels-the-root-node/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/👁️change-reference-hidden/🙈️hides/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💣delete-structure-classic-model/🏚️vacates/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💣delete-structure-classic-model/🏚️vacates/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💣delete-structure-classic-model/🏚️vacates/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💣delete-structure-classic-model/🏚️vacates/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💥delete-building-model/🏚️vacates/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💥delete-building-model/🏚️vacates/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💥delete-building-model/🏚️vacates/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/💥delete-building-model/🏚️vacates/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍move-reference/📍️moves/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍move-reference/📍️moves/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍move-reference/📍️moves/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📍move-reference/📍️moves/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📎replace-references/🔄️swaps/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📎replace-references/🔄️swaps/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📎replace-references/🔄️swaps/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📎replace-references/🔄️swaps/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📏change-reference-width/↔️widens/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📏change-reference-width/↔️widens/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📏change-reference-width/↔️widens/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📏change-reference-width/↔️widens/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-drawing/📐️appends-drawing-2/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-drawing/📐️appends-drawing-2/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-drawing/📐️appends-drawing-2/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/📐️create-drawing/📐️appends-drawing-2/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔌delete-energy-model/🔌️vacates/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔌delete-energy-model/🔌️vacates/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔌delete-energy-model/🔌️vacates/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔌delete-energy-model/🔌️vacates/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔒change-reference-locked/🔓️unlocks/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔒change-reference-locked/🔓️unlocks/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔒change-reference-locked/🔓️unlocks/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🔒change-reference-locked/🔓️unlocks/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🖇️replace-reference-media/🖼️reattaches/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-node/🚫️removes-node-2/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-node/🚫️removes-node-2/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-node/🚫️removes-node-2/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-node/🚫️removes-node-2/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-brep/🧊️inserts-topology-at-middle/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-brep/🧊️inserts-topology-at-middle/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-brep/🧊️inserts-topology-at-middle/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧊️create-brep/🧊️inserts-topology-at-middle/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧨delete-shape-model/🕳️vacates-the-shape-slot/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧨delete-shape-model/🕳️vacates-the-shape-slot/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧨delete-shape-model/🕳️vacates-the-shape-slot/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧨delete-shape-model/🕳️vacates-the-shape-slot/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱create-shape-model/🧱️rehandles/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱create-shape-model/🧱️rehandles/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱create-shape-model/🧱️rehandles/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧱create-shape-model/🧱️rehandles/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-brep/🧹️removes-middle-topology/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-brep/🧹️removes-middle-topology/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-brep/🧹️removes-middle-topology/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-brep/🧹️removes-middle-topology/📸️snapshot/⬅️before/🔣️.json").leak()),
        (std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-drawing/🚫️removes-drawing-1/🦠️mutation/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-drawing/🚫️removes-drawing-1/🦠️mutation/🔣️.json").leak(),std::fs::read_to_string(fixture_path!("../../../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-drawing/🚫️removes-drawing-1/📸️snapshot/⬅️before/🔣️.json")).expect("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🧹delete-drawing/🚫️removes-drawing-1/📸️snapshot/⬅️before/🔣️.json").leak()),
    ];
    assert_eq!(input.len(),21);
    for (input,before) in input {
        let operation:CadMutation=semio_framework_pack_json::from_json_str(input,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&operation)).unwrap(),serde_json::from_str::<serde_json::Value>(input).unwrap());
        let before:CadSnapshot=semio_framework_pack_json::from_json_str(before,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let mut operations=protocol::ColdMutation::inverse(&operation,&before).unwrap();operations.push(operation);
        for operation in operations {
        let expected=semio_s_artifact_cad_cad_mutations::standards::v1::subsets::any::io::binary::mutations::encode_op(&operation).unwrap();
        assert!(factory.operation_wire_source(&operation).is_some(),"original parent mutation requires exact borrowed installed Pack authority");
        for maximum in [1,3,7,64,256] {
            let mut cursor=store::ArtifactPreparedOperationCursor::default();let mut bytes=Vec::new();let mut complete=false;
            for _ in 0..20000 {
                let demand=cursor.next_capacity_byte_demand().unwrap();
                let grant=RetainedCloneGrant {maximum_items:1,maximum_copy_bytes:64.max(cursor.next_minimum_copy_bytes()),maximum_capacity_bytes:demand,maximum_release_bytes:0,maximum_depth:64};
                let mut output=[0;256];
                let (step,heap)=run_original_effect(grant,|effect|semio_framework_io_sqlite_snapshot_testing_backing::measure(||cursor.advance(factory.operation_wire_source(&operation).unwrap(),&mut output[..maximum],effect).unwrap())).expect("funded fixture effect");
                assert_eq!((heap.bytes,heap.released_bytes),(step.retained_capacity_bytes,step.released_bytes));assert!(step.copied_bytes<=grant.maximum_copy_bytes && step.processed_items<=1);bytes.extend_from_slice(&output[..step.written_bytes]);
                if step.complete{complete=true;break}
            }
            assert!(complete);assert_eq!(bytes,expected);
            let mut closed=false;
            for _ in 0..20000 {
                let demand=cursor.retirement_demands().unwrap();let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes,maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
                let (step,heap)=run_original_effect(grant,|effect|semio_framework_io_sqlite_snapshot_testing_backing::measure(||cursor.close(effect).unwrap())).expect("funded fixture effect");assert_eq!((heap.bytes,heap.released_bytes),(step.retained_capacity_bytes,step.released_bytes));if step.complete{closed=true;break}
            }
            assert!(closed);
            assert_eq!(semio_s_artifact_cad_cad_mutations::standards::v1::subsets::any::io::binary::mutations::decode_op(&bytes).unwrap(),operation);
        }
        }
    }
}

/// 🗺️ LAW: the editor's own JSON export of the house is read back through `spatial:in` within the copy counters of one turn; on a
/// refusal the copied bytes per consuming call site are printed, largest first.
#[semio_framework_async_macros::async_test]
async fn the_house_model_space_export_imports_and_names_its_copy_sites() {
    let export: &[u8] = include_bytes!("../../../../🧪️tests/🧫️fixtures/🏠️house-modelspace/🔣️.json");
    let media = Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Value }, payload: MediaPayload::Intrinsic { schema: "spatial.modelspace".into(), value: semio_framework_value::DslValue::Bytes(export.to_vec()) } };
    let mut app = new_app().await;
    let before = pane_model(&app, CadPaneId::Shape).await.elements.len();
    let outcome = import_media(&mut app.0, "spatial:in", media, &meta(semio_os_kernel::LOCAL_ACTOR_ID), app.1.cx()).await;
    println!("copied bytes by call site:\n{}", semio_framework_job::StepLedger::retained_byte_sites_text());
    outcome.expect("the house model space imports");
    settle(&mut app).await;
    assert!(pane_model(&app, CadPaneId::Shape).await.elements.len() >= before);
    close(&mut app);
}
