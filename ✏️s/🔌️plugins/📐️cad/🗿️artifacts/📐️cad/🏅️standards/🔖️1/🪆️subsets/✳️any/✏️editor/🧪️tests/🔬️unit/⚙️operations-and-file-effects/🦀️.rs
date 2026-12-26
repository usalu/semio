//! ⚙️ Operation tests of the CAD editor unit tests: the composed panes, object operations, the derived transformations and the file effects. See [`super`].

use super::*;

#[test]
fn typed_model_genesis_matches_canonical_pack_for_declared_children() {
    use pack::snapshot::ArtifactPack;
    let cases: serde_json::Value = serde_json::from_str(include_str!("🌱️genesis-model.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let scene = if case["source"] == "bundled" { semio_s_artifact_cad_cad_inferences::forest_play_scene() } else { default_document() };
        let pane = CadPaneId::Shape;
        let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, pane).unwrap();
        let id = if case["declared"].as_bool().unwrap() { child.child_id.as_str() } else { "undeclared-child" };
        let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
        let typed = semio_s_artifact_cad_cad_play::cad_genesis_model(&scene, slot, id);
        let bytes = semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&scene, slot, id);
        assert_eq!(typed.is_some(), case["declared"].as_bool().unwrap());
        assert_eq!(typed.as_ref().map(|model| model.encode_pack()), bytes);
        if let Some(model) = typed {
            let decoded = <semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot as ArtifactPack>::decode_pack(bytes.as_ref().unwrap()).unwrap();
            let original: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&model)).unwrap();
            let roundtrip: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&decoded)).unwrap();
            assert_eq!(original, roundtrip);
            assert_eq!(!model.elements.is_empty(), case["nonempty"].as_bool().unwrap());
        }
    }
}

#[test]
fn original_model_genesis_export_seals_exact_declared_pane_and_source() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_os_kernel::os_store::serialization::OriginalSnapshotPackExport as Export;
    let cases: serde_json::Value = serde_json::from_str(include_str!("🌱️genesis-model.json")).unwrap();
    for case in cases.as_array().unwrap().iter().filter(|case| case["declared"] == true) {
        let scene = if case["source"] == "bundled" { semio_s_artifact_cad_cad_inferences::forest_play_scene() } else { default_document() };
        let pane = CadPaneId::Shape;
        let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, pane).unwrap();
        let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
        let expected = semio_s_artifact_cad_cad_play::cad_genesis_model(&scene, slot, &child.child_id).unwrap();
        let mut prepared = Box::new(semio_s_artifact_cad_cad_play::CadPreparedModelGenesis::prepare(&scene, slot, &child.child_id).unwrap());
        assert!(semio_s_artifact_cad_cad_play::CadPreparedModelGenesis::prepare(&scene, slot, "undeclared-child").is_none());
        let mut wrong_dialect = scene.clone();
        semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_mut(&mut wrong_dialect, pane).as_mut().unwrap().target.dialect.subset = "drawing".into();
        assert!(semio_s_artifact_cad_cad_play::CadPreparedModelGenesis::prepare(&wrong_dialect, slot, &child.child_id).is_none());
        let reference = semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&scene, slot, &child.child_id).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 4_000_000, ..OriginalWorkFixture::stock() };
        let mut caller = OriginalWorkFixture::with_source(semio_plugin::__job::OperationId(991), semio_plugin::__job::Generation(17), stock, || Some(1), u64::MAX, 8_000_000);
        let mut decoder_ready = false;
        for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
            decoder_ready = caller.turn(stock, |cx| {
                let mut scope = None;
                if !cx.with_native_receiving(&mut scope, |_, _| Ok(()))? { return Ok(false); }
                let scope = scope.expect("original decoder scope"); assert!(scope.source_refusal.is_none() && scope.call.is_ok());
                cx.settle_receiving_scope()?; Ok(cx.native_receiving_identity().is_some())
            }).unwrap();
            if decoder_ready { break; }
        }
        assert!(decoder_ready);
        let grant = RetainedCloneGrant { maximum_items: 1, ..stock };
        let mut export = None;
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..grant };
        assert!(semio_s_artifact_cad_cad_play::CadPreparedModelGenesis::admission_demands().capacity_bytes > 0);
        assert!(!caller.turn(denied, |cx| prepared.admit(17, reference.len(), cx, &mut export)).unwrap());
        assert!(export.is_none());
        assert!(caller.turn(grant, |cx| prepared.admit(17, reference.len(), cx, &mut export)).unwrap());
        for _ in 0..2_000_000 {
            let exporter = export.as_mut().unwrap(); if exporter.ready() { break; }
            caller.turn(grant, |cx| prepared.advance(exporter, 17, cx)).unwrap();
        }
        let exporter = export.as_mut().unwrap(); assert!(exporter.ready());
        let mut output = None;
        assert!(!caller.turn(grant, |cx| prepared.take_encoded(exporter, 17, &mut output, cx)).unwrap());
        assert!(caller.turn(grant, |cx| prepared.take_encoded(exporter, 17, &mut output, cx)).unwrap());
        assert!(exporter.terminal_is_empty());
        let output = output.unwrap(); assert!(caller.turn(grant, |cx| Ok(output.matches_source(cx))).unwrap());
        let mut foreign = OriginalWorkFixture::with_source(semio_plugin::__job::OperationId(991), semio_plugin::__job::Generation(18), stock, || Some(1), u64::MAX, 8_000_000);
        assert!(!foreign.turn(grant, |cx| Ok(output.matches_source(cx))).unwrap()); foreign.finish();
        let genesis = output.genesis();
        let semio_os_kernel::os_vcs::io::binary::genesis::ArtifactGenesisPack::Paged(bytes) = genesis.pack() else { panic!("genesis Pack lost its page owner") };
        assert_eq!(bytes.to_vec_owner(), reference); assert_eq!(genesis.facts().snapshot(), &expected);
        caller.retire_owned(output, grant);
        caller.retire_owned(*prepared, grant);
        caller.turn(grant, |cx| { let demand = Export::boxed_release_demands(); semio_plugin::__job::close_original_retained_step(cx, demand, |_| { drop(export.take()); RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })) } })?; Ok(()) }).unwrap();
        assert!(export.is_none()); caller.finish();
    }
}

