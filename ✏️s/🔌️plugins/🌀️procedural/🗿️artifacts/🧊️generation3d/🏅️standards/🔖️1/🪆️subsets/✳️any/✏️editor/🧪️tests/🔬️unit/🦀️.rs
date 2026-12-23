use semio_s_artifact_procedural_3d_editor::*;
use semio_framework_job::InteractiveJobCloseStep;
use semio_framework_value::{RetainedCloneGrant, RetainedWorkOutcome, RetainedWorkPoll};
use semio_framework_value::retained_clone::{RetainedCloneProgress, RetainedCloneStep};
use semio_os_flow::FlowEvalSession;
use semio_plugin::retained_command::{ArtifactCommandSnapshotRead, ArtifactCommandInputs, ArtifactCommandWork, ArtifactCommandWorkStep};
use semio_plugin::{ArtifactEditor, ArtifactToolPublicationLane, Effect, Emit, Fault, HierarchyProvider};
use semio_s_artifact_procedural_3d_add_widget as add_widget;
use semio_s_artifact_procedural_3d_delete_selection as delete_selection;
use semio_s_artifact_procedural_3d_editor_commands::{add_generation, cycle_lod_mode, cycle_show_mode, edit_mesh_selection, import_document_request, knife_mesh_selection, node_graph_viewport, patch_flow_widgets, remove_generation, remove_widget, rename_generation, reorganize, select_generation, set_active_example, set_camera, set_lod_mode, set_show_mode, set_sun_azimuth, set_sun_elevation, set_sun_intensity, toggle_sun, translate_selection, update_generation_values};
use semio_s_artifact_procedural_3d_editor_config::{Generation3dConfig, Generation3dConfigMutation};
use semio_s_artifact_procedural_3d_editor_selection as selection;
use semio_s_artifact_procedural_3d_export_document as export_document;
use semio_s_artifact_procedural_3d_flow_eval_tick as flow_eval_tick;
use semio_s_artifact_procedural_3d_import_document as import_document;
use semio_s_artifact_procedural_3d_import_document::GENERATION3D_ARTIFACT_STORE_MAXIMUM_BYTES;
use semio_s_artifact_procedural_3d_mode_edit::windows::preview as edit_preview;
use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshot;
use semio_s_artifact_procedural_3d_model::GENERATION_3D_SCHEMA;
use semio_s_artifact_procedural_3d_mutations::Generation3dMutation;
use semio_s_artifact_procedural_3d_navigate_graph::{activate_selection, select_downstream_node, select_next_node, select_previous_node, select_upstream_node};
use semio_s_artifact_procedural_3d_node_graph_edit as node_graph_edit;
use semio_s_artifact_procedural_3d_rotate_selection as rotate_selection;
use semio_s_artifact_procedural_3d_scale_selection as scale_selection;
use semio_s_artifact_procedural_3d_set_contributions as set_contributions;
use semio_s_artifact_procedural_3d_set_widget_input as set_widget_input;
use semio_s_artifact_procedural_generation3d::manifest::create_generation3d_app;
use crate::app_fixture::{self as context, app_with_registry};
use semio_framework_artifact_flow_flow::Widget;
use semio_plugin::{EditorApp, PluginApp};

/// 🪙️ Runs one closure inside one original effect funded by a fresh generous fixture wallet.
fn cold<R>(run: impl FnOnce(&mut semio_framework_value::RetainedAllocationEffect<'_>) -> R) -> R {
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 28, maximum_capacity_bytes: 1 << 28, maximum_release_bytes: 1 << 28, maximum_depth: 4_096 };
    semio_framework_value::AuthoringWallet::new(grant, 1 << 20).run_invoked(grant, 1 << 16, run).expect("the fixture wallet funds its own grant").expect("the fixture work quote is admitted").output
}

/// 🧹️ One close turn under an empty grant makes no progress and stays pending; then the work retires under its exact quoted grants.
fn close_after_an_empty_grant_pends(work: &mut Generation3dDocumentIoWork, label: &str) {
    work.begin_close();
    let mut sequence = 0;
    let mut receipt = RetainedCloneProgress::default();
    let empty = RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
    let mut cx = semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1, u64::MAX, empty), semio_framework_job::root_cancel_token(), semio_framework_job::default_now_us, &mut sequence, &mut receipt);
    assert_eq!(work.close_step(&mut cx).expect("an empty grant is a pending close, never a failure"), InteractiveJobCloseStep::Pending { progress: Default::default() });
    drop(cx);
    semio_s_artifact_procedural_3d_testkit::retirement_driver::close_work::<EditorApp<Generation3dPlayApp>, _>(work, label);
}

const GENERATION3D_MEASURED_CONTRIBUTIONS_PACK_CHARS: usize = 272_089;

#[semio_framework_async_macros::async_test]
async fn document_io_outer_export_yields_before_physical_publication() {
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json")).expect("neutral document continuation fixture");
    let snapshot = <Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let config = Generation3dConfig::default();
    let command = Generation3dCommand::ExportDocument(export_document::ExportDocument { format: "txt".into(), widget_id: None });
    let history = semio_plugin::HistoryView::empty();
    let interaction = protocol::InteractionState::default();
    let hover = semio_plugin::app::InteractionHoverState::default();
    let operation = semio_plugin::app::AppOperationContext { retained: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 }, app_instance_id: 1, parent_document_id: "outer-document-io".into(), operation_id: 1, generation: 1, canonical_base_revision: [1; 32], authoring_seed: "outer-document-io".into() };
    let instance_owner = semio_plugin::ArtifactInstanceOperationOwnerHandle::new(<Generation3dPlayApp as ArtifactEditor>::build_instance_operation_owner());
    let mut work = Generation3dDocumentIoWork::new("exportDocument", instance_owner.clone());
    let result = work.step(&ArtifactCommandInputs { snapshot_read: ArtifactCommandSnapshotRead::unavailable(&operation), snapshot_owner: None, command: &command, snapshot: &snapshot, config: &config, history: &history, interaction: &interaction, hover: &hover, context: None, operation: &operation }, &mut semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(), semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(256, u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT), semio_framework_job::root_cancel_token(), || Some(0), &mut 0,&mut Default::default())).expect("outer export first step");
    let yielded = matches!(result, ArtifactCommandWorkStep::Progress { .. });
    drop(result);
    work.begin_close();
    semio_s_artifact_procedural_3d_testkit::retirement_driver::close_work::<EditorApp<Generation3dPlayApp>, _>(&mut work, "outer document export work");
    let mut closed = false;
    for _ in 0..1_000_000 {
        if semio_s_artifact_procedural_3d_testkit::retirement_driver::close_instance_owner_turn::<Generation3dInstanceOperationOwner>(&instance_owner) { closed = true; break; }
    }
    snapshot.retire_cold();
    assert!(closed, "fixture instance reaches terminal empty");
    assert_eq!(fixture["documentContinuation"]["firstStep"], "progress");
    assert!(yielded, "whole document export must yield before physical serialization and download publication");
}