#[test]
fn cancelled_model_genesis_export_returns_its_original_native_cursor_and_pages() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_os_kernel::os_store::serialization::OriginalSnapshotPackExport as Export;
    let scene = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    let pane = CadPaneId::Shape;
    let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, pane).unwrap();
    let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
    let reference = semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&scene, slot, &child.child_id).unwrap();
    let prepared = Box::new(semio_s_artifact_cad_cad_play::CadPreparedModelGenesis::prepare(&scene, slot, &child.child_id).unwrap());
    let stock = RetainedCloneGrant { maximum_items: 4_000_000, ..OriginalWorkFixture::stock() };
    let grant = RetainedCloneGrant { maximum_items: 1, ..stock };
    let mut caller = OriginalWorkFixture::with_source(semio_plugin::__job::OperationId(994), semio_plugin::__job::Generation(17), stock, || Some(1), u64::MAX, 8_000_000);
    let mut identity = None;
    for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
        identity = caller.turn(stock, |cx| {
            let mut scope = None;
            if !cx.with_native_receiving(&mut scope, |_, _| Ok(()))? { return Ok(None); }
            let scope = scope.expect("original decoder scope"); assert!(scope.source_refusal.is_none() && scope.call.is_ok());
            cx.settle_receiving_scope()?; Ok(cx.native_receiving_identity())
        }).unwrap();
        if identity.is_some() { break; }
    }
    let identity = identity.expect("the original decoder is ready");
    let mut export = None;
    assert!(caller.turn(grant, |cx| { assert_eq!(cx.native_receiving_identity(), Some(identity)); prepared.admit(17, reference.len(), cx, &mut export) }).unwrap());
    let mut retained_cursor_or_page = false;
    for _ in 0..2_000_000 {
        let exporter = export.as_mut().unwrap();
        assert!(!exporter.ready(), "the cancellation frontier must precede export completion");
        let demand = exporter.advance_demands().unwrap();
        let allocated = caller.turn(grant, |cx| {
            assert_eq!(cx.native_receiving_identity(), Some(identity));
            let before = cx.retained_progress().retained_capacity_bytes;
            prepared.advance(exporter, 17, cx)?;
            Ok(cx.retained_progress().retained_capacity_bytes - before)
        }).unwrap();
        if demand.capacity_bytes > 0 && allocated > 0 { retained_cursor_or_page = true; break; }
    }
    assert!(retained_cursor_or_page && !export.as_ref().unwrap().ready() && !export.as_ref().unwrap().terminal_is_empty());
    caller.cancel().cancel_now();
    assert!(!caller.turn(grant, |cx| { assert!(cx.is_cancelled()); assert_eq!(cx.native_receiving_identity(), Some(identity)); prepared.advance(export.as_mut().unwrap(), 17, cx) }).unwrap());
    for _ in 0..2_000_000 {
        if export.as_ref().unwrap().terminal_is_empty() { break; }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| { assert_eq!(cx.native_receiving_identity(), Some(identity)); export.as_mut().unwrap().close(cx) })).unwrap();
    }
    assert!(export.as_ref().unwrap().terminal_is_empty());
    caller.turn(grant, |cx| cx.with_original_retirement(|cx| { assert_eq!(cx.native_receiving_identity(), Some(identity)); let demand = Export::boxed_release_demands(); semio_plugin::__job::close_original_retained_step(cx, demand, |_| { drop(export.take()); RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })) } })?; Ok(()) })).unwrap();
    assert!(export.is_none());
    caller.retire_owned(*prepared, grant);
    caller.finish();
}


#[semio_framework_async_macros::async_test]
async fn original_model_member_admission_seals_envelope_and_moves_once() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_os_kernel::os_store::{self, serialization::{ArtifactStoreSnapshot, OriginalSnapshotPackExport as Export}};
    use os_store::owned_schema_decode::{OwnedSchemaDecodeCredits, OwnedSchemaDecodePage, OwnedSchemaDecodePages, OWNED_SCHEMA_DECODE_PAGE_BYTES};
    use os_store::member_open::{MemberGenesisSourceAdmission, MemberOpenRequest, MemberOpenSourceAdmission};
    for variant in ["exact", "pack", "owner"] {
        let scene = default_document();
        let pane = CadPaneId::Shape;
        let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, pane).unwrap();
        let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
        let mut snapshot = Some(semio_s_artifact_cad_cad_play::cad_genesis_model(&scene, slot, &child.child_id).unwrap());
        let expected = snapshot.as_ref().unwrap().clone();
        let reference = semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&scene, slot, &child.child_id).unwrap();
        let stock = RetainedCloneGrant { maximum_items: 4_000_000, ..OriginalWorkFixture::stock() };
        let mut caller = OriginalWorkFixture::with_source(semio_plugin::__job::OperationId(991), semio_plugin::__job::Generation(17), stock, || Some(1), u64::MAX, 8_000_000);
        let mut decoder_ready = false;
        for _ in 0..semio_plugin::artifact_app_laws::OriginalFixtureCaller::maximum_turns() {
            decoder_ready = caller.turn(stock, |cx| {
                let mut scope = None;
                if !cx.with_native_receiving(&mut scope, |_, _| Ok(()))? { return Ok(false); }
                let scope = scope.expect("original decoder scope"); assert!(scope.source_refusal.is_none() && scope.call.is_ok());
                cx.settle_receiving_scope()?; Ok(cx.native_receiving_identity().is_some())
            }).unwrap();
            if decoder_ready { break; }
        }
        assert!(decoder_ready);
        let grant = RetainedCloneGrant { maximum_items: 1, ..stock };
        let mut export = None;
        assert!(caller.turn(grant, |cx| Export::admit(snapshot.as_ref().unwrap().native_pack_source().unwrap(), 17, reference.len(), cx, &mut export)).unwrap());
        for _ in 0..2_000_000 {
            let exporter = export.as_mut().unwrap(); if exporter.ready() { break; }
            caller.turn(grant, |cx| exporter.advance(snapshot.as_ref().unwrap().native_pack_source().unwrap(), 17, cx)).unwrap();
        }
        let exporter = export.as_mut().unwrap(); assert!(exporter.ready());
        let mut output = None;
        assert!(!caller.turn(grant, |cx| exporter.take_encoded_genesis(&mut snapshot, 17, &mut output, cx)).unwrap());
        assert!(caller.turn(grant, |cx| exporter.take_encoded_genesis(&mut snapshot, 17, &mut output, cx)).unwrap());
        assert!(snapshot.is_none() && exporter.terminal_is_empty());
        let genesis = output.take().unwrap();
        let expected_ref = child.target.clone();
        let mut parent_ref = expected_ref.clone(); parent_ref.artifact_id = "cad-parent".into();
        let owner = os_store::OwnerRef { parent: parent_ref, slot: slot.to_string(), child_id: child.child_id.clone() };
        let mut envelope_pack = reference.clone();
        if variant == "pack" { envelope_pack[0] ^= 1; }
        let schema = <semio_s_artifact_stdio_semio::SemioMembers as store::MemberFactory>::OPEN_DECLARATIONS.iter().find(|row| row.kind == expected_ref.dialect.artifact_kind && row.standard == expected_ref.dialect.standard && row.subset == expected_ref.dialect.subset).unwrap().schema;
        assert_eq!(schema, semio_s_artifact_stdio_semio::LOCAL_MODEL_MEMBER_SCHEMA);
        let bytes = os_store::text_format::genesis_member_envelope_pack(schema, &expected_ref, &owner, &envelope_pack).await.unwrap();
        let mut pages = OwnedSchemaDecodePages::try_with_credits(OwnedSchemaDecodeCredits { maximum_pages: bytes.len().max(1).div_ceil(OWNED_SCHEMA_DECODE_PAGE_BYTES), maximum_bytes: bytes.len().max(1) }).unwrap();
        for chunk in bytes.chunks(OWNED_SCHEMA_DECODE_PAGE_BYTES) { pages.admit_page(OwnedSchemaDecodePage::try_from_slice(chunk).unwrap()).unwrap(); }
        pages.seal().unwrap();
        let mut request_owner = owner;
        if variant == "owner" { request_owner.slot.push_str("-other"); }
        let request = MemberOpenRequest::new(semio_plugin::__job::OperationId(991), semio_plugin::__job::Generation(17), u64::MAX, expected_ref, Some(request_owner), pages, semio_os_kernel::ActorId("actor:cad-genesis-law".into())).admit(1).unwrap_or_else(|_| panic!("sealed member request"));
        let mut admission = MemberGenesisSourceAdmission::new(request, schema, genesis);
        let mut accepted = false; let mut refused = false;
        for _ in 0..2_000_000 {
            match caller.turn(stock, |cx| admission.admit_source(cx.original_source_parent()?, cx)) {
                Ok(true) => { accepted = true; break; }, Ok(false) => {}, Err(error) => { assert!(format!("{error:?}").contains("local member request differs from its canonical typed genesis envelope")); refused = true; break; }
            }
        }
        assert_eq!((accepted, refused), (variant == "exact", variant != "exact"));
        if refused { assert!(caller.turn(stock, |cx| admission.take(cx)).is_err()); }
        if accepted {
            let (request, loan, genesis) = caller.turn(stock, |cx| admission.take(cx)).unwrap();
            assert_eq!(genesis.facts().snapshot(), &expected);
            assert!(caller.turn(stock, |cx| admission.take(cx)).is_err());
            let mut returned = MemberOpenSourceAdmission::new(request); *returned.source_loan = Some(loan);
            for _ in 0..2_000_000 { if returned.terminal_is_empty() { break; } caller.turn(stock, |cx| { returned.close_step(cx.original_source_parent()?, cx)?; Ok(()) }).unwrap(); }
            assert!(returned.terminal_is_empty()); caller.retire_owned(genesis, grant);
        }
        for _ in 0..2_000_000 { if admission.terminal_is_empty() { break; } caller.turn(stock, |cx| admission.close_step(cx.original_source_parent()?, cx)).unwrap(); }
        assert!(admission.terminal_is_empty());
        caller.turn(grant, |cx| { let demand = Export::boxed_release_demands(); semio_plugin::__job::close_original_retained_step(cx, demand, |_| { drop(export.take()); RetainedWorkOutcome { work: 1, result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: demand.release_bytes, ..Default::default() })) } })?; Ok(()) }).unwrap();
        caller.finish();
    }
}