#[semio_framework_async_macros::async_test]
async fn document_io_outer_text_resumes_parity_cancel_and_stale_source_without_publication(){
    let _serial=semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json")).unwrap();
    let capacity=&fixture["documentContinuation"]["capacity"];assert_eq!(GENERATION3D_DOCUMENT_SOURCE_ALLOCATION_BYTES,capacity["sourceAllocationBytes"].as_u64().unwrap()as usize);assert_eq!(GENERATION3D_DOCUMENT_OWNERSHIP_SOURCE_MULTIPLES,capacity["ownershipSourceMultiples"].as_u64().unwrap()as usize);assert_eq!(GENERATION3D_DOCUMENT_SCAFFOLD_BYTES,capacity["scaffoldBytes"].as_u64().unwrap()as usize);assert_eq!(generation3d_document_io_contract().max_output_bytes,capacity["downloadBytes"].as_u64().unwrap()as usize);
    let mut snapshot=<Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let demand=&fixture["documentContinuation"]["capacity"]["sourceDemand"];let recipe=demand["cases"].as_array().unwrap().iter().find(|row|row["id"]=="combined").unwrap();let text=demand["text"].as_str().unwrap();let prior_widgets=snapshot.host_snapshot.widgets.len();
    for index in 0..recipe["widgets"].as_u64().unwrap(){let id=format!("{}{index}",demand["widgetIdPrefix"].as_str().unwrap());snapshot.host_snapshot.widgets.push(Widget::InputNote{id:id.clone(),text:if index==0{text.repeat(recipe["textRepeats"].as_u64().unwrap()as usize)}else{text.into()}});snapshot.host_snapshot.layout.insert(id,semio_framework_artifact_flow_flow::WidgetLayout{x:index as f64,y:-(index as f64)});}
    let generation=snapshot.generation.cold_builder_mut().unwrap();let prior_generations=generation.generations.len();for index in 0..recipe["generations"].as_u64().unwrap(){let value=semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&fixture["documentContinuation"]["importContinuation"]["restoration"]["value"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();generation.generations.push(semio_framework_artifact_playbook_playbook::FormGeneration{id:format!("{}{index}",demand["generationIdPrefix"].as_str().unwrap()),name:format!("Generation {index} 😀"),values:[("original-é-🧊".into(),value)].into()});}generation.selected_generation_id=Some(format!("{}{}",demand["generationIdPrefix"].as_str().unwrap(),recipe["generations"].as_u64().unwrap()-1));generation.preview_text=Some(text.repeat(recipe["previewRepeats"].as_u64().unwrap()as usize));
    let json=semio_framework_pack_json::to_json_string(&snapshot);let oracle:serde_json::Value=serde_json::from_str(&json).unwrap();assert_eq!(oracle["hostSnapshot"]["widgets"].as_array().unwrap().len(),prior_widgets+recipe["widgets"].as_u64().unwrap()as usize);assert_eq!(oracle["generation"]["generations"].as_array().unwrap().len(),prior_generations+recipe["generations"].as_u64().unwrap()as usize);assert!(json.len()>=recipe["minimumJsonBytes"].as_u64().unwrap()as usize);assert_eq!(text.len(),demand["utf8BytesPerRepeat"].as_u64().unwrap()as usize);
    let config=Generation3dConfig::default();
    let command=Generation3dCommand::ExportDocument(export_document::ExportDocument{format:"txt".into(),widget_id:None});
    let history=semio_plugin::HistoryView::empty();let interaction=protocol::InteractionState::default();let hover=semio_plugin::app::InteractionHoverState::default();
    let operation=semio_plugin::app::AppOperationContext{ retained: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 },app_instance_id:1,parent_document_id:"outer-document-parity".into(),operation_id:1,generation:1,canonical_base_revision:[1;32],authoring_seed:"outer-document-parity".into()};
    let owner=semio_plugin::ArtifactInstanceOperationOwnerHandle::new(<Generation3dPlayApp as ArtifactEditor>::build_instance_operation_owner());
    let inputs=ArtifactCommandInputs{ snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),snapshot_owner: None,command:&command,snapshot:&snapshot,config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
    let expected=semio_s_artifact_procedural_3d_io::document_io::export_document(&snapshot,"txt").unwrap();
    assert!(expected.data.len()>fixture["documentContinuation"]["capacity"]["wireBytes"].as_u64().unwrap()as usize,"an admitted document must exceed the single reply wire limit");
    let close=|work:&mut Generation3dDocumentIoWork|close_after_an_empty_grant_pends(work,"document candidate retirement did not finish");
    for budget in fixture["documentContinuation"]["budgets"].as_array().unwrap(){
        let mut work=Generation3dDocumentIoWork::new("exportDocument",owner.clone());let mut turns=0;
        let mut observed_measurement=false;
        let mut emit=loop{turns+=1;assert!(turns<1000000);let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(budget.as_u64().unwrap(),u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);match work.step(&inputs,&mut cx).unwrap(){ArtifactCommandWorkStep::Progress{..}=>{let stages=work.stages();if stages.source_demand.is_none(){assert!(!stages.projected&&!stages.writer&&!stages.text&&!stages.envelope&&!stages.candidate);}else if budget.as_u64()==Some(1)&&!observed_measurement&&stages.phase==1{assert!(!stages.projected&&!stages.writer);let mut accept=|_|true;let control=semio_framework_value::NativeEncodeControl::resume(work.encoding_mut().take().unwrap(),&mut accept).unwrap();assert_eq!(control.owned_bytes(),0,"the source measurement creates no owned candidate");assert_eq!(control.maximum_bytes(),stages.source_demand.unwrap()*GENERATION3D_DOCUMENT_OWNERSHIP_SOURCE_MULTIPLES+GENERATION3D_DOCUMENT_SCAFFOLD_BYTES);*work.encoding_mut()=Some(control.pause().unwrap());observed_measurement=true;}},ArtifactCommandWorkStep::Complete(emit)=>break emit,_=>panic!("unexpected document replay")}};
        assert!(budget.as_u64()!=Some(1)||observed_measurement,"one-unit grants expose completed borrowed measurement before candidate allocation");
        assert!(turns>1);assert!(emit.artifact_mutations.is_empty());assert!(emit.config_mutations.is_empty());assert_eq!(emit.effects.len(),fixture["documentContinuation"]["downloads"].as_u64().unwrap()as usize);
        let Effect::DownloadMediaExport{filename,mime_type,data,encoding}=emit.effects.pop().unwrap()else{panic!("expected download")};assert_eq!(filename,expected.filename);assert_eq!(mime_type,expected.mime_type);assert_eq!(data,expected.data);assert_eq!(encoding,expected.encoding);{let mut release=semio_s_artifact_procedural_3d_testkit::retirement_driver::retire_owned_for_test(((filename,mime_type,data,encoding)),"document value");semio_s_artifact_procedural_3d_testkit::retirement_driver::drive_erased_released(release.as_mut(),"document value");}close(&mut work);
    }
    let mut limited=Generation3dDocumentIoWork::new("exportDocument",owner.clone());let mut accept=|_|true;*limited.encoding_mut()=Some(semio_framework_value::NativeEncodeControl::new(fixture["documentContinuation"]["capacity"]["overOwnershipBytes"].as_u64().unwrap()as usize,&mut accept).pause().unwrap());
    let fault=loop{let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(1,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);match limited.step(&inputs,&mut cx){Err(fault)=>break fault,Ok(ArtifactCommandWorkStep::Progress{..})=>{},_=>panic!("over-cap document cannot publish")}};
    let code=fault.primary_value().map(|error|error.kind.as_str().to_owned()).or_else(||fault.primary_fault().map(|fault|fault.code.0.clone())).expect("outer refusal is a native value or fault");close(&mut limited);assert_eq!(code,semio_framework_value::ValueRefusalKind::OwnershipLimit.as_str(),"outer refusal preserves the exact admitted owner category");
    for target in 1..=5{
        let mut work=Generation3dDocumentIoWork::new("exportDocument",owner.clone());let token=semio_framework_job::root_cancel_token();let mut observed=false;
        for _ in 0..1000000{if work.stages().phase==target{observed=true;break}let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(1,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),token.clone(),||Some(0),&mut spent,&mut cx_receipt);assert!(matches!(work.step(&inputs,&mut cx).unwrap(),ArtifactCommandWorkStep::Progress{..}));}
        assert!(observed);token.cancel_now();let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(8,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),token,||Some(0),&mut spent,&mut cx_receipt);assert!(work.step(&inputs,&mut cx).is_err());close(&mut work);
    }
    let other=<Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");let stale=ArtifactCommandInputs{snapshot:&other,snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),..inputs};let mut work=Generation3dDocumentIoWork::new("exportDocument",owner.clone());let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(1,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);assert!(matches!(work.step(&inputs,&mut cx).unwrap(),ArtifactCommandWorkStep::Progress{..}));let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(8,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);assert!(work.step(&stale,&mut cx).is_err());close(&mut work);
    for _ in 0..1000000{if semio_s_artifact_procedural_3d_testkit::retirement_driver::close_instance_owner_turn::<Generation3dInstanceOperationOwner>(&owner){break}}
    snapshot.retire_cold();other.retire_cold();{let mut release=semio_s_artifact_procedural_3d_testkit::retirement_driver::retire_owned_for_test(((expected.filename,expected.mime_type,expected.data,expected.encoding)),"document value");semio_s_artifact_procedural_3d_testkit::retirement_driver::drive_erased_released(release.as_mut(),"document value");}
}

#[semio_framework_async_macros::async_test]
async fn document_io_import_extent_accounts_the_actual_incoming_graph_groups(){
    let _serial=semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead;
    use semio_s_artifact_procedural_3d_geometry::infer_geometry;
    use semio_s_artifact_procedural_3d_geometry_value::GeometryValue;
    use semio_framework_artifact_playbook_playbook::FormGeneration;
    let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json")).unwrap();
    let law=&fixture["documentContinuation"]["importContinuation"]["restoration"];
    assert_eq!(law["publication"],"canonical-load-genesis");assert_eq!(law["sourceBytes"],"exact-original-pack");assert_eq!(law["history"],"empty-genesis");assert_eq!(law["inference"],"original-imported-shapes");
    let mut incoming=Generation3dSnapshotRead::new(<Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"));
    let before_groups=incoming.host_snapshot.widgets.len();
    for index in 0..fixture["documentContinuation"]["importAdditionalGroups"].as_u64().unwrap(){incoming.host_snapshot.widgets.push(Widget::InputNote{id:format!("incoming-group-{index}"),text:format!("Group {index}")});}
    incoming.host_snapshot.widgets.push(Widget::Neuron{id:"original-imported-box".into(),neuron_kind:"brep.primitive.box".into(),params:Default::default(),input_ports:vec![],output_ports:vec![],preview:true});
    incoming.host_snapshot.camera=semio_framework_artifact_flow_flow::CameraJson{x:law["camera"]["x"].as_f64().unwrap(),y:law["camera"]["y"].as_f64().unwrap(),zoom:law["camera"]["zoom"].as_f64().unwrap()};
    let value=semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&law["value"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let generation=incoming.generation.cold_builder_mut().unwrap();generation.generations.push(FormGeneration{id:law["generationId"].as_str().unwrap().into(),name:law["generationName"].as_str().unwrap().into(),values:[(law["questionId"].as_str().unwrap().into(),value)].into()});generation.selected_generation_id=Some(law["selectedGenerationId"].as_str().unwrap().into());generation.preview_text=Some(law["previewText"].as_str().unwrap().into());
    let export=semio_s_artifact_procedural_3d_io::document_io::export_document(&incoming,"txt").unwrap();
    let source_bytes=semio_s_artifact_procedural_3d_io::document_io::import_payload_bytes(&export.data).unwrap();assert!(matches!(source_bytes,std::borrow::Cow::Borrowed(_)));assert_eq!(source_bytes.as_ptr(),export.data.as_ptr());assert_eq!(source_bytes.as_ref(),export.data.as_bytes());
    let command=Generation3dCommand::ImportDocument(import_document::ImportDocument{name:export.filename,payload:export.data,widget_id:None,channel:None,texture_id:None});
    let actor=law["openedActor"].as_str().unwrap();let mut app=context::app_with_actor(protocol::ActorId(actor.into())).await;app.bind_actor(actor).await;
    let meta=semio_plugin::artifact_app_laws::meta(actor);semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    let mut receipt=semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
    assert_eq!(receipt.completions,1);assert_eq!(receipt.effects.len(),1);
    let Effect::LoadDocument{pack,spr}=receipt.effects.pop().unwrap()else{panic!("canonical natural-file import publishes its original whole-document load")};
    let candidate=Generation3dSnapshotRead::new(<Generation3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).unwrap());assert_eq!(*candidate,*incoming);
    let config_files=app.config_pack().await.unwrap();let config=store::os_store::text_format::parse_document_pack::<Generation3dConfig,Generation3dConfigMutation>(&config_files.pack,&config_files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap().into_snapshot();assert_eq!(config.camera,incoming.host_snapshot.camera);assert_eq!(config.selected_generation_id,incoming.generation.selected_generation_id);
    let files=store::os_store::serialization::ArtifactPackFiles{pack,spr,ops:String::new()};semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();app.bind_actor(actor).await;
    let loaded=context::snapshot(&app);assert_eq!(*loaded,*incoming);assert_eq!(loaded.host_snapshot.widgets.len(),before_groups+fixture["documentContinuation"]["importAdditionalGroups"].as_u64().unwrap()as usize+1);
    let saved=app.document_pack().await.unwrap();assert_eq!(saved.pack,files.pack,"canonical load preserves every original Pack source byte");let persisted=store::os_store::text_format::parse_document_pack::<Generation3dSnapshot,semio_s_artifact_procedural_3d_mutations::Generation3dMutation>(&saved.pack,&saved.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap();assert!(persisted.envelope.vcs.edits.is_empty()&&persisted.envelope.transitions.is_empty(),"natural-file import starts at its genuine empty history");let persisted_snapshot=Generation3dSnapshotRead::new(persisted.into_snapshot());assert_eq!(*persisted_snapshot,*loaded);
    let inferred=infer_geometry(&crate::test_geometry::geometry_input(&loaded));let expected=infer_geometry(&crate::test_geometry::geometry_input(&incoming));assert_eq!(inferred,expected,"the imported document reaches the same original inference authority");
    let output=&inferred["original-imported-box"];assert!(output.fault.is_none());assert!(matches!(output.outputs.get("shape"),Some(GeometryValue::Shape(_))),"the loaded original box is an inferred shape");
}

#[test]
fn document_io_eval_source_lease_preserves_owner_identity_and_stale_refusal() {
    use semio_os_flow::SharedOwner;
    let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json")).unwrap();let law=&fixture["documentContinuation"];assert_eq!(law["sourceReleases"],1);
    let mut session=FlowEvalSession::new();let text="Mesh 😀 source ".repeat(512);let pointer=text.as_ptr();let publish=|session:&mut FlowEvalSession,text:String|{let mut incoming=Some(SharedOwner::from_cold(text));for _ in 0..64{if cold(|effect|session.set_eval_json(&mut incoming,effect)).unwrap().is_some(){break}}assert!(incoming.is_none(),"the original reset admits the preborn source");};let release=|mut owner:SharedOwner<String>|{if let Some(mut original)=owner.elect_cold(){drop(original.take_value())}};publish(&mut session,text);let source=session.lease_eval_json().unwrap();assert_eq!(source.get().as_ptr(),pointer);assert!(session.owns_eval_json(&source));let same=session.lease_eval_json().unwrap();assert!(source.same_original(&same));
    release(same);
    publish(&mut session,"replacement".into());assert!(!session.owns_eval_json(&source));release(source);session.retire_cold();
}

#[test]
fn tessellate_transfer_unit_fits_the_declared_response_wire_bound() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/flow-wire-contract.json")).unwrap();
    let ids = |key: &str| fixture[key].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!(GENERATION3D_FLOW_RESPONSE_TOOL_IDS, ids("response"));
    assert_eq!(GENERATION3D_FLOW_CONTROL_TOOL_IDS, ids("control"));
    assert_eq!(GENERATION3D_FLOW_EVAL_RAW_BYTES, fixture["controlBytes"].as_u64().unwrap() as usize);
    assert_eq!(semio_s_artifact_procedural_3d_preview_eval::response_wire::MAXIMUM_WIRE_BYTES, fixture["responseBytes"].as_u64().unwrap() as usize);
    assert!(fixture["largeResponseBytes"].as_u64().unwrap() as usize > GENERATION3D_FLOW_EVAL_RAW_BYTES);
    let rows = <Generation3dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs();
    for (group, accepted) in [("response", true), ("control", false)] {
        for id in ids(group) {
            let row = rows.iter().find(|row| row.tool_id == id).unwrap();
            assert_eq!(fixture["largeResponseBytes"].as_u64().unwrap() as usize <= row.contract.max_raw_wire_bytes, accepted, "{id}");
        }
    }
    let maximum = semio_os_flow::mesh::tessellate_envelope_maximum_bytes();
    assert!(maximum <= GENERATION3D_FLOW_EVAL_RAW_BYTES, "one tessellate step envelope is at most {maximum} bytes but the declared wire bound is {GENERATION3D_FLOW_EVAL_RAW_BYTES}");
    assert!(maximum > GENERATION3D_RETAINED_RAW_BYTES, "a transfer unit that still fits the gesture quota needs no route of its own");
    assert_eq!(generation3d_flow_eval_contract().max_raw_wire_bytes, GENERATION3D_FLOW_EVAL_RAW_BYTES, "the registered contract and the factory-side wire cap are one bound");
    assert_eq!(generation3d_flow_response_contract().max_raw_wire_bytes, semio_s_artifact_procedural_3d_preview_eval::response_wire::MAXIMUM_WIRE_BYTES);
    assert!(generation3d_flow_response_contract().max_raw_wire_bytes > GENERATION3D_FLOW_EVAL_RAW_BYTES);
    assert_eq!(generation3d_bounded_contract().max_raw_wire_bytes, GENERATION3D_RETAINED_RAW_BYTES, "the gesture quota stays exactly where it was");
}

#[test]
fn command_ids_are_unique_and_cover_every_row() {
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(
        ids.len(),
        GENERATION3D_RETAINED_TOOL_IDS.len() + GENERATION3D_FLOW_EVAL_TOOL_IDS.len() + GENERATION3D_CONTRIBUTIONS_TOOL_IDS.len() + GENERATION3D_DOCUMENT_IO_TOOL_IDS.len(),
        "every Generation3dCommand row must be covered by every_command()"
    );
}

#[test]
fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::{ToolCancellationPolicy, ToolExecutionShape};
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    assert_eq!(GENERATION3D_RETAINED_TOOL_IDS.len(), 33);
    assert_eq!(GENERATION3D_FLOW_EVAL_TOOL_IDS.len(), 5);
    assert_eq!(GENERATION3D_CONTRIBUTIONS_TOOL_IDS.len(), 1);
    assert_eq!(GENERATION3D_DOCUMENT_IO_TOOL_IDS.len(), 3);
    assert_eq!(<Generation3dPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), 42, "all four factories' proofs, aggregated");
    assert_eq!(Generation3dBoundedCommandJobFactory::PUBLICATION_CONTRACTS.len(), 33);
    assert_eq!(Generation3dFlowEvalJobFactory::PUBLICATION_CONTRACTS.len(), 3);
    assert_eq!(Generation3dFlowResponseJobFactory::PUBLICATION_CONTRACTS.len(), 2);
    assert_eq!(Generation3dContributionsJobFactory::PUBLICATION_CONTRACTS.len(), 1);
    assert_eq!(Generation3dDocumentIoJobFactory::PUBLICATION_CONTRACTS.len(), 3);
    assert_eq!(generation3d_bounded_contract().shape, ToolExecutionShape::BoundedFirstStep);
    assert_eq!(generation3d_bounded_contract().cancellation, ToolCancellationPolicy::PerOperation);
    assert_eq!(generation3d_flow_eval_contract().shape, ToolExecutionShape::BoundedFirstStep);
    assert_eq!(generation3d_flow_eval_contract().cancellation, ToolCancellationPolicy::PerOperation);
    assert!(GENERATION3D_RETAINED_TOOL_IDS.iter().all(|tool_id| Generation3dBoundedCommandJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == *tool_id)));
    assert!(GENERATION3D_FLOW_CONTROL_TOOL_IDS.iter().all(|tool_id| Generation3dFlowEvalJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == *tool_id)));
    assert!(GENERATION3D_FLOW_RESPONSE_TOOL_IDS.iter().all(|tool_id| Generation3dFlowResponseJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == *tool_id)));
    assert!(GENERATION3D_DOCUMENT_IO_TOOL_IDS.iter().all(|tool_id| Generation3dDocumentIoJobFactory::PUBLICATION_CONTRACTS.iter().any(|contract| contract.tool_id == *tool_id)));
    let mut sorted_ids = GENERATION3D_RETAINED_TOOL_IDS.to_vec();
    sorted_ids.extend_from_slice(GENERATION3D_FLOW_EVAL_TOOL_IDS);
    sorted_ids.extend_from_slice(GENERATION3D_CONTRIBUTIONS_TOOL_IDS);
    sorted_ids.extend_from_slice(GENERATION3D_DOCUMENT_IO_TOOL_IDS);
    let declared = sorted_ids.len();
    sorted_ids.sort_unstable();
    sorted_ids.dedup();
    assert_eq!(sorted_ids.len(), declared, "a tool id may be owned by exactly one factory");
    for command in every_command() {
        assert!(
            sorted_ids.contains(&command.command_id()),
            "command {} is owned by none of Generation3dBoundedCommandJobFactory, Generation3dFlowEvalJobFactory, Generation3dContributionsJobFactory or Generation3dDocumentIoJobFactory",
            command.command_id()
        );
    }
}