#[test]
fn cad_model_element_heap_quotes_match_native_allocations() {
    use semio_s_artifact_cad_cad_model::geometry::{CadObjectName, CadPrimitiveSlot, model_element_allocation_bytes, model_element_from_cad_object};
    let mut object = make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape);
    object.mesh_url = Some("mesh:fixture".into()); object.extent = Some([1.0, 2.0, 3.0]); object.solid_handle = Some("solid:fixture".into());
    object.primitives.push(CadPrimitiveSlot { slot: "solid".into(), primitive_id: "primitive:fixture".into(), kind: "brep".into() });
    for label in [CadObjectName::Literal { text: "Fixture".into() }, CadObjectName::Interaction { interaction_id: "fixture-action".into(), ordinal: 7, part: Some(2) }, CadObjectName::Typology { ordinal: None }, CadObjectName::Typology { ordinal: Some(4) }] {
        object.label = label;
        let quote = model_element_allocation_bytes(&object).unwrap();
        let (element, observed) = semio_framework_trace::observe_heap_allocations_on_this_thread(|| model_element_from_cad_object(&object));
        assert_eq!(observed.requested_bytes, quote);
        assert_eq!(observed.released_bytes, 0);
        drop(element);
    }
}

#[test]
fn cad_model_genesis_assembly_resumes_after_denied_funding() {
    use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_s_artifact_cad_cad_play::{cad_warmed_model_genesis_objects, CadLocalModelGenesisProducer, CadModelGenesisAssembly};
    use semio_os_kernel::os_store::member_open::LocalMemberGenesisProducer;
    for scene in [default_document(), semio_s_artifact_cad_cad_inferences::forest_play_scene()] {
        let pane = CadPaneId::Shape;
        let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, pane).unwrap();
        let slot = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane);
        let _ = semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&scene, slot, &child.child_id).unwrap();
        let objects = cad_warmed_model_genesis_objects(&scene, slot, &child.child_id).unwrap();
        let expected = semio_s_artifact_cad_cad_play::cad_genesis_model(&scene, slot, &child.child_id).unwrap();
        let mut caller = OriginalWorkFixture::new(); let stock = OriginalWorkFixture::stock();
        let mut cancelled = CadModelGenesisAssembly::new(&objects);
        for _ in 0..(1 + usize::from(!objects.is_empty())) {
            caller.turn(stock, |cx| { let (result, performed) = cx.with_original_effect(stock, |_, effect| cancelled.step(&objects, effect))?.unwrap(); let progress = result?; cx.consume_fuel(u64::try_from(performed).unwrap()); cx.consume_retained(progress)?; Ok(()) }).unwrap();
        }
        caller.retire_owned(cancelled, stock);
        let object_count = objects.len();
        let mut producer = CadLocalModelGenesisProducer::new(objects);
        let denied = RetainedCloneGrant { maximum_capacity_bytes: 0, ..stock };
        let progress = caller.turn(stock, |cx| Ok(cx.with_original_effect(denied, |_, effect| producer.advance(effect))?.unwrap().0?)).unwrap();
        assert_eq!(progress, RetainedCloneProgress::default()); assert!(!producer.ready());
        for _ in 0..object_count + 1 {
            let demand = producer.next_demand().unwrap();
            assert!(demand.capacity_bytes > 0);
            let short = RetainedCloneGrant { maximum_capacity_bytes: demand.capacity_bytes - 1, ..stock };
            let refused = caller.turn(stock, |cx| Ok(cx.with_original_effect(short, |_, effect| producer.advance(effect))?.unwrap().0?)).unwrap();
            assert_eq!(refused, RetainedCloneProgress::default()); assert_eq!(producer.next_demand(), Ok(demand));
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let progress = caller.turn(stock, |cx| { let ((result, observed), performed) = cx.with_original_effect(grant, |_, effect| semio_framework_trace::observe_heap_allocations_on_this_thread(|| producer.advance(effect)))?.unwrap(); assert_eq!(observed.requested_bytes, demand.capacity_bytes); assert_eq!(observed.released_bytes, 0); let progress = result?; cx.consume_fuel(u64::try_from(performed).unwrap()); cx.consume_retained(progress)?; Ok(progress) }).unwrap();
            assert_eq!(progress.retained_capacity_bytes, demand.capacity_bytes); assert!(progress.fits(grant));
        }
        assert!(producer.ready());
        let (model, receipt) = caller.turn(stock, |cx| { let (result, performed) = cx.with_original_effect(stock, |_, effect| producer.take(effect))?.unwrap(); let (model, receipt) = result?.unwrap(); cx.consume_fuel(u64::try_from(performed).unwrap()); cx.consume_retained(receipt)?; Ok((model, receipt)) }).unwrap();
        assert_eq!(receipt.copied_items, 1); assert_eq!(&model, &expected);
        caller.retire_owned(model, stock); caller.retire_owned(producer, stock); caller.finish();
    }
}