#[test]
fn contributions_route_declares_a_reachable_wire_ceiling() {
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    assert_eq!(GENERATION3D_CONTRIBUTIONS_RAW_BYTES, semio_framework::kernel::COMMAND_MAXIMUM_BYTES, "the contributions route is bound by what the paged command ingress can assemble, not by the JSON entry point's body cap");
    assert!(
        GENERATION3D_CONTRIBUTIONS_RAW_BYTES > semio_framework::PUBLIC_INVOCATION_BODY_BYTES,
        "a pack-encoded push does not pass through the JSON body cap, and declaring that cap here refused a 273 136-byte contributions command the transport had already delivered"
    );
    let pack: String = std::iter::repeat_n('x', GENERATION3D_MEASURED_CONTRIBUTIONS_PACK_CHARS).collect();
    let wire = semio_framework_pack_json::to_json_string(&("setContributions", Some(semio_framework_value::DslValue::object([
        ("json".to_string(), semio_framework_value::DslValue::String(pack)),
        ("page".to_string(), semio_framework_value::DslValue::uint(0)),
        ("pageCount".to_string(), semio_framework_value::DslValue::uint(1)),
    ]))));
    assert!(wire.len() <= GENERATION3D_CONTRIBUTIONS_RAW_BYTES, "a scoped pack encodes to {} bytes but the contract declares {GENERATION3D_CONTRIBUTIONS_RAW_BYTES}", wire.len());
    assert!(GENERATION3D_CONTRIBUTIONS_RAW_BYTES > GENERATION3D_RETAINED_RAW_BYTES, "the contributions route exists precisely because the gesture quota cannot carry it");
    assert_eq!(generation3d_contributions_contract().max_raw_wire_bytes, GENERATION3D_CONTRIBUTIONS_RAW_BYTES);
}


/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(super) fn every_command() -> Vec<Generation3dCommand> {
    vec![
        Generation3dCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "hexagonal-mushroom-column".into() }),
        Generation3dCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations_json: "[]".into() }),
        Generation3dCommand::DeleteSelection(delete_selection::DeleteSelection {}),
        Generation3dCommand::RemoveWidget(remove_widget::RemoveWidget { widget_id: "extrude".into() }),
        Generation3dCommand::AddWidget(add_widget::AddWidget { neuron_kind: None, format: None, action: None, kind: "inputSlider".into(), x: Some(10.0), y: None,source_widget:None,source_port:None,target_port:None,source_revision:None }),
        Generation3dCommand::PatchFlowWidgets(patch_flow_widgets::PatchFlowWidgets { widget_ids: vec!["height".into()], field: "value".into(), value: Some(9.5) }),
        Generation3dCommand::Reorganize(reorganize::Reorganize {}),
        Generation3dCommand::TranslateSelection(translate_selection::TranslateSelection { node_ids: vec!["extrude".into()], dx: 1.0, dy: 2.0, dz: 3.0, phase: None, reason: None, window_id: None }),
        Generation3dCommand::RotateSelection(rotate_selection::RotateSelection { node_ids: vec!["extrude".into()], ax: 0.0, ay: 0.0, az: 1.0, angle: 1.5, phase: None, reason: None, window_id: None }),
        Generation3dCommand::ScaleSelection(scale_selection::ScaleSelection { node_ids: vec!["extrude".into()], sx: 2.0, sy: 2.0, sz: 2.0, phase: None, reason: None, window_id: None }),
        Generation3dCommand::AddGeneration(add_generation::AddGeneration {}),
        Generation3dCommand::RemoveGeneration(remove_generation::RemoveGeneration { id: "generation-1".into() }),
        Generation3dCommand::RenameGeneration(rename_generation::RenameGeneration { id: "generation-1".into(), name: "Renamed".into() }),
        Generation3dCommand::UpdateGenerationValues(update_generation_values::UpdateGenerationValues { generation_id: Some("generation-1".into()), question_id: "q1".into(), field_index: Some(1), value: semio_framework_value::DslValue::float(5.0) }),
        Generation3dCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: semio_os_kernel::Viewport2d { x: 1.0, y: 2.0, zoom: 3.0 } }),
        Generation3dCommand::SetLodMode(set_lod_mode::SetLodMode { value: "coarse".into() }),
        Generation3dCommand::SetShowMode(set_show_mode::SetShowMode { value: "wireframe".into() }),
        Generation3dCommand::ToggleSun(toggle_sun::ToggleSun {}),
        Generation3dCommand::SetSunAzimuth(set_sun_azimuth::SetSunAzimuth { value: 90.0 }),
        Generation3dCommand::SetSunElevation(set_sun_elevation::SetSunElevation { value: 45.0 }),
        Generation3dCommand::SetSunIntensity(set_sun_intensity::SetSunIntensity { value: 1.0 }),
        Generation3dCommand::SetCamera(set_camera::SetCamera { camera: semio_s_artifact_procedural_3d_editor_config::Generation3dPreviewCamera::default() }),
        Generation3dCommand::SelectGeneration(select_generation::SelectGeneration { id: "generation-1".into() }),
        Generation3dCommand::FlowEvalTick(semio_s_artifact_procedural_3d_preview_eval::FlowEvalTick { window_id: "procedural-preview-test".into(), window_kind_id: semio_s_artifact_procedural_3d_mode_edit::windows::preview::GENERATION_3D_PLAY_WINDOW_PREVIEW.into() }),
        Generation3dCommand::FlowEvalResolve(semio_s_artifact_procedural_3d_preview_eval::FlowEvalResolve { window_id: "procedural-preview-test".into(), window_kind_id: semio_s_artifact_procedural_3d_mode_edit::windows::preview::GENERATION_3D_PLAY_WINDOW_PREVIEW.into(), node_hash: 7, output: semio_framework_value::DslValue::Null, extension_id: String::new(), ok: true, fault: None, original_input: None, input_valid: true }),
        Generation3dCommand::FlowTessellateResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateResolve { window_id: "procedural-preview-test".into(), window_kind_id: semio_s_artifact_procedural_3d_mode_edit::windows::preview::GENERATION_3D_PLAY_WINDOW_PREVIEW.into(), node_hash: 9, handle: "brep:fixture".into(), tolerance: 0.05, output: semio_framework_value::DslValue::Null, fault: None, original_input: None, input_valid: true }),
        Generation3dCommand::FlowEvalRelease(semio_s_artifact_procedural_3d_preview_eval::FlowEvalRelease { window_id: "w1".into(), window_kind_id: "procedural-preview".into(), ..Default::default() }),
        Generation3dCommand::FlowTessellateCancelResolve(semio_s_artifact_procedural_3d_preview_eval::FlowTessellateCancelResolve { window_id: "w1".into(), window_kind_id: "procedural-preview".into(), output: semio_framework_value::DslValue::Null, ok: true, fault: None, original_input: None, input_valid: true }),
        Generation3dCommand::SetContributions(set_contributions::SetContributions { json: "[]".into(), page: 0, page_count: 1 }),
        Generation3dCommand::ImportDocumentRequest(import_document_request::ImportDocumentRequest { widget_id: None, channel: None, texture_id: None }),
        Generation3dCommand::ImportDocument(import_document::ImportDocument { name: "cube.stl".into(), payload: "data:model/stl;base64,aGVsbG8=".into(), widget_id: None, channel: None, texture_id: None }),
        Generation3dCommand::ExportDocument(export_document::ExportDocument { format: "stl".into(), widget_id: None }),
        Generation3dCommand::CycleShowMode(cycle_show_mode::CycleShowMode {}),
        Generation3dCommand::CycleLodMode(cycle_lod_mode::CycleLodMode {}),
        Generation3dCommand::SelectNextNode(select_next_node::SelectNextNode {}),
        Generation3dCommand::SelectPreviousNode(select_previous_node::SelectPreviousNode {}),
        Generation3dCommand::SelectUpstreamNode(select_upstream_node::SelectUpstreamNode {}),
        Generation3dCommand::SelectDownstreamNode(select_downstream_node::SelectDownstreamNode {}),
        Generation3dCommand::ActivateSelection(activate_selection::ActivateSelection {}),
        Generation3dCommand::EditMeshSelection(edit_mesh_selection::EditMeshSelection { cuts: 1, operation: "extrude".into(), amount: 0.1, dx: 0.0, dy: 0.0, dz: 0.0, ..Default::default() }),
        Generation3dCommand::KnifeMeshSelection(knife_mesh_selection::KnifeMeshSelection { start: [0.0, -1.0, 0.0], end: [0.0, 1.0, 0.0] }),
        Generation3dCommand::SetWidgetInput(set_widget_input::SetWidgetInput { widget_id: "shape".into(), channel: "width".into(), value: "2".into(), component: None, ..Default::default() }),
    ]
}

#[test]
fn document_io_route_declares_a_reachable_wire_ceiling() {
    use semio_s_artifact_procedural_3d_import_document::GENERATION3D_IMPORT_TOTAL_BYTES;
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    assert_eq!(GENERATION3D_IMPORT_TOTAL_BYTES, GENERATION3D_ARTIFACT_STORE_MAXIMUM_BYTES, "the import budget is one Artifact-lane edit, never a literal");
    assert_eq!(GENERATION3D_DOCUMENT_IO_RAW_BYTES, semio_framework::PUBLIC_INVOCATION_BODY_BYTES);
    assert_eq!(generation3d_document_io_contract().max_raw_wire_bytes, GENERATION3D_DOCUMENT_IO_RAW_BYTES, "the registered contract and the factory-side cap are one bound");
    assert!(GENERATION3D_IMPORT_TOTAL_BYTES < GENERATION3D_DOCUMENT_IO_RAW_BYTES, "one whole import plus its envelope has to fit the route's body");
    assert!(GENERATION3D_IMPORT_TOTAL_BYTES <= semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES, "the framework staging reassembles every import this route admits");
    assert_eq!(generation3d_document_io_contract().shape, semio_framework::ToolExecutionShape::BoundedFirstStep);
    assert_eq!(generation3d_document_io_contract().cancellation, semio_framework::ToolCancellationPolicy::PerOperation, "an import run is cancellable per operation");
}

#[test]
fn no_pointer_down_route_survives_the_framework_owned_selection_domain() {
    let definition = create_generation3d_app();
    let json = serde_json::to_string(&definition).expect("app definition json");
    assert!(!json.contains("PointerDown"), "pointer-down routes are framework-owned now");
    assert!(GENERATION3D_RETAINED_TOOL_IDS.iter().chain(GENERATION3D_FLOW_EVAL_TOOL_IDS).all(|id| !id.ends_with("PointerDown")), "a retained tool id outlived its action");
    assert!(definition.interactions.iter().any(|interaction| interaction.id == "graph"), "the graph domain is what replaced them");
}

#[test]
fn mesh_component_action_is_scoped_and_publishes_history_and_selection() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let definition = create_generation3d_app();
    for kind in &definition.window_kinds {
        assert_eq!(kind.actions.iter().any(|action| action.id == "editMeshSelection"), kind.id == edit_preview::GENERATION_3D_PLAY_WINDOW_PREVIEW);
        if let Some(action) = kind.actions.iter().find(|action| action.id == "editMeshSelection") {
            let cuts = action.args.iter().find(|arg| arg.id == "cuts").unwrap();
            assert!(matches!(cuts.schema, semio_framework::ArgSchema::Number { min: Some(1.0), max: Some(256.0), step: Some(1.0), integer: true, .. }));
            let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🥽️edit-mesh-selection/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
            let operation = action.args.iter().find(|arg| arg.id == "operation").unwrap();
            let semio_framework::ArgSchema::String { options, .. } = &operation.schema else { panic!("operation choices"); };
            let expected = fixture["valid"].as_array().unwrap().iter().map(|case| case["name"].as_str().unwrap()).collect::<Vec<_>>();
            assert_eq!(options.iter().map(|option| option.value.as_str()).collect::<Vec<_>>(), expected);
            for key in fixture["valid"][0]["payload"].as_object().unwrap().keys() { assert!(action.args.iter().any(|arg| arg.id == *key), "mesh action exposes {key}"); }
            let segments = action.args.iter().find(|arg| arg.id == "segments").unwrap();
            assert!(matches!(segments.schema, semio_framework::ArgSchema::Number { min: Some(1.0), max: Some(64.0), step: Some(1.0), integer: true, .. }));
        }
    }
    let geometry = definition.interactions.iter().find(|domain| domain.id == selection::DOMAIN).unwrap();
    assert_eq!(geometry.hierarchy, HierarchyProvider::Flat);
    assert_eq!(geometry.granularities.iter().map(|level| level.id.as_str()).collect::<Vec<_>>(), vec!["object", "vertex", "edge", "face"]);
    let publication = Generation3dBoundedCommandJobFactory::PUBLICATION_CONTRACTS.iter().find(|contract| contract.tool_id == "editMeshSelection").unwrap();
    assert_eq!(publication.lanes, &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::Interaction]);
}

fn production_initial_snapshot(label: &str) -> Generation3dSnapshot {
    let mut snapshot = Generation3dSnapshot::default();
    snapshot.host_snapshot.schema = label.into();
    for (id, text) in [("replace-target", "before replacement"), ("delete-target", "delete me"), ("move-target", "move me"), ("clear-target", "clear me")] {
        snapshot.host_snapshot.widgets.push(semio_framework_artifact_flow_flow::Widget::InputNote { id: id.into(), text: text.into() });
    }
    snapshot.host_snapshot.synapses.push(semio_framework_artifact_flow_flow::SynapseSpec { id: "update-synapse".into(), from: "replace-target".into(), to: "move-target".into(), from_port: "old".into(), to_port: "old".into() });
    snapshot.host_snapshot.synapses.push(semio_framework_artifact_flow_flow::SynapseSpec { id: "disconnect-synapse".into(), from: "move-target".into(), to: "clear-target".into(), from_port: String::new(), to_port: String::new() });
    snapshot.host_snapshot.layout.insert("move-target".into(), semio_framework_artifact_flow_flow::WidgetLayout { x: 1.0, y: 2.0 });
    snapshot.host_snapshot.layout.insert("clear-target".into(), semio_framework_artifact_flow_flow::WidgetLayout { x: 3.0, y: 4.0 });
    for (id, name) in [("delete-generation", "Delete"), ("rename-generation", "Before Rename"), ("change-generation", "Change Value")] {
        snapshot.generation.cold_builder_mut().unwrap().generations.push(semio_framework_artifact_playbook_playbook::FormGeneration { id: id.into(), name: name.into(), values: Default::default() });
    }
    snapshot.generation.cold_builder_mut().unwrap().selected_generation_id = Some("rename-generation".into());
    snapshot
}

fn production_mutations() -> Vec<Generation3dMutation> {
    use semio_s_artifact_procedural_3d_mut_document::{change_schema, update_camera};
    use semio_s_artifact_procedural_3d_mut_generations::{change_generation_value, create_generation, delete_generation, rename_generation};
    use semio_s_artifact_procedural_3d_mut_synapses::{connect_synapse, disconnect_synapse, update_synapse};
    use semio_s_artifact_procedural_3d_mut_widgets::{create_widget, delete_widget, delete_widget_position, move_widget, update_widget};
    let params = semio_framework_artifact_flow_flow::neural::Dictionary::new().insert("integer", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::Integer(7))).insert(
        "nested",
        semio_framework_artifact_flow_flow::neural::Value::Dictionary(
            semio_framework_artifact_flow_flow::neural::Dictionary::new().insert("text", semio_framework_artifact_flow_flow::neural::Value::Atom(semio_framework_artifact_flow_flow::neural::Atom::String("production".into()))),
        ),
    );
    vec![
        Generation3dMutation::CreateWidget(create_widget::CreateWidget {
            index: 0,
            widget: semio_framework_artifact_flow_flow::Widget::Neuron { id: "created-widget".into(), neuron_kind: "law".into(), params, input_ports: vec!["in".into()], output_ports: vec!["out".into()], preview: true },
        }),
        Generation3dMutation::UpdateWidget(update_widget::UpdateWidget {
            widget: semio_framework_artifact_flow_flow::Widget::Cluster { id: "replace-target".into(), name: "After Replacement".into(), tree: Default::default(), flow: Default::default(), params: Default::default() },
        }),
        Generation3dMutation::DeleteWidget(delete_widget::DeleteWidget { id: "delete-target".into() }),
        Generation3dMutation::ConnectSynapse(connect_synapse::ConnectSynapse {
            index: 0,
            synapse: semio_framework_artifact_flow_flow::SynapseSpec { id: "created-synapse".into(), from: "created-widget".into(), to: "replace-target".into(), from_port: "out".into(), to_port: "in".into() },
        }),
        Generation3dMutation::UpdateSynapse(update_synapse::UpdateSynapse {
            synapse: semio_framework_artifact_flow_flow::SynapseSpec { id: "update-synapse".into(), from: "replace-target".into(), to: "move-target".into(), from_port: "new-out".into(), to_port: "new-in".into() },
        }),
        Generation3dMutation::DisconnectSynapse(disconnect_synapse::DisconnectSynapse { id: "disconnect-synapse".into() }),
        Generation3dMutation::MoveWidget(move_widget::MoveWidget { id: "move-target".into(), layout: semio_framework_artifact_flow_flow::WidgetLayout { x: 31.0, y: -17.0 } }),
        Generation3dMutation::DeleteWidgetPosition(delete_widget_position::DeleteWidgetPosition { id: "clear-target".into() }),
        Generation3dMutation::UpdateCamera(update_camera::UpdateCamera { camera: semio_framework_artifact_flow_flow::CameraJson { x: 9.0, y: 8.0, zoom: 1.75 } }),
        Generation3dMutation::ChangeSchema(change_schema::ChangeSchema { new_schema: "flow.host_snapshot.production-retained".into() }),
        Generation3dMutation::CreateGeneration(create_generation::CreateGeneration { generation: semio_framework_artifact_playbook_playbook::FormGeneration { id: "created-generation".into(), name: "Created".into(), values: Default::default() }, index: None }),
        Generation3dMutation::DeleteGeneration(delete_generation::DeleteGeneration { id: "delete-generation".into() }),
        Generation3dMutation::RenameGeneration(rename_generation::RenameGeneration { id: "rename-generation".into(), new_name: "After Rename".into() }),
        Generation3dMutation::ChangeGenerationValue(change_generation_value::ChangeGenerationValue {
            id: "change-generation".into(),
            question_id: "deep-answer".into(),
            new_value: serde_json::json!({"object": {"array": [1.0, false, "retained"]}}).into(),
        }),
    ]
}

fn production_hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut value = String::new();
    value.try_reserve_exact(bytes.len() * 2).expect("P3 production hex preflight");
    for byte in bytes {
        value.push(char::from(DIGITS[usize::from(byte >> 4)]));
        value.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    value
}