//#region 🔖️Operations
/// 🈳️ A new document composes every pane from its first render: `default_document()` names the four EMPTY model children,
/// each derives an empty genesis pack, and `addObject` refuses by name only where no model child is composed at all.
#[semio_framework_async_macros::async_test]
async fn a_new_document_composes_four_empty_panes_and_add_object_needs_a_composed_pane() {
    let scene = default_document();
    for pane in CadPaneId::all() {
        let child = semio_s_artifact_cad_cad_model::snapshot::cad_pane_model(&scene, pane).unwrap_or_else(|| panic!("{pane:?} pane composes its empty model child"));
        assert_eq!(child.child_id, semio_s_artifact_cad_cad_model::snapshot::cad_empty_pane_child(pane).child_id);
        let pack = semio_s_artifact_cad_cad_play::cad_genesis_child_pack(&scene, semio_s_artifact_cad_cad_model::snapshot::cad_pane_model_slot(pane), &child.child_id).unwrap_or_else(|| panic!("{pane:?} pane derives its genesis pack"));
        let model = <semio_s_artifact_stdio_semio_model::schema::snapshot::SemioModelSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("genesis pack decodes");
        assert!(model.elements.is_empty(), "{pane:?} pane is born empty");
    }
    let fault = drive_result(&CadPlayApp::default(), &empty_cad_snapshot(), "addObject", Some(json!({ "typology": "building.building.column" })), &CadConfig::default()).err().expect("a pane without a model child refuses addObject");
    assert_eq!(fault.code.0, "cad.object.pane-uncomposed");
}

/// 🧱️ `addObject` lands ONE `insert-element` on the addressed pane's model child and never touches the parent document
/// (design §20.15).
#[semio_framework_async_macros::async_test]
async fn add_object_through_wrapper_grows_the_composed_pane() {
    let mut app = new_app().await;
    let before = app.snapshot().expect("snapshot");
    let objects_before = pane_objects(&app, CadPaneId::Shape).await;
    dispatch_original_fixture_command(&mut app.0, &CadCommand::AddObject(add_object::AddObject { typology: Some("building.building.column".into()) }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("add object dispatch");
    settle(&mut app).await;
    assert_eq!(app.snapshot().expect("snapshot"), before, "addObject never moves the parent document");
    let objects = pane_objects(&app, CadPaneId::Shape).await;
    assert_eq!(objects.len(), objects_before.len() + 1, "the shape pane's model child holds one more element");
    assert_eq!(objects.last().map(|object| object.typology.as_str()), Some("building.building.column"));
    close(&mut app);
}

/// ➕️ The palette runs `addObject` without arguments: the default typology lands ONE box on the shape pane and the dispatch never ends in a worker-continuation fault.
#[semio_framework_async_macros::async_test]
async fn add_object_from_the_palette_without_arguments_adds_the_default_box() {
    let mut app = new_app().await;
    let objects_before = pane_objects(&app, CadPaneId::Shape).await;
    dispatch_original_fixture_command(&mut app.0, &CadCommand::AddObject(add_object::AddObject { typology: None }), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("argument-less add object dispatch");
    settle(&mut app).await;
    let objects = pane_objects(&app, CadPaneId::Shape).await;
    assert_eq!(objects.len(), objects_before.len() + 1, "the shape pane's model child holds one more element");
    assert_eq!(objects.last().map(|object| object.typology.as_str()), Some("spatial.shape.primitive.box"));
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn derive_transformation_populates_energy_pane() {
    let object = make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape);
    let mut kernel = cad_brep_kernel();
    let derived = run_derive_from_geometry(&mut kernel, &[object], "energy");
    assert!(!derived.is_empty());
    assert!(derived.iter().any(|object| object.typology.starts_with("energy.energy.")));
}

#[semio_framework_async_macros::async_test]
async fn forest_transformation_uses_live_shape_pane() {
    let live_box = make_object_for_typology("spatial.shape.primitive.box", 0, CadPaneId::Shape);
    let mut kernel = cad_brep_kernel();
    let box_derived = run_derive_from_geometry(&mut kernel, &[live_box], "energy");
    assert!(!box_derived.is_empty(), "a live box must derive at least a hull");

    let live_wall = make_object_for_typology("building.building.wall", 0, CadPaneId::Shape);
    let mut kernel = cad_brep_kernel();
    let wall_derived = run_derive_from_geometry(&mut kernel, &[live_wall], "energy");
    assert!(!wall_derived.is_empty(), "a live wall panel must derive at least a hull");

    fn derived_typologies(objects: &[semio_s_artifact_cad_cad_model::geometry::CadObject]) -> Vec<String> {
        let mut rows: Vec<String> = objects.iter().map(|object| object.typology.clone()).collect();
        rows.sort();
        rows
    }
    fn derived_faces(objects: &[semio_s_artifact_cad_cad_model::geometry::CadObject]) -> Vec<String> {
        let mut rows: Vec<String> = objects.iter().map(|object| format!("{} @ [{:.3}, {:.3}, {:.3}]", object.typology, object.origin[0], object.origin[1], object.origin[2])).collect();
        rows.sort();
        rows
    }
    let box_typologies = derived_typologies(&box_derived);
    let wall_typologies = derived_typologies(&wall_derived);
    assert_eq!(
        wall_typologies, box_typologies,
        "classification reads face normals only, so a wall panel and a cube must carry the same typology multiset:\n  box:  {box_typologies:?}\n  wall: {wall_typologies:?}"
    );
    let box_faces = derived_faces(&box_derived);
    let wall_faces = derived_faces(&wall_derived);
    assert_ne!(
        wall_faces, box_faces,
        "a thin wall panel and a cube must place their classified faces differently, proving the derive tracks the LIVE input's real shape, not a memoized result:\n  box:  {box_faces:?}\n  wall: {wall_faces:?}"
    );
}

/// 📤️ LAW: "Export Selected" downloads the selected objects of the addressed pane and nothing else; with nothing selected it
/// is refused by a declared notice and downloads nothing.
#[semio_framework_async_macros::async_test]
async fn save_selected_emits_download_effect() {
    let scene = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    let selected = semio_s_artifact_cad_cad_editor::forest_working_scene().objects.first().expect("the shape pane holds objects").id.clone();
    let download = |ids: Vec<String>| {
        let emit = drive_selected_in_window(&scene, "saveSelected", "cad-shape-secondary", shape::WINDOW_KIND_ID, ids).expect("addressed CAD window export");
        assert!(emit.artifact_mutations.is_empty(), "export must not mutate the document");
        match emit.effects.as_slice() {
            [Effect::DownloadMediaExport { filename, data, .. }] => {
                assert_eq!(filename, "cad.selected.spatial.json");
                assert!(!data.contains("activeModelDefinitionId"));
                data.clone()
            }
            other => panic!("expected one DownloadMediaExport, got {other:?}"),
        }
    };
    let data = download(vec![selected.clone()]);
    assert!(data.contains("spatial.shape") && data.contains(&selected), "{data}");
    let refused = drive_selected_in_window(&scene, "saveSelected", "cad-shape-secondary", shape::WINDOW_KIND_ID, Vec::new()).err().expect("nothing selected is refused");
    assert_eq!(refused.code.0, "cad.export.empty-selection");
    assert!(<CadPlayApp as ArtifactEditor>::fault_notices().iter().any(|(code, _)| *code == refused.code.0), "the refusal has its notice");
}

/// 📤️ Every format the shared export table holds is offered by `saveCurrent` in the table's order with its own labels, and the command downloads the pane's real solids under that format's extension and media type, binary formats as base64 and text formats as text.
#[semio_framework_async_macros::async_test]
async fn save_current_offers_and_downloads_every_shared_export_format() {
    use semio_s_artifact_cad_cad_model::snapshot::{cad_export_formats, CadExportFidelity};
    let definition = create_cad_app();
    let action = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|action| action.id == "saveCurrent").expect("saveCurrent is offered");
    let semio_framework::ArgSchema::String { options, .. } = &action.args.iter().find(|arg| arg.id == "format").expect("format argument").schema else { panic!("the format argument is a choice") };
    let offered: Vec<&str> = options.iter().map(|option| option.value.as_str()).collect();
    assert_eq!(offered, cad_export_formats().map(|format| format.id).collect::<Vec<_>>());
    assert!(offered.contains(&"gltf") && offered.contains(&"dwg"));
    let app = CadPlayApp::default();
    let scene = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    let config = CadConfig::default();
    for format in cad_export_formats() {
        let emit = drive_in_window(&app, &scene, "saveCurrent", Some(json!({ "format": format.id })), &config, "building-right", building::WINDOW_KIND_ID).unwrap_or_else(|fault| panic!("{}: {fault:?}", format.id));
        assert!(emit.artifact_mutations.is_empty(), "export must not mutate the document");
        if format.export == Some(CadExportFidelity::Drawing) {
            let [Effect::IconRenderExport { items }, notices @ ..] = emit.effects.as_slice() else { panic!("{}: expected a host drawing first", format.id) };
            assert!(items.len() == 1 && items[0].filename.ends_with(".svg") && !notices.is_empty(), "{}", format.id);
            continue;
        }
        let [Effect::DownloadMediaExport { filename, mime_type, data, encoding }, notices @ ..] = emit.effects.as_slice() else { panic!("{}: expected a download effect first", format.id) };
        assert_eq!(notices.is_empty(), format.export == Some(CadExportFidelity::Exact), "{}: a lossy file is announced", format.id);
        assert!(notices.iter().all(|notice| matches!(notice, Effect::Notify { .. })), "{}", format.id);
        assert!(filename.ends_with(&format!(".{}", format.extensions[0])), "{filename}");
        assert_eq!(mime_type, format.mime_type);
        assert!(!data.is_empty(), "{}", format.id);
        assert_eq!(encoding.as_deref(), format.binary.then_some("base64"), "{}: binary formats travel as base64, text formats as text", format.id);
        if format.binary {
            assert!(!base64_codec::base64_standard_decode(data).expect("base64 payload").is_empty());
        }
        if format.id == "json" {
            let document: serde_json::Value = serde_json::from_str(data).expect("serde_json reads the model-space export");
            assert_eq!(document["schema"].as_str(), Some("spatial.modelspace"));
            assert!(document["models"].as_array().is_some_and(|models| models.len() > 1), "every pane's model: the JSON export is the whole document");
        }
    }
    let default_format = drive_in_window(&app, &scene, "saveCurrent", None, &config, "building-right", building::WINDOW_KIND_ID).expect("no format means the first offered format");
    assert!(matches!(default_format.effects.as_slice(), [Effect::DownloadMediaExport { filename, .. }] if filename.ends_with(&format!(".{}", cad_export_formats().next().unwrap().extensions[0]))));
}

/// 🚫️ A format the table does not hold is a typed refusal that names it and has a registered English and German notice, never a silent STEP export.
#[semio_framework_async_macros::async_test]
async fn save_current_refuses_an_unknown_format_with_a_localized_notice() {
    let app = CadPlayApp::default();
    let scene = semio_s_artifact_cad_cad_inferences::forest_play_scene();
    let config = CadConfig::default();
    for unknown in ["iges", "STEP", "glb2"] {
        let fault = drive_in_window(&app, &scene, "saveCurrent", Some(json!({ "format": unknown })), &config, "building-right", building::WINDOW_KIND_ID).err().unwrap_or_else(|| panic!("{unknown:?}: expected a refusal"));
        assert_eq!(fault.code.0, "cad.export.unknown-format");
        assert_eq!(fault.param("format"), Some(unknown));
    }
    assert!(<CadPlayApp as ArtifactEditor>::fault_notices().iter().any(|(code, _)| *code == "cad.export.unknown-format"));
}

#[semio_framework_async_macros::async_test]
async fn load_raw_request_issues_the_paged_picker_and_no_command_ever_carries_a_file() {
    use semio_framework::kernel::Effect;
    use semio_plugin::original_media::issue::{decode_picker_effect, pending_picker_effect};
    let mut app = new_app().await;
    dispatch_original_fixture_command(&mut app.0, &CadCommand::LoadRawRequest(load_raw_request::LoadRawRequest {}), &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("the picker command dispatches");
    let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation_within(&mut app.0, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), 256).await;
    let effect: &Effect = &*semio_plugin::PluginApp::original_picker_effect(&mut app.0).expect("loadRawRequest requests the chooser and holds it for the host's picker approval");
    let Effect::RequestFileOpen { accept, read_as, max_file_bytes, multiple, args, .. } = effect else { unreachable!() };
    assert_eq!(accept, &semio_s_artifact_cad_cad_io::import_admission::cad_import_accept());
    assert_eq!(*read_as, None, "no data URL: the file is never read into a string");
    assert_eq!(max_file_bytes.map(|bytes| bytes as usize), Some(semio_s_artifact_cad_cad_io::import_admission::CAD_IMPORT_MAXIMUM_BYTES), "the chooser refuses what admission would refuse");
    assert!(!multiple);
    assert!(args.is_some() && pending_picker_effect(effect), "the chooser carries the paged original-media intent");
    let issue = decode_picker_effect(effect).expect("the intent decodes");
    assert_eq!((issue.loan().instance_id, issue.loan().document_id.is_empty()), (TEST_INSTANCE, false), "the intent is bound to the live instance and document it was issued for");
    semio_plugin::PluginApp::discard_original_picker_effect(&mut app.0);
    settle(&mut app).await;
    close(&mut app);
}
//#endregion 🔖️Operations