fn production_semantic_digest(snapshot: &Generation3dSnapshot) -> [u8; 32] {
    let mut digest = store::ArtifactStoreInitializationDigest::new(b"generation3d.production-law.semantic");
    digest.observe(&semio_s_artifact_procedural_3d_io_binary::snapshot::encode(snapshot));
    digest.finish()
}

fn production_envelope_wire(label: &str) -> (Vec<u8>, Generation3dSnapshot, [u8; 32]) {
    let snapshot = production_initial_snapshot(label);
    let mutations = production_mutations();
    assert_eq!(mutations.len(), 14, "production ingress carries every P3 mutation variant including delete-widget-position");
    let mut mutation_hex = Vec::new();
    mutation_hex.try_reserve_exact(mutations.len()).expect("P3 production mutation owner preflight");
    for mutation in &mutations {
        mutation_hex.push(production_hex(&semio_s_artifact_procedural_3d_io_binary::mutations::encode_op(mutation).expect("P3 production mutation encoding")));
    }
    let mut expected = production_initial_snapshot(label);
    semio_s_artifact_procedural_3d_host::generation3d_apply_retained_mutations_for_test(&mut expected, &mutations);
    let expected_digest = production_semantic_digest(&expected);
    let wire = serde_json::to_vec(&serde_json::json!({
        "schema": GENERATION_3D_SCHEMA,
        "id": "generation3d-production-mounted-law",
        "vcs": {
            "initialPack": production_hex(&semio_s_artifact_procedural_3d_io_binary::snapshot::encode_mounted(&snapshot)),
            "edits": [{
                "id": "generation3d-production-all14-edit",
                "actor": "generation3d-production-law",
                "forwards": mutation_hex,
                "inverse": [],
                "sequenceNumber": 1,
                "startedAt": "1",
                "line": null
            }],
            "changes": [],
            "checkpoints": [],
            "alternatives": []
        },
        "editMessages": [],
        "conflicts": []
    }))
    .expect("schema-first P3 production fixture envelope");
    for mutation in mutations {
        mutation.retire_cold();
    }
    snapshot.retire_cold();
    (wire, expected, expected_digest)
}

fn admit_production_envelope(app: &mut context::Generation3dAppFixture, wire: &[u8]) -> semio_plugin::ArtifactEnvelopeDecodeOperationHandle {
    let pages = wire.len().div_ceil(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).max(1);
    let handle = app.begin_artifact_envelope_ingress(pages, wire.len().max(1)).expect("P3 production ingress credits");
    for chunk in wire.chunks(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES) {
        let mut bytes = [0; store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES];
        bytes[..chunk.len()].copy_from_slice(chunk);
        let page = store::os_store::owned_schema_decode::ArtifactEnvelopeDecodePage::try_from_array(bytes, chunk.len()).expect("bounded P3 production envelope page");
        app.admit_artifact_envelope_ingress_page(handle, page).unwrap_or_else(|(fault, _page)| panic!("P3 production envelope page admission failed: {fault:?}"));
    }
    assert!(app.0.seal_artifact_envelope_ingress(handle, app.1.cx()).expect("P3 production envelope seal"));
    handle
}

/// 🚿️ Drives ONE production envelope load to its terminal poll.
///
/// 🔎️ It does NOT terminate today, and the turn budget is not why: measured at 300 000 turns with
/// `std::thread::yield_now`, and again with `advance_typed_operation_publication().await` plus a
/// cooperative yield per turn, `poll_artifact_envelope_decode` reads `Pending` on every single turn —
/// so the job exists (a missing one reads `Fault`) and stays in
/// `ActiveArtifactEnvelopeDecodeState::Active`, and no maintenance turn ever reports `Blocked`, so
/// nothing on the ladder names an authority it is waiting for. The stall is inside the decode's own
/// `WorkerJobSession`, not in this driver (ticket 26/09/09/PROCEDURAL-3D-END-TO-END,
/// `📓️remaining-suite-reds-2026-09-13.md` §3.3).
fn drive_production_envelope(app: &mut context::Generation3dAppFixture, handle: semio_plugin::ArtifactEnvelopeDecodeOperationHandle) -> semio_plugin::ArtifactEnvelopeDecodeOperationPoll {
    for _ in 0..300_000 {
        PluginApp::maintenance_step(&mut app.0, app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("one P3 production maintenance turn");
        let poll = app.0.advance_artifact_envelope_load(handle, app.1.cx()).expect("P3 production load advancement");
        if matches!(poll, semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready | semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Cancelled | semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Fault) {
            return poll;
        }
        std::thread::yield_now();
    }
    panic!("P3 production envelope load did not reach terminal, last decode poll {:?}", app.poll_artifact_envelope_decode(handle));
}

/// 🔐️ LAW: non-empty P3D3 canonical ingress reaches the real VCS maintenance replacement,
/// and the accepted and displaced stores remain owned until explicit terminal ACK/close.
#[semio_framework_async_macros::async_test]
async fn vcs_artifact_app_non_empty_retained_maintenance_swap_publishes_through_the_token() {
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let mut accepted = app_with_registry().await;
    let base_generation = accepted.artifact_generation_now();
    let (wire, expected, expected_digest) = production_envelope_wire("accepted-production-swap");
    let handle = admit_production_envelope(&mut accepted, &wire);
    assert_eq!(drive_production_envelope(&mut accepted, handle), semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready);
    assert_eq!(accepted.artifact_generation_now().0, base_generation.0 + 1);
    let snapshot = context::snapshot(&accepted);
    assert_eq!(&snapshot, &expected, "real maintenance must publish all P3 snapshot and all-14 replay fields");
    assert_eq!(production_semantic_digest(&snapshot), expected_digest);
    assert!(snapshot.host_snapshot.layout.contains_key("move-target"));
    assert!(!snapshot.host_snapshot.layout.contains_key("clear-target"), "3D-only delete-widget-position must survive retained replay");
    assert!(accepted.acknowledge_artifact_store_replacement(handle).expect("accepted P3 terminal ACK"));
    drop(snapshot);
    expected.retire_cold();
}

/// 🔐️ LAW: two replacements admitted on the same live generation cannot both publish through the real VCS maintenance swap; the loser faults, the published store and generation stay the winner's, and its candidate is retired by terminal ACK.
#[semio_framework_async_macros::async_test]
async fn vcs_artifact_app_maintenance_swap_rejects_the_stale_replacement_and_keeps_the_published_store() {
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let mut app = app_with_registry().await;
    let base_generation = app.artifact_generation_now();
    let (first_wire, first_candidate, first_digest) = production_envelope_wire("stale-race-first");
    let (second_wire, second_candidate, second_digest) = production_envelope_wire("stale-race-second");
    first_candidate.retire_cold();
    second_candidate.retire_cold();
    let first = admit_production_envelope(&mut app, &first_wire);
    let second = admit_production_envelope(&mut app, &second_wire);
    let polls = [drive_production_envelope(&mut app, first), drive_production_envelope(&mut app, second)];
    let ready = semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready;
    let fault = semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Fault;
    assert_eq!(polls.iter().filter(|poll| **poll == ready).count(), 1, "exactly one racing replacement publishes: {polls:?}");
    assert_eq!(polls.iter().filter(|poll| **poll == fault).count(), 1, "the stale replacement faults: {polls:?}");
    assert_eq!(app.artifact_generation_now().0, base_generation.0 + 1, "the rejected replacement does not advance the live generation");
    let winner_digest = if polls[0] == ready { first_digest } else { second_digest };
    let published = context::snapshot(&app);
    assert_eq!(production_semantic_digest(&published), winner_digest, "the live store is the winner's, never the rejected candidate");
    assert!(app.acknowledge_artifact_store_replacement(first).expect("first P3 terminal ACK"));
    assert!(app.acknowledge_artifact_store_replacement(second).expect("second P3 terminal ACK after candidate retirement"));
    drop(published);
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    let _serial = semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    let mut app = app_with_registry().await;
    let json = context::render_body(&mut app, "procedural.play.artifact").await;
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

#[test]
fn mesh_component_action_rejects_malformed_explicit_parameters() {
    use semio_plugin::ArtifactEditor;
    for args in [
        semio_plugin::dsl_value!({"width":"wide"}),
        semio_plugin::dsl_value!({"operation":12}),
        semio_plugin::dsl_value!({"mergeMode":false}),
        semio_plugin::dsl_value!({"cuts":1.5}),
        semio_plugin::dsl_value!({"segments":65}),
        semio_plugin::dsl_value!({"center":[0.0,0.0]}),
    ] { assert!(Generation3dPlayApp::command_from_action("editMeshSelection", &mut Some((args).clone()), &mut None).is_err()); }
}

semio_plugin::history_edit_acceptance_law!("procedural", semio_s_artifact_procedural_3d_editor::Generation3dPlayApp, || semio_plugin::App { definition: semio_s_artifact_procedural_generation3d::manifest::create_generation3d_app(), examples: Vec::new() }, "../../🏅️standards/🔖️1/🪆️subsets/✳️any");

#[test]
fn document_io_import_state_values_agree_with_serde_json(){
    let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json")).unwrap();
    let source=serde_json::to_string(&fixture["documentContinuation"]["importContinuation"]["restoration"]["value"]).unwrap();
    let bytes=semio_s_artifact_procedural_3d_io::document_io::import_payload_bytes(&source).unwrap();assert!(matches!(bytes,std::borrow::Cow::Borrowed(_)));assert_eq!(bytes.as_ptr(),source.as_ptr());let data_url=format!("data:text/plain,{source}");let body=semio_s_artifact_procedural_3d_io::document_io::import_payload_bytes(&data_url).unwrap();assert!(matches!(body,std::borrow::Cow::Borrowed(_)));assert_eq!(body.as_ptr(),data_url.as_bytes()[16..].as_ptr());assert_eq!(body.as_ref(),source.as_bytes());
    let oracle:serde_json::Value=serde_json::from_str(&source).unwrap();
    for budget in fixture["documentContinuation"]["budgets"].as_array().unwrap(){
        let mut parser=semio_framework_pack_json::JsonParseCursor::new(semio_framework_pack_json::JsonMemberPolicy::Reject);let mut accepted=|_|true;
        let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(fixture["documentContinuation"]["capacity"]["sourceAllocationBytes"].as_u64().unwrap()as usize,&mut accepted);
        let value=loop{if let Some(value)=cold(|effect|parser.step(&source,budget.as_u64().unwrap()as usize,&mut control,effect)).unwrap(){break value}};
        assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_string(&value)).unwrap(),oracle);
        {let mut release=semio_s_artifact_procedural_3d_testkit::retirement_driver::retire_owned_for_test(((parser,value)),"document value");semio_s_artifact_procedural_3d_testkit::retirement_driver::drive_erased_released(release.as_mut(),"document value");}
    }
}

#[semio_framework_async_macros::async_test]
async fn document_io_import_continuation_restores_original_generation_selection_and_preview(){
    let _serial=semio_s_artifact_procedural_3d_testkit::test_serial::lock();
    use semio_s_artifact_procedural_3d_model::snapshot::Generation3dSnapshotRead;
    use semio_framework_artifact_playbook_playbook::FormGeneration;
    let fixture:serde_json::Value=serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🎨️surface/🔣️.json")).unwrap();let law=&fixture["documentContinuation"]["importContinuation"];let state=&law["restoration"];
    assert_eq!(law["snapshotParity"],"all-semantic-fields");assert_eq!(law["rawSourceCopies"],0);assert_eq!(state["cameraLane"],"config");assert_eq!(state["publication"],"canonical-load-genesis");
    let mut snapshot=Generation3dSnapshotRead::new(<Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"));
    let prior_id=state["priorGenerationId"].as_str().unwrap().to_string();let prior=snapshot.generation.cold_builder_mut().unwrap();prior.generations.push(FormGeneration{id:prior_id.clone(),name:"Prior generation".into(),values:Default::default()});prior.selected_generation_id=Some(prior_id.clone());prior.preview_text=Some("Prior preview".into());
    let mut incoming=Generation3dSnapshotRead::new(<Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"));
    for index in 0..fixture["documentContinuation"]["importAdditionalGroups"].as_u64().unwrap(){incoming.host_snapshot.widgets.push(Widget::InputNote{id:format!("incoming-group-{index}"),text:format!("Group {index}")});}
    incoming.host_snapshot.widgets.push(Widget::InputNote{id:"incoming-retained-text".into(),text:fixture["documentContinuation"]["envelope"]["text"].as_str().unwrap().repeat(fixture["documentContinuation"]["envelope"]["textRepeats"].as_u64().unwrap()as usize)});
    incoming.host_snapshot.camera=semio_framework_artifact_flow_flow::CameraJson{x:state["camera"]["x"].as_f64().unwrap(),y:state["camera"]["y"].as_f64().unwrap(),zoom:state["camera"]["zoom"].as_f64().unwrap()};
    let value_source=serde_json::to_string(&state["value"]).unwrap();let mut accepted=|_|true;let mut decode=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(fixture["documentContinuation"]["capacity"]["sourceAllocationBytes"].as_u64().unwrap()as usize,&mut accepted);let value=semio_framework_pack_json::from_json_str_controlled::<semio_framework_value::DslValue>(&value_source,semio_framework_pack_json::JsonMemberPolicy::Reject,&mut decode).unwrap();
    let generation=incoming.generation.cold_builder_mut().unwrap();generation.generations.push(FormGeneration{id:state["generationId"].as_str().unwrap().into(),name:state["generationName"].as_str().unwrap().into(),values:[(state["questionId"].as_str().unwrap().into(),value)].into()});generation.selected_generation_id=Some(state["selectedGenerationId"].as_str().unwrap().into());generation.preview_text=Some(state["previewText"].as_str().unwrap().into());
    let mut config=Generation3dConfig::default();config.selected_generation_id=Some(prior_id);
    let export=semio_s_artifact_procedural_3d_io::document_io::export_document(&incoming,"txt").unwrap();
    let command=Generation3dCommand::ImportDocument(import_document::ImportDocument{name:export.filename,payload:export.data,widget_id:None,channel:None,texture_id:None});
    let history=semio_plugin::HistoryView::empty();let interaction=protocol::InteractionState::default();let hover=semio_plugin::app::InteractionHoverState::default();
    let operation=semio_plugin::app::AppOperationContext{ retained: semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 2 << 20, maximum_depth: 128 },app_instance_id:1,parent_document_id:"original-import-state".into(),operation_id:1,generation:1,canonical_base_revision:[1;32],authoring_seed:"original-import-state".into()};
    let owner=semio_plugin::ArtifactInstanceOperationOwnerHandle::new(<Generation3dPlayApp as ArtifactEditor>::build_instance_operation_owner());
    let inputs=ArtifactCommandInputs{ snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),snapshot_owner: None,command:&command,snapshot:&*snapshot,config:&config,history:&history,interaction:&interaction,hover:&hover,context:None,operation:&operation};
    let close=|work:&mut Generation3dDocumentIoWork|close_after_an_empty_grant_pends(work,"original import continuation must retire");
    let discard=|mut emit:Emit<semio_s_artifact_procedural_3d_mutations::Generation3dMutation,semio_s_artifact_procedural_3d_editor_config::Generation3dConfigMutation>|{for mutation in std::mem::take(&mut emit.artifact_mutations){mutation.retire_cold();}};
    let mut checks=Vec::new();
    for budget in fixture["documentContinuation"]["budgets"].as_array().unwrap(){
        let mut work=Generation3dDocumentIoWork::new("importDocument",owner.clone());let mut turns=0usize;let mut first_progress=false;
        let mut emit=loop{turns+=1;assert!(turns<1000000);let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(budget.as_u64().unwrap(),u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);match work.step(&inputs,&mut cx).unwrap(){ArtifactCommandWorkStep::Progress{..}=>{if turns==1{first_progress=true}},ArtifactCommandWorkStep::Complete(emit)=>break emit,_=>panic!("unexpected original import completion")}};
        let rows=GENERATION3D_RETAINED_CAPACITY.rows(emit.artifact_mutations.len());let admission=rows<=law["maximumStagedRows"].as_u64().unwrap()as usize;
        assert!(emit.artifact_mutations.is_empty(),"natural-file import publishes its original load/genesis effect");assert_eq!(emit.effects.len(),1);
        let Effect::LoadDocument{pack,spr}=emit.effects.pop().unwrap()else{panic!("original whole-document load")};
        let actor=state["openedActor"].as_str().unwrap();let mut restored_app=context::app_with_actor(protocol::ActorId(actor.into())).await;let files=store::os_store::serialization::ArtifactPackFiles{pack,spr,ops:String::new()};semio_plugin::artifact_app_laws::load_document(&mut restored_app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), restored_app.1.cx()).await.unwrap();restored_app.bind_actor(actor).await;
        let saved=restored_app.document_pack().await.unwrap();assert_eq!(saved.pack,files.pack);let persisted=store::os_store::text_format::parse_document_pack::<Generation3dSnapshot,semio_s_artifact_procedural_3d_mutations::Generation3dMutation>(&saved.pack,&saved.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.unwrap();assert!(persisted.envelope.vcs.edits.is_empty()&&persisted.envelope.transitions.is_empty());let persisted_snapshot=Generation3dSnapshotRead::new(persisted.into_snapshot());assert_eq!(*persisted_snapshot,*incoming);
        let folded=context::snapshot(&restored_app);let mut folded_config=config.clone();let mut valid=true;
        for mutation in std::mem::take(&mut emit.config_mutations){let(delta,messages)=protocol::ColdMutation::diff(&mutation,&folded_config).into_parts();valid&=!messages.iter().any(|message|matches!(message.level,semio_framework_diagnostic::Severity::Error|semio_framework_diagnostic::Severity::Fatal));match protocol::apply_diff_cold(&delta,&folded_config){Ok(next)=>folded_config=next,Err(_)=>valid=false}}
        let graph=folded.host_snapshot==incoming.host_snapshot;
        let generations=folded.generation==incoming.generation;let camera=folded_config.camera==incoming.host_snapshot.camera;let selection=folded_config.selected_generation_id==incoming.generation.selected_generation_id;
        let Generation3dCommand::ImportDocument(payload)=&command else{unreachable!()};let parsed_units=turns.saturating_mul(budget.as_u64().unwrap()as usize)>=payload.payload.chars().count();checks.push((budget.as_u64().unwrap(),turns,first_progress,parsed_units,admission,valid,graph,generations,camera,selection,emit.effects.is_empty()));close(&mut work);
    }
    let mut no_canceled_publication=true;
    for stop in state["cancelAfterHops"].as_array().unwrap(){let mut work=Generation3dDocumentIoWork::new("importDocument",owner.clone());let token=semio_framework_job::root_cancel_token();for _ in 0..stop.as_u64().unwrap(){let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(1,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),token.clone(),||Some(0),&mut spent,&mut cx_receipt);match work.step(&inputs,&mut cx){Ok(ArtifactCommandWorkStep::Progress{..})=>{},Ok(ArtifactCommandWorkStep::Complete(emit))=>{no_canceled_publication=false;discard(emit);break},_=>{no_canceled_publication=false;break}}}token.cancel_now();let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(8,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),token,||Some(0),&mut spent,&mut cx_receipt);match work.step(&inputs,&mut cx){Err(_)=>{},Ok(ArtifactCommandWorkStep::Complete(emit))=>{no_canceled_publication=false;discard(emit)},_=>no_canceled_publication=false}close(&mut work);}
    let other=Generation3dSnapshotRead::new(<Generation3dPlayApp as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"));let Generation3dCommand::ImportDocument(payload)=&command else{unreachable!()};let changed_command=Generation3dCommand::ImportDocument(import_document::ImportDocument{name:payload.name.clone(),payload:format!("{}\n",payload.payload),widget_id:None,channel:None,texture_id:None});let mut stale_refused=true;
    for root in state["staleRoots"].as_array().unwrap(){let mut work=Generation3dDocumentIoWork::new("importDocument",owner.clone());let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(1,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);match work.step(&inputs,&mut cx).unwrap(){ArtifactCommandWorkStep::Progress{..}=>{},ArtifactCommandWorkStep::Complete(emit)=>{stale_refused=false;discard(emit)},_=>stale_refused=false}let stale=if root=="command"{ArtifactCommandInputs{command:&changed_command,snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),..inputs}}else{ArtifactCommandInputs{snapshot:&*other,snapshot_read:ArtifactCommandSnapshotRead::unavailable(&operation),..inputs}};let mut spent=0;let mut cx_receipt=semio_framework_value::retained_clone::RetainedCloneProgress::default();let mut cx=semio_framework_job::StepContext::new(semio_framework_job::allocate_operation_id(),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(8,u64::MAX,semio_s_artifact_procedural_3d_testkit::retirement_driver::STEP_GRANT),semio_framework_job::root_cancel_token(),||Some(0),&mut spent,&mut cx_receipt);match work.step(&stale,&mut cx){Err(_)=>{},Ok(ArtifactCommandWorkStep::Complete(emit))=>{stale_refused=false;discard(emit)},_=>stale_refused=false}close(&mut work);}
    let mut owner_closed=false;for _ in 0..1000000{if semio_s_artifact_procedural_3d_testkit::retirement_driver::close_instance_owner_turn::<Generation3dInstanceOperationOwner>(&owner){owner_closed=true;break}}
    for(budget,turns,progress,parsed_units,admission,valid,graph,generations,camera,selection,effects)in checks{assert!(progress&&turns>1&&parsed_units,"whole TXT parse/conversion/load preparation must yield under scalar grants on the original route");assert!(admission&&valid&&graph&&generations&&camera&&selection&&effects,"canonical original load/config must restore every authored imported semantic field");}
    assert!(owner_closed);assert!(no_canceled_publication,"canceled import cannot publish any original mutation candidate");assert!(stale_refused,"changed command or snapshot root cannot publish");
}

/// 📥️ Actual original command constructors preserve complete malformed source and valid moved owners under one caller.
#[test]
fn original_preview_reply_command_keeps_malformed_source_and_fault_through_paid_close(){
 use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
 use semio_framework_value::{DslValue,Number,RetainedCloneGrant};
 use semio_framework_value::retirement::controlled::ControlledRetirement;
 fn source(value:&serde_json::Value)->DslValue{match value{serde_json::Value::Null=>DslValue::Null,serde_json::Value::Bool(value)=>DslValue::Bool(*value),serde_json::Value::Number(value)=>DslValue::Number(value.as_u64().map(Number::UInt).unwrap_or_else(||Number::Float(value.as_f64().unwrap()))),serde_json::Value::String(value)=>DslValue::String(value.clone()),serde_json::Value::Array(values)=>DslValue::Array(values.iter().map(source).collect()),serde_json::Value::Object(fields)=>DslValue::Object(fields.iter().map(|(key,value)|(key.clone(),source(value))).collect())}}
 let rows:serde_json::Value=serde_json::from_str(include_str!("../../../🧵️preview-eval/📥️tessellation/🧪️tests/🧫️fixtures/📥️input.json")).unwrap();
 let stock=RetainedCloneGrant{maximum_items:65536,maximum_copy_bytes:134217728,maximum_capacity_bytes:268435456,maximum_release_bytes:536870912,maximum_depth:4096};
 for row in rows.as_array().unwrap(){for failed in[false,true]{for body in[1,3,64]{
  let mut caller=OriginalJobFixtureCaller::admit(OperationId(71),Generation(3),stock,||Some(1000),1500,32768);
  let((input,fault),initial)=semio_framework_trace::observe_heap_allocations_on_this_thread(||(source(&row["source"]),failed.then(||Fault::from("Complete original extension failure 源"))));
  let(mut born,mut freed)=(initial.requested_bytes,initial.released_bytes);let DslValue::Object(fields)=&input else{unreachable!()};let fields_pointer=fields.as_ptr();let window_pointer=input.get("windowId").and_then(DslValue::as_str).map(str::as_ptr);let output_pointer=input.get("output").and_then(DslValue::as_object).map(|fields|fields.as_ptr());let fault_message=fault.as_ref().map(|fault|fault.message.clone());
  let mut original_args=Some(input);let mut original_fault=fault;let(command,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||Generation3dPlayApp::command_from_action(row["action"].as_str().unwrap(),&mut original_args,&mut original_fault).unwrap());assert_eq!(original_args,Some(DslValue::Null));assert!(original_fault.is_none());assert!(failed||(heap.requested_bytes,heap.released_bytes)==(0,0));let mut command=command;
  let mut cx=caller.lend_context();let identity=cx.original_recipient_identity();let valid=row["valid"].as_bool().unwrap();let mut failure=None;let mut eval=semio_s_artifact_procedural_3d_preview_eval::PreviewEvalReceive::new();let mut tess=semio_s_artifact_procedural_3d_preview_eval::PreviewTessellateReceive::new();
  let(custody,input_valid,moved_window,moved_output,native_fault)=match &command{Generation3dCommand::FlowEvalResolve(payload)=>(payload.original_input.as_ref().unwrap(),payload.input_valid,payload.window_id.as_str(),&payload.output,payload.fault.as_ref()),Generation3dCommand::FlowTessellateResolve(payload)=>(payload.original_input.as_ref().unwrap(),payload.input_valid,payload.window_id.as_str(),&payload.output,payload.fault.as_ref()),Generation3dCommand::FlowTessellateCancelResolve(payload)=>(payload.original_input.as_ref().unwrap(),payload.input_valid,payload.window_id.as_str(),&payload.output,payload.fault.as_ref()),_=>unreachable!()};assert_eq!(input_valid,valid);assert_eq!(custody.as_object().unwrap().as_ptr(),fields_pointer);assert_eq!(native_fault.map(|value|<Fault as semio_framework_value::FromValue>::from_value(value.clone()).unwrap().message),fault_message);if valid{assert_eq!(Some(moved_window.as_ptr()),window_pointer);assert_eq!(moved_output.as_object().map(|fields|fields.as_ptr()),output_pointer)}else{assert_eq!(source(&row["source"]),*custody);assert!(moved_window.is_empty());assert_eq!(*moved_output,DslValue::Null);}
  if !valid&&row["action"]!="flowTessellateCancelResolve"{
   let before=cx.retained_progress();let fuel=cx.fuel_remaining();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:0,..stock},|same|match &mut command{Generation3dCommand::FlowEvalResolve(payload)=>eval.receive(payload,same),Generation3dCommand::FlowTessellateResolve(payload)=>tess.receive(payload,same),_=>unreachable!()}));assert!(!result.unwrap());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.retained_progress(),before);assert_eq!(cx.fuel_remaining(),fuel);
   let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,..stock},|same|match &mut command{Generation3dCommand::FlowEvalResolve(payload)=>eval.receive(payload,same),Generation3dCommand::FlowTessellateResolve(payload)=>tess.receive(payload,same),_=>unreachable!()}));failure=Some(result.unwrap_err());assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(cx.fuel_remaining(),fuel-1);assert_eq!(cx.retained_progress().copied_items,before.copied_items+1);if failed{assert_eq!(failure.as_ref().unwrap().primary_fault().unwrap().message,fault_message.clone().unwrap())}else{assert_eq!(failure.as_ref().unwrap().primary_value().unwrap().kind,semio_framework_value::ValueRefusalKind::InvalidValue);}
  }
  assert!(eval.terminal_is_empty()&&tess.terminal_is_empty());let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||{drop(eval);drop(tess)});assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));let(mut closing,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||ControlledRetirement::new((command,failure,original_args,original_fault)).unwrap_or_else(|_|panic!("original reply command retirement")));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));cx.original_cancel_token().cancel_now();
  for turn in 0..32768{if closing.terminal_is_empty(){break}let before=cx.retained_progress();let(result,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||cx.with_retained_loan(RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:body,..stock},|same|close_original_effect_step(same,closing.selected_demand(body)?,|effect|closing.step(body,effect)).map(|step|step.progress())));let effects=result.unwrap();assert_eq!((heap.requested_bytes,heap.released_bytes),(effects.retained_capacity_bytes,effects.released_bytes));assert_eq!(cx.retained_progress(),before.checked_add(effects).unwrap());born+=heap.requested_bytes;freed+=heap.released_bytes;assert_eq!(cx.original_recipient_identity(),identity);assert!(turn<32767);}
  assert!(closing.terminal_is_empty());let remaining=cx.original_source_fuel_remaining();drop(cx);caller.settle_lent_fuel(remaining);
  let(_,heap)=semio_framework_trace::observe_heap_allocations_on_this_thread(||drop(closing));assert_eq!((heap.requested_bytes,heap.released_bytes),(0,0));assert_eq!(born,freed);
  caller.retire(stock);
 }}}
}

#[path = "📥️import-preview.rs"]
mod import_preview;
