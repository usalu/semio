//! 🧵️ Mounted Energy editor dispatch, scrub and simulation contracts.
use semio_s_artifact_energy_model_editor_config as editor_config;
use semio_s_artifact_energy_model_editor_results as editor_results;
use semio_s_artifact_energy_model_session as session;
use semio_os_kernel as protocol;
use semio_os_kernel as store;
use semio_plugin::{ArtifactEditor, EditorApp, PluginApp as _};
use semio_s_artifact_energy_model_editor::{create_energy_model_editor, examples, EnergyModelEditor};
use semio_s_artifact_energy_model_editor_commands::{EnergyModelEditorCommand, ENERGY_MODEL_RETAINED_TOOL_IDS, CREATE_ZONE_ACTION_ID, SET_NODE_ACTION_ID, SET_SITE_ACTION_ID, SET_ZONE_PROPERTY_ACTION_ID, SET_ACTIVE_EXAMPLE_ACTION_ID};
use semio_s_artifact_energy_model_editor_interaction::ENERGY_MODEL_INTERACTION_DOMAIN;
use semio_s_artifact_energy_model_editor_edit::{tools, windows::{model as model_window, simulation}};
use semio_s_artifact_energy_model_mutations::EnergyModelMutation;
use semio_s_artifact_energy_model_snapshot::{EnergyModelSnapshot, ENERGY_MODEL_DOCUMENT_SCHEMA};

fn definition() -> semio_plugin::AppDefinition {
    semio_plugin::artifact_app_laws::publish_framework_schemas();
    create_energy_model_editor()
}
fn snapshot_of(model: &semio_s_plugin_energy_engine_model::Model) -> EnergyModelSnapshot {
    EnergyModelSnapshot::from_model(model).expect("admissible fixture model")
}
fn model_value(snapshot: &EnergyModelSnapshot) -> serde_json::Value {
    serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(snapshot)).unwrap()["model"].clone()
}

fn plain_model(snapshot: &EnergyModelSnapshot) -> semio_s_plugin_energy_engine_model::Model {
    serde_json::from_value(model_value(snapshot)).expect("the snapshot projects to a plain model")
}

fn plain_value(model: &semio_s_plugin_energy_engine_model::Model) -> serde_json::Value { serde_json::to_value(model).unwrap() }
async fn document_files(snapshot: EnergyModelSnapshot) -> store::os_store::serialization::ArtifactPackFiles {
 let pack=<EnergyModelSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&snapshot);
 let envelope=store::os_store::document_materialize::create_document_envelope::<EnergyModelSnapshot,EnergyModelMutation>(ENERGY_MODEL_DOCUMENT_SCHEMA,"model",snapshot,None,&::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).into_owners();
 let spr=store::os_store::text_format::print_document_spr(&envelope).await.expect("fixture spr");
 store::os_store::serialization::ArtifactPackFiles{pack,spr,ops:String::new()}
}

include!("../🔬️unit/🧵️dispatch-scrub-and-run-laws/support.rs");

/// 📜️ The energy document contract distinguishes fresh model imports from archived event histories.
#[semio_framework_async_macros::async_test]
async fn energy_document_history_archive_reload_example_switch_and_snapshot_import_follow_the_shared_store(){
 use semio_plugin::{PluginApp as _,DslValue,kernel::Effect};
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📜️document-history/🔣️.json")).unwrap();
 let mut app=dispatchable_app().await;let before=app.snapshot().unwrap().model.read().name.clone();rename(&mut app,law["documents"]["archive"]["modelName"].as_str().unwrap()).await;
 let rows=transaction_rows(&mut app).await;assert!(!rows.is_empty());let ids=rows.iter().flat_map(|row|row.mutations.iter().map(|mutation|mutation.mutation_id.clone())).collect::<Vec<_>>();let wanted=model_value(&app.snapshot().unwrap());let files=app.document_pack().await.unwrap();
 let mut reloaded=dispatchable_app().await;semio_plugin::artifact_app_laws::load_document(&mut reloaded.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),reloaded.1.cx()).await.unwrap();assert_eq!(model_value(&reloaded.snapshot().unwrap()),wanted);assert_eq!(transaction_rows(&mut reloaded).await.iter().flat_map(|row|row.mutations.iter().map(|mutation|mutation.mutation_id.clone())).collect::<Vec<_>>(),ids);
 semio_plugin::artifact_app_laws::settle_history_verb(&mut reloaded.0,"undo",semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin::artifact_app_laws::fixture_identity(),reloaded.1.cx()).await;assert_eq!(reloaded.snapshot().unwrap().model.read().name.clone(),before);
 semio_plugin::artifact_app_laws::settle_history_verb(&mut reloaded.0,"redo",semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin::artifact_app_laws::fixture_identity(),reloaded.1.cx()).await;assert_eq!(model_value(&reloaded.snapshot().unwrap()),wanted);
 let (id,example)=(semio_s_artifact_energy_model_examples::demo::ID,semio_s_artifact_energy_model_examples::demo::model());let args=DslValue::Object(vec![("exampleId".into(),DslValue::String(id.into()))]);semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0,SET_ACTIVE_EXAMPLE_ACTION_ID,Some(args),&semio_plugin::artifact_app_laws::meta("local"),&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap();let receipt=semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0,semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.unwrap();let mut loads=receipt.effects.into_iter().filter_map(|effect|match effect{Effect::LoadDocument{pack,spr}=>Some(store::os_store::serialization::ArtifactPackFiles{pack,spr,ops:String::new()}),_=>None}).collect::<Vec<_>>();assert_eq!(loads.len(),1);semio_plugin::artifact_app_laws::load_document(&mut app.0,&loads.remove(0),&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.unwrap();assert_eq!(model_value(&app.snapshot().unwrap()),plain_value(&example));assert!(transaction_rows(&mut app).await.is_empty());
 let mut imported=example;imported.name="Energy imported snapshot".into();let original=EnergyModelSnapshot::from_model(&imported).expect("admissible imported model");let json=semio_framework_pack_json::to_json_string(&original);let decoded=semio_s_artifact_energy_model_import::json::deserialize_bytes(json.as_bytes()).unwrap();assert_eq!(model_value(&decoded),plain_value(&imported));assert_eq!(serde_json::from_str::<serde_json::Value>(&json).unwrap()["model"],serde_json::to_value(&imported).unwrap());assert!(semio_s_artifact_energy_model_import::json::deserialize_bytes(&[255]).is_err());let files=document_files(decoded).await;semio_plugin::artifact_app_laws::load_document(&mut app.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.unwrap();assert_eq!(model_value(&app.snapshot().unwrap()),plain_value(&imported));assert!(transaction_rows(&mut app).await.is_empty());
 close(app);close(reloaded);
}



/// 🪞️ A registered energy editor keeps the shared Store and original composed member factories on each peer.
async fn energy_history_replica(actor:&str,uri:&str,files:Option<&store::os_store::serialization::ArtifactPackFiles>)->(EnergyEditorApp,store::os_store::backbone::MemoryBackbone){
 use semio_plugin::PluginApp as _;
 let scope=semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();let mut app=semio_plugin::artifact_app_laws::new_app_with_registry_and_members::<EditorApp<EnergyModelEditor>,semio_s_artifact_stdio_semio::SemioMembers>(energy_model_manifest_for_tests,semio_os_kernel::ActorId(actor.into()),semio_plugin::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin::artifact_app_laws::fixture_identity()).await;app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;let mut app=EnergyEditorApp(app,scope);if let Some(files)=files{semio_plugin::artifact_app_laws::load_document(&mut app.0,files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.unwrap();}let(backbone,probe)=store::os_store::backbone::MemoryBackbone::pair(uri,uri).await;app.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone)).await.unwrap();(app,probe)
}

/// 🔀️ The actual shared memory backbone delivers retained event batches and drives its Store fold.
async fn energy_history_relay(from:&mut store::os_store::backbone::MemoryBackbone,into:&mut store::os_store::backbone::MemoryBackbone,to:&mut EnergyEditorApp){
 use store::os_store::backbone::Backbone as _;use semio_plugin::PluginApp as _;
 for message in from.receive().await.unwrap(){into.send(message).await.unwrap();}to.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(),to.1.cx()).await.unwrap();settle(to).await;to.history_snapshot().await.unwrap();
}

/// 📡️ Short connection gaps keep local work responsive; shared inverse/history events preserve another author's fields.
#[semio_framework_async_macros::async_test]
async fn energy_document_history_two_peers_reconnect_undo_redo_and_time_travel_preserve_independent_fields(){
 use semio_plugin::{PluginApp as _,DslValue};
 let law:serde_json::Value=serde_json::from_str(include_str!("../🧫️fixtures/📜️document-history/🔣️.json")).unwrap();let peer=&law["peer"];
 let(mut local,mut local_probe)=energy_history_replica(peer["actors"][0].as_str().unwrap(),"energy-history-local",None).await;let initial=local.document_pack().await.unwrap();let(mut remote,mut remote_probe)=energy_history_replica(peer["actors"][1].as_str().unwrap(),"energy-history-remote",Some(&initial)).await;
 slide_site_field(&mut local,"latitudeDeg",press(peer["localLatitude"].as_f64().unwrap(),"energy-peer.latitude",true)).await;let edited=transaction_rows(&mut local).await.into_iter().max_by_key(|row|row.seq).and_then(|row|row.mutations.first().map(|mutation|mutation.mutation_id.clone())).unwrap();rename(&mut local,"Energy seed").await;energy_history_relay(&mut local_probe,&mut remote_probe,&mut remote).await;
 local.detach_backbone().await.unwrap();rename(&mut local,peer["localName"].as_str().unwrap()).await;slide_site_field(&mut remote,"longitudeDeg",press(peer["remoteLongitude"].as_f64().unwrap(),"energy-peer.longitude",true)).await;assert_eq!(local.snapshot().unwrap().model.read().name.clone(),peer["localName"].as_str().unwrap());assert_eq!(remote.snapshot().unwrap().model.read().site.longitude_deg,peer["remoteLongitude"].as_f64().unwrap());
 let(backbone,mut resumed_probe)=store::os_store::backbone::MemoryBackbone::pair("energy-history-resumed","energy-history-resumed").await;local.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone)).await.unwrap();energy_history_relay(&mut remote_probe,&mut resumed_probe,&mut local).await;energy_history_relay(&mut resumed_probe,&mut remote_probe,&mut remote).await;assert_eq!(model_value(&local.snapshot().unwrap()),model_value(&remote.snapshot().unwrap()));
 semio_plugin::artifact_app_laws::settle_history_verb(&mut local.0,"undo",semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin::artifact_app_laws::fixture_identity(),local.1.cx()).await;assert_eq!(local.snapshot().unwrap().model.read().name.clone(),"Energy seed");assert_eq!(local.snapshot().unwrap().model.read().site.longitude_deg,peer["remoteLongitude"].as_f64().unwrap());energy_history_relay(&mut resumed_probe,&mut remote_probe,&mut remote).await;
 semio_plugin::artifact_app_laws::settle_history_verb(&mut local.0,"redo",semio_plugin::artifact_app_laws::meta("local").instance_id,semio_plugin::artifact_app_laws::fixture_mounted_policy(),&mut semio_plugin::artifact_app_laws::fixture_identity(),local.1.cx()).await;energy_history_relay(&mut resumed_probe,&mut remote_probe,&mut remote).await;assert_eq!(model_value(&local.snapshot().unwrap()),model_value(&remote.snapshot().unwrap()));
 history_edit(&mut local,"historyEditBegin",vec![("mutationId",DslValue::String(edited))]).await;history_edit(&mut local,"historyEditInput",vec![("path",DslValue::String("/newLatitudeDeg".into())),("value",DslValue::float(peer["revisedLatitude"].as_f64().unwrap()))]).await;history_edit(&mut local,"historyEditAccept",Vec::new()).await;pump_time_travel(&mut local,|stage|stage!=Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;assert_eq!(local.snapshot().unwrap().model.read().site.latitude_deg,peer["localLatitude"].as_f64().unwrap());history_edit(&mut local,"historyEditFinalize",Vec::new()).await;history_edit(&mut local,"historyEditCommit",vec![("choice",DslValue::String("overwrite".into()))]).await;pump_time_travel(&mut local,|stage|stage.is_none()).await;energy_history_relay(&mut resumed_probe,&mut remote_probe,&mut remote).await;
 let head_snapshot=local.snapshot().unwrap();assert_eq!(model_value(&head_snapshot),model_value(&remote.snapshot().unwrap()));let head=head_snapshot.model.read();assert_eq!((head.name.as_str(),head.site.longitude_deg,head.site.latitude_deg),(peer["expected"]["name"].as_str().unwrap(),peer["expected"]["longitude"].as_f64().unwrap(),peer["expected"]["latitude"].as_f64().unwrap()));
 drop((local_probe,resumed_probe,remote_probe));close(local);close(remote);
}


include!("../✏️direct-editing-laws/🦀️.rs");

/// 🧵️ THE dispatch law: every declared verb must reach this editor's own reducer. A domain fault
/// (`mutation.target-missing` for an id absent from the empty default document,
/// `app.command.kind-unavailable` for a vocabulary group still landing, or an `energy.session.*`
/// rejection for a session verb with no live run) is a PASS — it proves the command was
/// constructed, admitted and reduced. Any `interactive-job.*` code is a FAIL: it means the verb
/// never reached the app at all (missing factory, missing proof, unsupported publication lane,
/// unclassified action).
#[semio_framework_async_macros::async_test]
async fn every_declared_verb_dispatches_without_an_interactive_job_fault() {
    use semio_plugin::PluginApp as _;
    use semio_plugin::{effective_action_args, DslValue};
    let definition = create_energy_model_editor();
    let mut app = dispatchable_app().await;
    let mut reached = 0;
    for tool_id in ENERGY_MODEL_RETAINED_TOOL_IDS {
        let declared_args = definition.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&definition, window)).find(|action| action.id == *tool_id).map(|action| action.args.clone()).or_else(|| definition.commands.iter().find(|command| command.id == *tool_id).map(|command| command.args.clone())).unwrap_or_else(|| panic!("verb {tool_id} is declared on no window kind and no command list"));
        let staged = effective_action_args(&declared_args, &DslValue::Object(Vec::new()), None);
        match semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, tool_id, Some(staged), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await {
            Ok(_) => reached += 1,
            Err(failure) => {
                let code = failure.primary_fault().map(|fault| fault.code.0.as_str().to_string()).unwrap_or_default();
                assert!(!code.starts_with("interactive-job."), "action {tool_id} never reached the app: {code} — {}", failure.primary.message());
                reached += 1;
            }
        }
    }
    assert_eq!(reached, ENERGY_MODEL_RETAINED_TOOL_IDS.len());
    let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}

/// 🧵️ The positive half of the law: a verb addressing real document state dispatches with NO
/// fault at all, and the operation is genuinely admitted — either the reduction published its
/// mutations inline or the retained tool operation is now live on the app.
#[semio_framework_async_macros::async_test]
async fn renaming_the_model_dispatches_cleanly_through_the_real_action_route() {
    use semio_plugin::DslValue;
    use semio_plugin::PluginApp as _;
    let mut app = dispatchable_app().await;
    let args = DslValue::Object(vec![("id".to_string(), DslValue::String("name".to_string())), ("value".to_string(), DslValue::String("BESTEST 600".to_string()))]);
    let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, SET_NODE_ACTION_ID, Some(args.clone()), &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("set-node dispatches without a fault");
    assert!(!result.mutations.is_empty() || app.has_pending_typed_operations(), "the rename neither published nor retained an operation");
    let _ = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}

/// ⚖️ LAW (W3-T2-CONTROLS): an inspector slider press is ONE tool transaction — the ticks leave the committed model
/// alone, the release lands one edit whose row carries the press's `TransactionRef` and the absolute `change-site-latitude`
/// leaf; a cancelled press leaves zero trace and two presses are two transactions.
#[semio_framework_async_macros::async_test]
async fn a_site_slider_press_is_one_transaction_and_a_cancel_leaves_zero_trace() {
    let mut app = dispatchable_app().await;
    let (before, rows) = (latitude(&app), transaction_rows(&mut app).await.len());
    slide_site(&mut app, press(10.0, "site.latitude:1", false)).await;
    slide_site(&mut app, press(20.0, "site.latitude:1", false)).await;
    assert_eq!(latitude(&app), before, "ticks never touch the committed model");
    slide_site(&mut app, press(30.0, "site.latitude:1", true)).await;
    assert_eq!(latitude(&app), 30.0);
    let after = transaction_rows(&mut app).await;
    assert_eq!(after.len(), rows + 1, "one press, one row");
    let first = after.iter().max_by_key(|entry| entry.seq).and_then(|entry| entry.transaction.clone()).expect("the press is a tool transaction");
    assert!(first.tool.ends_with(&format!("#{SET_SITE_ACTION_ID}")), "{first:?}");
    slide_site(&mut app, press(40.0, "site.latitude:2", false)).await;
    slide_site(&mut app, vec![("gesture", semio_plugin::DslValue::String("site.latitude:2".into())), ("abort", semio_plugin::DslValue::String("blur".into()))]).await;
    assert_eq!((latitude(&app), transaction_rows(&mut app).await.len()), (30.0, rows + 1), "a cancelled press leaves zero trace");
    slide_site(&mut app, press(45.0, "site.latitude:3", true)).await;
    let last = transaction_rows(&mut app).await.into_iter().max_by_key(|entry| entry.seq).and_then(|entry| entry.transaction).expect("the second press is a transaction");
    assert_ne!(last.id, first.id, "two presses, two transactions");
    assert_eq!(latitude(&app), 45.0);
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}

/// ⚖️ LAW (W3-T2-CONTROLS, design §13.1): time travel edits the slider press's committed VALUE — the absolute
/// `change-site-latitude` leaf superseded with another latitude replays the downstream rename, and the overwrite leaves exactly
/// the head a fresh run of the edited press and the rename reaches.
#[semio_framework_async_macros::async_test]
async fn a_committed_site_press_edited_in_history_replays_downstream() {
    use semio_plugin::{DslValue, PluginApp as _};
    let mut app = dispatchable_app().await;
    slide_site(&mut app, press(30.0, "site.latitude:4", true)).await;
    let edited = transaction_rows(&mut app).await.into_iter().max_by_key(|entry| entry.seq).and_then(|row| row.mutations.first().map(|mutation| mutation.mutation_id.clone())).expect("the press's mutation");
    rename(&mut app, "Edited downstream").await;
    history_edit(&mut app, "historyEditBegin", vec![("mutationId", DslValue::String(edited))]).await;
    history_edit(&mut app, "historyEditInput", vec![("path", DslValue::String("/newLatitudeDeg".into())), ("value", DslValue::float(15.0))]).await;
    history_edit(&mut app, "historyEditAccept", Vec::new()).await;
    pump_time_travel(&mut app, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    let status = app.history_snapshot().await.expect("history").time_travel.expect("a live session");
    assert_eq!((status.stage, status.blocking), (semio_framework::kernel::HistoryTimeTravelStage::Reviewing, false), "{status:?}");
    assert_eq!(latitude(&app), 30.0, "reviewing never touches the committed model");
    history_edit(&mut app, "historyEditFinalize", Vec::new()).await;
    history_edit(&mut app, "historyEditCommit", vec![("choice", DslValue::String("overwrite".into()))]).await;
    pump_time_travel(&mut app, |stage| stage.is_none()).await;
    let edited_head = app.snapshot().expect("edited head");
    let edited = edited_head.model.read();
    assert_eq!((edited.site.latitude_deg, edited.name.as_str()), (15.0, "Edited downstream"), "the overwrite folds the edited latitude under the replayed rename");
    let mut fresh = dispatchable_app().await;
    slide_site(&mut fresh, press(15.0, "site.latitude:5", true)).await;
    rename(&mut fresh, "Edited downstream").await;
    assert_eq!(model_value(&edited_head), model_value(&fresh.snapshot().expect("fresh head")), "the edited log equals a fresh run of the edited press");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut fresh.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), fresh.1.cx()).expect("original caller paid app close");
}

/// ⚖️ LAW (design §13.1, field-granular site leaves): time travel edits an EARLIER press while a later press of ANOTHER
/// site field exists — the edited latitude and the later longitude both survive the replay and the overwrite, because
/// each press committed only its own field (`change-site-latitude`, `change-site-longitude`), never the whole site.
#[semio_framework_async_macros::async_test]
async fn a_history_edit_of_an_earlier_site_press_keeps_a_later_press_of_another_field() {
    use semio_plugin::{DslValue, PluginApp as _};
    let mut app = dispatchable_app().await;
    slide_site_field(&mut app, "latitudeDeg", press(30.0, "site.latitude:6", true)).await;
    let edited = transaction_rows(&mut app).await.into_iter().max_by_key(|entry| entry.seq).and_then(|row| row.mutations.first().map(|mutation| mutation.mutation_id.clone())).expect("the latitude press's mutation");
    slide_site_field(&mut app, "longitudeDeg", press(50.0, "site.longitude:1", true)).await;
    let projection = app.snapshot().expect("projection");
    let site = projection.model.read().site;
    assert_eq!((site.latitude_deg, site.longitude_deg), (30.0, 50.0));
    history_edit(&mut app, "historyEditBegin", vec![("mutationId", DslValue::String(edited))]).await;
    history_edit(&mut app, "historyEditInput", vec![("path", DslValue::String("/newLatitudeDeg".into())), ("value", DslValue::float(15.0))]).await;
    history_edit(&mut app, "historyEditAccept", Vec::new()).await;
    pump_time_travel(&mut app, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    let status = app.history_snapshot().await.expect("history").time_travel.expect("a live session");
    assert_eq!((status.stage, status.blocking), (semio_framework::kernel::HistoryTimeTravelStage::Reviewing, false), "{status:?}");
    history_edit(&mut app, "historyEditFinalize", Vec::new()).await;
    history_edit(&mut app, "historyEditCommit", vec![("choice", DslValue::String("overwrite".into()))]).await;
    pump_time_travel(&mut app, |stage| stage.is_none()).await;
    let edited_head = app.snapshot().expect("edited head");
    let site = edited_head.model.read().site;
    assert_eq!((site.latitude_deg, site.longitude_deg), (15.0, 50.0), "the edited latitude and the later longitude both survive the replay");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}

/// ⚖️ LAW (design §20.1): a config control is a press on the config lanes too — its ticks are held as the provisional
/// config (rendered, never published), the release publishes ONE config edit, a cancelled press publishes nothing, and
/// no config edit is ever a history row or a mutation row — observed over ALL rows, never an edit-linked subset (design
/// §20.13); the same holds for a window-config press (the 3d window's camera).
#[semio_framework_async_macros::async_test]
async fn a_config_press_is_one_config_edit_a_cancel_is_none_and_neither_is_a_history_row() {
    use semio_plugin::DslValue;
    let mut app = dispatchable_app().await;
    let rows = history_rows_and_mutations(&mut app).await;
    let settings = |warmup: u32| vec![("zoneTimestepMinutes", DslValue::float(60.0)), ("systemTimestepMinutes", DslValue::float(60.0)), ("warmupDays", DslValue::float(f64::from(warmup)))];
    let (generation, _) = app.config_generations(model_window::WINDOW_KIND_ID, "window-1");
    for (warmup, commit) in [(10, false), (12, false)] {
        press_in_window(&mut app, simulation::SET_SETTINGS_ACTION_ID, [settings(warmup), gesture_args("settings.warmup:1", Some(commit))].concat()).await;
    }
    assert_eq!(app.config_generations(model_window::WINDOW_KIND_ID, "window-1").0, generation, "ticks publish no config edit");
    assert_eq!(app.rendered_config().warmup_days, 12, "the provisional config renders the press");
    press_in_window(&mut app, simulation::SET_SETTINGS_ACTION_ID, [settings(14), gesture_args("settings.warmup:1", Some(true))].concat()).await;
    assert_eq!(app.config_generations(model_window::WINDOW_KIND_ID, "window-1").0, generation + 1, "the release publishes ONE config edit");
    assert_eq!(app.rendered_config().warmup_days, 14);
    press_in_window(&mut app, simulation::SET_SETTINGS_ACTION_ID, [settings(30), gesture_args("settings.warmup:2", Some(false))].concat()).await;
    assert_eq!(app.rendered_config().warmup_days, 30);
    press_in_window(&mut app, simulation::SET_SETTINGS_ACTION_ID, gesture_args("settings.warmup:2", None)).await;
    assert_eq!((app.config_generations(model_window::WINDOW_KIND_ID, "window-1").0, app.rendered_config().warmup_days), (generation + 1, 14), "a cancelled press publishes nothing");
    let camera = |x: f64| vec![("camera", DslValue::Object(vec![("position".into(), DslValue::Array(vec![DslValue::float(x), DslValue::float(-9.0), DslValue::float(7.5)])), ("target".into(), DslValue::Array(vec![DslValue::float(4.0), DslValue::float(3.0), DslValue::float(1.35)])), ("zoom".into(), DslValue::float(1.0))]))];
    press_in_window(&mut app, model_window::SET_CAMERA_ACTION_ID, camera(1.0)).await;
    let window = app.config_generations(model_window::WINDOW_KIND_ID, "window-1").1.expect("the camera opened the window's config partition");
    for x in [2.0, 3.0] {
        press_in_window(&mut app, model_window::SET_CAMERA_ACTION_ID, [camera(x), gesture_args("camera:1", Some(false))].concat()).await;
    }
    assert_eq!(app.config_generations(model_window::WINDOW_KIND_ID, "window-1").1, Some(window), "window-config ticks publish nothing");
    press_in_window(&mut app, model_window::SET_CAMERA_ACTION_ID, [camera(4.0), gesture_args("camera:1", Some(true))].concat()).await;
    assert_eq!(app.config_generations(model_window::WINDOW_KIND_ID, "window-1").1, Some(window + 1), "the release publishes ONE window-config edit");
    press_in_window(&mut app, model_window::SET_CAMERA_ACTION_ID, [camera(5.0), gesture_args("camera:2", Some(false))].concat()).await;
    press_in_window(&mut app, model_window::SET_CAMERA_ACTION_ID, gesture_args("camera:2", None)).await;
    assert_eq!(app.config_generations(model_window::WINDOW_KIND_ID, "window-1").1, Some(window + 1), "a cancelled window-config press publishes nothing");
    assert_eq!(history_rows_and_mutations(&mut app).await, rows, "config edits are never history rows nor mutation rows");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}

#[semio_framework_async_macros::async_test]
async fn the_simulation_is_driven_by_the_framework_tool_run_actions_and_chords_only() {
    let fixture = run_fixture();
    let def = definition();
    let tool = def.tools.iter().find(|tool| tool.id == tools::simulation::TOOL_ID).expect("the energy simulation tool is declared");
    assert!(tool.run.as_ref().is_some_and(|run| !run.mutating), "the simulation run is declared read-only");
    assert!(def.modes.iter().all(|mode| mode.tools.iter().any(|tool| tool.as_str() == tools::simulation::TOOL_ID)));
    for (action, chord) in fixture["lifecycle"]["reservedChords"].as_object().unwrap() {
        let binding = def.keybindings.iter().find(|binding| binding.keys == chord.as_str().unwrap()).unwrap_or_else(|| panic!("chord {chord} is bound"));
        assert_eq!(&binding.action.action, action, "chord {chord} drives the framework action");
    }
    for removed in fixture["lifecycle"]["removedActions"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()) {
        assert!(!ENERGY_MODEL_RETAINED_TOOL_IDS.contains(&removed), "{removed} is still a retained tool");
        assert!(def.window_kinds.iter().flat_map(|window| semio_framework::window_kind_actions(&def, window)).all(|action| action.id != removed) && def.commands.iter().all(|command| command.id != removed), "{removed} is still declared");
        assert!(<EnergyModelEditor as ArtifactEditor>::command_from_action(removed, &mut None, &mut None).is_err(), "{removed} still resolves to a command");
    }
}

/// 🏁️ A read-only run has nothing to review or publish, so the framework finalizes it as soon as its job
/// completes; the final tier readout stays in the run's steps and the document never changes.
#[semio_framework_async_macros::async_test]
async fn a_completed_simulation_run_finalizes_without_changing_the_document_or_history() {
    let fixture = run_fixture();
    let expected = &fixture["lifecycle"]["finalize"];
    let mut app = simulation_app().await;
    let before = durable(&mut app).await;
    start(&mut app).await;
    pump_state(&mut app, "run finalizes", expected["state"].as_str().unwrap()).await;
    let run = presence(&app).expect("finalized run");
    assert_eq!((run.completed, run.total), (fixture["fuel"]["ticksBeforeSettle"].as_u64().unwrap(), Some(fixture["fuel"]["ticksBeforeSettle"].as_u64().unwrap())));
    let window = render_text(&mut app, simulation::BODY_KEY).await;
    assert!(window.contains("The final result is accepted"), "the window reads the finalized run from the framework: {window}");
    let panel = render_text(&mut app, semio_plugin::FRAMEWORK_TOOL_RUN_BODY_KEY).await;
    assert!(panel.contains("Final: "), "the final quality tier readout is published into the run steps: {panel}");
    let arguments = run_arguments(&mut app).await;
    let output = run_action(&mut app, semio_framework_tool_run::TOOL_RUN_FINALIZE_ACTION_ID, arguments).await;
    assert!(output.get("rejected").is_some(), "a finalized run accepts no second finalize");
    let after = durable(&mut app).await;
    assert_eq!(expected["documentPackUnchanged"].as_bool(), Some(before.0 == after.0 && before.1 == after.1), "finalizing a read-only run publishes no document edit");
    assert_eq!(expected["historyUnchanged"].as_bool(), Some(before.2 == after.2), "finalizing a read-only run adds no undo entry");
    close(app);
}

#[semio_framework_async_macros::async_test]
async fn aborting_a_simulation_run_leaves_the_document_byte_identical() {
    let fixture = run_fixture();
    let expected = &fixture["lifecycle"]["abort"];
    let mut app = simulation_app().await;
    let before = durable(&mut app).await;
    start(&mut app).await;
    pump_presence(&mut app, "first timesteps", |run| run.completed > 0).await;
    let arguments = run_arguments(&mut app).await;
    let output = run_action(&mut app, semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, arguments).await;
    assert_eq!(output.get("toolRun").and_then(semio_plugin::DslValue::as_str), Some("closeJob"));
    pump_state(&mut app, "abort settles", expected["state"].as_str().unwrap()).await;
    let after = durable(&mut app).await;
    assert_eq!(expected["documentPackUnchanged"].as_bool(), Some(before.0 == after.0 && before.1 == after.1), "abort leaves the document byte-identical");
    assert_eq!(expected["historyUnchanged"].as_bool(), Some(before.2 == after.2), "abort leaves no history trace");
    assert!(render_text(&mut app, simulation::BODY_KEY).await.contains("No result was accepted"));
    close(app);
}

#[semio_framework_async_macros::async_test]
async fn a_paused_simulation_run_steps_exactly_one_timestep_per_step() {
    let fixture = run_fixture();
    let mut app = simulation_app().await;
    start(&mut app).await;
    pump_presence(&mut app, "first timesteps", |run| run.completed > 0).await;
    let arguments = run_arguments(&mut app).await;
    assert_eq!(run_action(&mut app, semio_framework_tool_run::TOOL_RUN_PAUSE_ACTION_ID, arguments).await.get("toolRun").and_then(semio_plugin::DslValue::as_str), Some("stopScheduling"));
    pump_state(&mut app, "pause settles", "paused").await;
    let mut completed = presence(&app).expect("paused run").completed;
    for _ in 0..3 {
        let arguments = run_arguments(&mut app).await;
        assert_eq!(run_action(&mut app, semio_framework_tool_run::TOOL_RUN_STEP_ACTION_ID, arguments).await.get("toolRun").and_then(semio_plugin::DslValue::as_str), Some("driveOneUnit"));
        pump_state(&mut app, "single step settles", "paused").await;
        let after = presence(&app).expect("paused run").completed;
        assert_eq!(after - completed, fixture["fuel"]["completedAdvancePerTick"].as_u64().unwrap(), "one step computes exactly one timestep");
        completed = after;
    }
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, arguments).await;
    pump_state(&mut app, "abort settles", "aborted").await;
    close(app);
}

#[semio_framework_async_macros::async_test]
async fn changing_the_simulation_settings_restarts_a_live_run_in_its_next_generation() {
    use semio_plugin::DslValue;
    let mut app = simulation_app().await;
    start(&mut app).await;
    pump_presence(&mut app, "first timesteps", |run| run.completed > 1).await;
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_PAUSE_ACTION_ID, arguments).await;
    pump_state(&mut app, "pause settles", "paused").await;
    let generation = run_arguments(&mut app).await[1].1.clone();
    run_action(&mut app, simulation::SET_SETTINGS_ACTION_ID, vec![("zoneTimestepMinutes".into(), DslValue::String("30".into())), ("systemTimestepMinutes".into(), DslValue::String("30".into())), ("warmupDays".into(), DslValue::String("1".into()))]).await;
    settle(&mut app).await;
    assert!(render_text(&mut app, simulation::BODY_KEY).await.contains("Zone timestep: 30 min"), "the settings reach the config store");
    let mut arguments = run_arguments(&mut app).await;
    for _ in 0..256 {
        if arguments[1].1 != generation {
            break;
        }
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("reconfigure turn");
        arguments = run_arguments(&mut app).await;
    }
    assert_ne!(arguments[1].1, generation, "a settings change moves the run to its next generation");
    assert_eq!(state_of(&app), Some("paused"), "reconfigure keeps the paused state");
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_STEP_ACTION_ID, arguments).await;
    pump_state(&mut app, "restarted step settles", "paused").await;
    assert_eq!(presence(&app).expect("restarted run").completed, 1, "reconfigure: restart recomputes from the first timestep");
    let arguments = run_arguments(&mut app).await;
    run_action(&mut app, semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, arguments).await;
    pump_state(&mut app, "abort settles", "aborted").await;
    close(app);
}

/// ⚖️ LAW: every declared chord uses canonical key tokens — `ShellHost` compares the last `+`
/// segment to `event.key` verbatim, so `mod+period` is a dead chord (`event.key` is `"."`).
#[semio_framework_async_macros::async_test]
async fn every_keybinding_uses_canonical_punctuation_key_tokens() {
    const FORBIDDEN: &[&str] = &["period", "comma", "slash", "minus", "equal", "semicolon", "quote", "backquote", "bracketleft", "bracketright", "backslash"];
    let def = definition();
    for binding in &def.keybindings {
        for chord in binding.keys.split(',') {
            let key = chord.trim().split('+').last().unwrap_or("").to_lowercase();
            assert!(!FORBIDDEN.iter().any(|name| *name == key), "dead chord token `{key}` in `{binding}`", binding = binding.keys);
        }
    }
    let abort = def.keybindings.iter().find(|binding| binding.keys == "mod+.").expect("the abort chord is bound");
    assert_eq!(abort.action.action, semio_framework_tool_run::TOOL_RUN_ABORT_ACTION_ID, "mod+. aborts the framework tool run, never a plugin verb");
}

#[semio_framework_async_macros::async_test]
async fn a_command_round_trips_through_its_own_text_and_binary_codec() {
    use protocol::{OpBinary as _, OpText as _};
    let command = EnergyModelEditorCommand::RenameZone { zone: 7, new_name: "Kitchen".into() };
    assert_eq!(EnergyModelEditorCommand::parse_op(&command.print_op()).expect("text round trip"), command);
    assert_eq!(EnergyModelEditorCommand::decode_op(&command.encode_op().expect("encode")).expect("binary round trip"), command);
}

//#region 🎨️RecolourLaw
/// 🎨️ Every `UiDirtyScope` the app has owed since the last drain, the way the shell reads them
/// (`PluginApp::take_typed_operation_ui_scope`). Draining matters: the ledger only pushes a new scope
/// when the outbox is EMPTY (`flush_tool_run_ui_dirty`), so a test that never drains sees exactly one.
fn drain_ui_scopes(app: &mut EnergyEditorApp, into: &mut Vec<semio_framework::kernel::UiDirtyScope>) {
    use semio_plugin::PluginApp as _;
    while let Some(scope) = app.take_typed_operation_ui_scope() {
        into.push(scope);
    }
}

fn scope_covers(scope: &semio_framework::kernel::UiDirtyScope, body_key: &str) -> bool {
    match scope {
        semio_framework::kernel::UiDirtyScope::Full => true,
        semio_framework::kernel::UiDirtyScope::None => false,
        semio_framework::kernel::UiDirtyScope::Partial { window_bodies, .. } => window_bodies.iter().any(|body| body == body_key),
    }
}

/// 🎨️ The ramp stop indices the projected 3d body actually paints, read out of the scene's per-vertex
/// colour arrays. The mesh lane rounds its channels (the projection prints `0.839,0.812,0.769`), and
/// the lane is chunked across `dataAttributes` keys, so a stop counts as present when each of its
/// three channels appears at ANY of the precisions the projection may have written it at — never at
/// one fixed precision, which would silently miss a painted band and make this law vacuous.
fn painted_bands(body: &str) -> std::collections::BTreeSet<usize> {
    fn channel_present(body: &str, channel: f64) -> bool {
        [format!("{channel:.3}"), format!("{channel:.4}"), format!("{channel:.5}"), format!("{channel}")].iter().any(|text| body.contains(text.as_str()))
    }
    crate::editor_results::legend_bands().iter().enumerate().filter(|(_, hex)| crate::editor_results::hex_to_rgb01(hex).iter().all(|channel| channel_present(body, *channel))).map(|(index, _)| index).collect()
}

/// 🎨️ THE recolour law (W1-D §10). Every hop between the kernel accumulator and a painted surface is
/// unit-tested in isolation; this is the only law that drives the WHOLE chain through the route the
/// shell uses — `toolRunStart` → the framework ledger's tick ingest → `ArtifactView::tool_run()` →
/// `surface_colors` → the World3d scene's per-vertex colours — and so the
/// only one that can catch the payload being dropped in the middle of it.
///
/// It exists because the browser timeline (`🗑️generated/energy-results-w5/timeline.txt`) recorded
/// exactly that: the meshes recoloured while the run ticked and snapped back BYTE-IDENTICAL to the
/// pre-run scene at `Finalized`. The cause was framework-side — the post-finalize
/// `ToolRunEffect::ReleaseProvisional` path called `discard_provisional()`, which clears
/// `ToolRunEntry::payload` along with the provisional ops. A read-only run's payload IS its result, so
/// that path now calls `release_provisional(true)`.
#[semio_framework_async_macros::async_test]
async fn a_finalized_simulation_run_recolours_the_three_d_model_window() {
    use semio_plugin::PluginApp as _;
    use crate::editor_config::ResultField;

    let def = definition();
    let declared = crate::session::energy_simulation_run_definition().windows;
    assert!(!declared.is_empty(), "the run declares no windows, so no tick can mark a body dirty");
    for window_kind_id in &declared {
        assert!(def.window_kinds.iter().any(|kind| &kind.id == window_kind_id), "the run declares window kind {window_kind_id}, which this editor never registers — the driver drops it and the body never redraws on a tick");
    }
    assert!(declared.iter().any(|id| id == model_window::WINDOW_KIND_ID));
    assert_eq!(def.window_kinds.iter().find(|kind| kind.id == model_window::WINDOW_KIND_ID).expect("the 3d window kind").body_key, model_window::BODY_KEY);

    let mut app = simulation_app().await;
    let mut scopes = Vec::new();
    drain_ui_scopes(&mut app, &mut scopes);
    scopes.clear();

    let before = render_text(&mut app, model_window::BODY_KEY).await;
    assert!(!before.contains("kWh"), "there is no run yet, so there is no legend");
    assert!(painted_bands(&before).len() < 2, "the unpainted scene must not already look like a results overlay");

    start(&mut app).await;

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(600);
    let mut painted_while_running = std::collections::BTreeSet::new();
    let mut live_caption = false;
    while std::time::Instant::now() < deadline && state_of(&app) != Some("finalized") {
        let running = matches!(state_of(&app), Some("starting" | "running"));
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("driver turn");
        drain_ui_scopes(&mut app, &mut scopes);
        if running && scopes.iter().any(|scope| scope_covers(scope, model_window::BODY_KEY)) && painted_while_running.len() < 2 {
            let live = render_text(&mut app, model_window::BODY_KEY).await;
            live_caption |= live.contains("kWh");
            let bands = painted_bands(&live);
            if bands.len() > painted_while_running.len() {
                painted_while_running = bands;
            }
        }
    }
    assert_eq!(state_of(&app), Some("finalized"), "the run never finalized");

    assert!(scopes.iter().any(|scope| scope_covers(scope, model_window::BODY_KEY)), "no dirty scope during the run covered {}: {scopes:?}", model_window::BODY_KEY);

    let after = render_text(&mut app, model_window::BODY_KEY).await;
    assert!(after.contains("kWh"), "the FINALIZED run left no legend caption in the 3d body — `ToolRunView::payload` was cleared on finalize, or the body never re-rendered. Body: {}", &after[..after.len().min(1500)]);
    assert!(ResultField::ALL.iter().any(|field| after.contains(field.label())), "the caption names no published result field");
    assert_ne!(after, before, "the finalized body is byte-identical to the pre-run body: nothing was recoloured");
    assert!(live_caption, "the caption never appeared WHILE the run was live, only after it finalized");

    let bands = painted_bands(&after);
    assert!(bands.len() >= 2, "every surface landed on the same ramp band after finalize ({bands:?}) — the colour map is unreadable. Body: {}", &after[..after.len().min(1500)]);
    assert!(painted_while_running.len() >= 2, "every surface landed on the same ramp band WHILE the run was live ({painted_while_running:?}) — the mid-run payload is the all-zero pre-run map");

    close(app);
}
//#endregion 🎨️RecolourLaw

async fn multi_edit_dispatch(app: &mut EnergyEditorApp, verb: &str, args: Option<semio_plugin::DslValue>) {
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, verb, args, &semio_plugin::artifact_app_laws::meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{verb}: {fault:?}"));
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::artifact_app_laws::fixture_mounted_policy(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{verb} did not settle: {fault:?}"));
}

fn multipliers(app: &EnergyEditorApp) -> Vec<u32> {
    plain_model(&app.snapshot().expect("projection")).zones.iter().map(|zone| zone.multiplier).collect()
}

/// ⚖️ LAW: through the real action route the selection edit is one history row, and one undo restores every row.
#[semio_framework_async_macros::async_test]
async fn a_dispatched_selection_edit_is_one_history_row_and_one_undo() {
    use semio_plugin::DslValue;
    let object = |entries: Vec<(&str, DslValue)>| Some(DslValue::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect()));
    let text = |value: &str| DslValue::String(value.to_string());
    let mut app = dispatchable_app().await;
    for name in ["North", "South"] {
        multi_edit_dispatch(&mut app, CREATE_ZONE_ACTION_ID, object(vec![("name", text(name)), ("volumeM3", DslValue::float(50.0))])).await;
    }
    let zones: Vec<u32> = plain_model(&app.snapshot().expect("projection")).zones.iter().map(|zone| zone.id.0).collect();
    let targets = serde_json::Value::Array(zones.iter().map(|id| serde_json::json!({ "granularity": "zone", "id": id.to_string() })).collect()).to_string();
    multi_edit_dispatch(&mut app, "interactionSelect", object(vec![("domainId", text(ENERGY_MODEL_INTERACTION_DOMAIN)), ("merge", text("replace")), ("method", text("pick")), ("targets", text(&targets))])).await;
    let rows = transaction_rows(&mut app).await.len();
    multi_edit_dispatch(&mut app, SET_ZONE_PROPERTY_ACTION_ID, object(vec![("zone", DslValue::uint(u64::from(zones[0]))), ("property", text("multiplier")), ("value", text("3"))])).await;
    assert_eq!(multipliers(&app), vec![3, 3]);
    assert_eq!(transaction_rows(&mut app).await.len(), rows + 1, "one edit, one row");
    multi_edit_dispatch(&mut app, "undo", None).await;
    assert_eq!(multipliers(&app), vec![1, 1], "one undo restores both");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::artifact_app_laws::fixture_mounted_policy(), app.1.cx()).expect("original caller paid app close");
}

/// 🧪️ The load effect is a genesis document, not an edit: its pack decodes back to exactly the
/// snapshot that went in, so the host's `ArtifactStore::reset` installs the loaded model itself
/// rather than a projection of it.
#[semio_framework_async_macros::async_test]
async fn the_load_document_effect_carries_the_model_it_was_given() {
    let mut model = semio_s_plugin_energy_engine_model::Model { name: "BESTEST 900".into(), version: "1".into(), ..semio_s_plugin_energy_engine_model::Model::default() };
    model.zones.push(semio_s_plugin_energy_engine_model::Zone { id: semio_s_plugin_energy_engine_model::EntityId(1), name: "Zone 1".into(), volume_m3: 129.6, multiplier: 1, conditioned: true, part_of_total_floor_area: true });
    let model_snapshot = EnergyModelSnapshot::from_model(&model).expect("admissible model");
    let files = document_files(model_snapshot).await;
    let (pack, spr) = (files.pack, files.spr);
    assert!(!spr.is_empty(), "the genesis envelope must still print an spr");
    let loaded = <EnergyModelSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("the emitted pack decodes");
    assert_eq!(model_value(&loaded), plain_value(&model));
    assert_eq!(loaded.schema.get().as_str(), ENERGY_MODEL_DOCUMENT_SCHEMA);
}


semio_plugin::history_edit_acceptance_law!("energy", EnergyModelEditor, energy_model_manifest_for_tests, "../..");


mod inspector_verb_integration {
    use super::*;
    use semio_s_plugin_energy_engine_model::{EntityId, OutsideBoundary};

    fn inspector_model() -> semio_s_plugin_energy_engine_model::Model {
        semio_s_artifact_energy_model_examples::demo::model()
    }
    fn emitted_kinds(snapshot: &EnergyModelSnapshot, command: &EnergyModelEditorCommand) -> Vec<String> {
        use protocol::SemanticMutation as _;
        semio_plugin::artifact_app_laws::reduce_editor_command::<EnergyModelEditor>(command, snapshot).expect("the verb reduces").artifact_mutations.iter().map(|mutation| mutation.semantics().kind.to_string()).collect()
    }
    fn refusal(snapshot: &EnergyModelSnapshot, command: &EnergyModelEditorCommand) -> String {
        semio_plugin::artifact_app_laws::reduce_editor_command::<EnergyModelEditor>(command, snapshot).err().expect("the verb refuses").code.0.as_str().to_string()
    }
    fn applied(snapshot: &EnergyModelSnapshot, command: &EnergyModelEditorCommand) -> semio_s_plugin_energy_engine_model::Model {
        use protocol::{Mutation as _, ColdMutation as _};
        let emit = semio_plugin::artifact_app_laws::reduce_editor_command::<EnergyModelEditor>(command, snapshot).expect("document verb reduces");
        let mut next = snapshot.clone();
        for mutation in &emit.artifact_mutations {
            next = protocol::apply_diff_cold(mutation.diff(&next).diff(), &next).expect("diff applies");
        }
        plain_model(&next)
    }

fn fenestration_property(fenestration: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetFenestrationProperty { fenestration, property: property.into(), value: value.into() }
}

fn surface_property(surface: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetSurfaceProperty { surface, property: property.into(), value: value.into(), partner_surface: 0 }
}

fn zone_property(zone: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetZoneProperty { zone, property: property.into(), value: value.into() }
}

fn glazing_property(material: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetGlazingMaterialProperty { material, property: property.into(), value: value.into() }
}

fn gas_property(material: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetGasMaterialProperty { material, property: property.into(), value: value.into() }
}

fn material_property(material: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetMaterialProperty { material, property: property.into(), value: value.into() }
}

fn construction_property(construction: u32, property: &str, value: &str) -> EnergyModelEditorCommand {
    EnergyModelEditorCommand::SetConstructionProperty { construction, property: property.into(), value: value.into() }
}

/// 🪟️ THE regression this ticket opened on: before `diff_fenestrations` existed, a window field edit
/// reduced cleanly and emitted NOTHING — `model_edit`'s probe copied the whole collection verbatim,
/// so neither a mutation nor a `kind-unavailable` fault ever reached the caller. A u-value edit must
/// now emit EXACTLY ONE `change-fenestration-u-value` and nothing else.
#[semio_framework_async_macros::async_test]
async fn a_window_u_value_edit_emits_exactly_one_granular_mutation() {
    let snapshot = snapshot_of(&inspector_model());
    let kinds = emitted_kinds(&snapshot, &fenestration_property(50, "uValueWM2K", "1.4"));
    assert_eq!(kinds, vec!["change-fenestration-u-value".to_string()], "a single field edit is a single granular step");
    let applied = applied(&snapshot, &fenestration_property(50, "uValueWM2K", "1.4"));
    let window = applied.fenestrations.iter().find(|window| window.id == EntityId(50)).expect("the window survives its own edit");
    assert!((window.u_value_w_m2k - 1.4).abs() < 1e-12, "the edit reaches the document");
}

/// 🪟️ Every fenestration field the inspector binds round-trips through its own granular kind.
#[semio_framework_async_macros::async_test]
async fn every_fenestration_property_round_trips_through_the_granular_vocabulary() {
    let snapshot = snapshot_of(&inspector_model());
    let cases: &[(&str, &str, &str)] = &[
        ("name", "South Left", "rename-fenestration"),
        ("uValueWM2K", "1.4", "change-fenestration-u-value"),
        ("shgc", "0.4", "change-fenestration-shgc"),
        ("vlt", "0.5", "change-fenestration-vlt"),
        ("areaM2", "5.5", "change-fenestration-area"),
        ("heightM", "1.7", "change-fenestration-height"),
        ("sillHeightM", "0.9", "change-fenestration-sill-height"),
        ("frameConductanceWK", "0.3", "change-fenestration-frame-conductance"),
        ("dividerConductanceWK", "0.2", "change-fenestration-divider-conductance"),
        ("overhangDepthM", "1.0", "change-fenestration-overhang-depth"),
        ("overhangOffsetM", "0.5", "change-fenestration-overhang-offset"),
        ("finDepthM", "0.8", "change-fenestration-fin-depth"),
        ("finOffsetM", "0.1", "change-fenestration-fin-offset"),
        ("glazingConstruction", "", "clear-fenestration-glazing-construction"),
        ("glazingConstruction", "30", "bind-fenestration-glazing-construction"),
    ];
    for (property, value, kind) in cases {
        let kinds = emitted_kinds(&snapshot, &fenestration_property(50, property, value));
        assert_eq!(kinds, vec![(*kind).to_string()], "property {property} must emit exactly {kind}");
    }
}

/// ⛔️ The refusal triple: an unknown property, an unparsable/out-of-range value, a missing entity.
#[semio_framework_async_macros::async_test]
async fn a_fenestration_property_verb_refuses_the_three_bad_payloads() {
    let snapshot = snapshot_of(&inspector_model());
    assert_eq!(refusal(&snapshot, &fenestration_property(50, "nonsense", "1.0")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &fenestration_property(50, "uValueWM2K", "warm")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &fenestration_property(50, "shgc", "1.5")), "app.command.invalid-payload", "a fraction outside 0..=1 is refused");
    assert_eq!(refusal(&snapshot, &fenestration_property(9_999, "uValueWM2K", "1.0")), "mutation.target-missing");
    assert_eq!(refusal(&snapshot, &fenestration_property(50, "glazingConstruction", "9999")), "mutation.target-missing", "a dangling glazing construction is refused");
}

/// 🔁️ Setting a field to the value it already holds opens no revision.
#[semio_framework_async_macros::async_test]
async fn an_unchanged_property_value_emits_nothing() {
    let model = inspector_model();
    let snapshot = snapshot_of(&model);
    let current = model.fenestrations.iter().find(|window| window.id == EntityId(50)).expect("window 50").u_value_w_m2k;
    assert!(emitted_kinds(&snapshot, &fenestration_property(50, "uValueWM2K", &current.to_string())).is_empty());
    let zone_volume = model.zones[0].volume_m3;
    assert!(emitted_kinds(&snapshot, &zone_property(1, "volumeM3", &zone_volume.to_string())).is_empty());
    assert!(emitted_kinds(&snapshot, &surface_property(40, "name", &model.surfaces[0].name.clone())).is_empty());
}

#[semio_framework_async_macros::async_test]
async fn every_surface_property_round_trips_through_the_granular_vocabulary() {
    let snapshot = snapshot_of(&inspector_model());
    let cases: &[(&str, &str, &str)] = &[
        ("name", "South Facade", "rename-surface"),
        ("class", "roof", "change-surface-class"),
        ("boundary", "adiabatic", "change-surface-boundary-condition"),
        ("construction", "32", "change-surface-construction"),
        ("sunExposed", "false", "change-surface-sun-exposed"),
        ("windExposed", "false", "change-surface-wind-exposed"),
        ("multiplier", "3", "change-surface-multiplier"),
    ];
    for (property, value, kind) in cases {
        assert_eq!(emitted_kinds(&snapshot, &surface_property(40, property, value)), vec![(*kind).to_string()], "property {property} must emit exactly {kind}");
    }
    let adiabatic = applied(&snapshot, &surface_property(40, "boundary", "adiabatic"));
    assert_eq!(adiabatic.surfaces[0].outside_boundary_condition, OutsideBoundary::Adiabatic);
}

/// 🚧️ An `Interzone` boundary needs its partner surface, and the partner has to exist — the union's
/// two payload halves are validated together before anything touches the document.
#[semio_framework_async_macros::async_test]
async fn an_interzone_boundary_carries_and_validates_its_partner_surface() {
    let snapshot = snapshot_of(&inspector_model());
    let paired = EnergyModelEditorCommand::SetSurfaceProperty { surface: 40, property: "boundary".into(), value: "interzone".into(), partner_surface: 42 };
    assert_eq!(emitted_kinds(&snapshot, &paired), vec!["change-surface-boundary-condition".to_string()]);
    assert_eq!(applied(&snapshot, &paired).surfaces[0].outside_boundary_condition, OutsideBoundary::Interzone(EntityId(42)));
    assert_eq!(refusal(&snapshot, &surface_property(40, "boundary", "interzone")), "app.command.invalid-payload", "an interzone boundary without a partner is refused");
    let dangling = EnergyModelEditorCommand::SetSurfaceProperty { surface: 40, property: "boundary".into(), value: "interzone".into(), partner_surface: 9_999 };
    assert_eq!(refusal(&snapshot, &dangling), "mutation.target-missing");
}

#[semio_framework_async_macros::async_test]
async fn a_surface_property_verb_refuses_the_three_bad_payloads() {
    let snapshot = snapshot_of(&inspector_model());
    assert_eq!(refusal(&snapshot, &surface_property(40, "nonsense", "x")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &surface_property(40, "class", "wall")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &surface_property(40, "multiplier", "0")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &surface_property(9_999, "name", "Ghost")), "mutation.target-missing");
    assert_eq!(refusal(&snapshot, &surface_property(40, "construction", "9999")), "mutation.target-missing");
}

#[semio_framework_async_macros::async_test]
async fn every_zone_property_round_trips_through_the_granular_vocabulary() {
    let snapshot = snapshot_of(&inspector_model());
    let cases: &[(&str, &str, &str)] = &[
        ("name", "Living", "rename-zone"),
        ("volumeM3", "200", "change-zone-volume"),
        ("multiplier", "2", "change-zone-multiplier"),
        ("conditioned", "false", "change-zone-conditioned"),
        ("partOfTotalFloorArea", "false", "change-zone-floor-area-participation"),
    ];
    for (property, value, kind) in cases {
        assert_eq!(emitted_kinds(&snapshot, &zone_property(1, property, value)), vec![(*kind).to_string()], "property {property} must emit exactly {kind}");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_zone_property_verb_refuses_the_three_bad_payloads() {
    let snapshot = snapshot_of(&inspector_model());
    assert_eq!(refusal(&snapshot, &zone_property(1, "nonsense", "x")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &zone_property(1, "volumeM3", "-4")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &zone_property(9_999, "name", "Ghost")), "mutation.target-missing");
}

/// 🧱️ A material rename and a thermostat's setpoint edit emit their own kinds, and restating a stored value emits nothing.
#[semio_framework_async_macros::async_test]
async fn the_material_and_thermostat_verbs_emit_only_their_own_kinds() {
    let snapshot = snapshot_of(&inspector_model());
    assert_eq!(emitted_kinds(&snapshot, &material_property(10, "name", "Cedar Siding")), vec!["rename-material".to_string()]);
    let stored = plain_model(&snapshot).materials[0].name.clone();
    assert!(emitted_kinds(&snapshot, &material_property(10, "name", &stored)).is_empty(), "restating the stored name is not an edit");
}

/// 🧊️ Lane A's glazing/gas mutation kinds landed, so the two catalogues are addressable end to end.
#[semio_framework_async_macros::async_test]
async fn every_glazing_and_gas_material_property_round_trips_through_the_granular_vocabulary() {
    let snapshot = snapshot_of(&inspector_model());
    let glazing: &[(&str, &str, &str)] = &[
        ("name", "Low-E Glass", "rename-glazing-material"),
        ("thicknessM", "0.006", "change-glazing-material-thickness"),
        ("conductivityWMK", "1.1", "change-glazing-material-conductivity"),
        ("solarTransmittance", "0.6", "change-glazing-material-solar-transmittance"),
        ("visibleTransmittance", "0.7", "change-glazing-material-visible-transmittance"),
        ("solarReflectanceFront", "0.18", "change-glazing-material-solar-reflectance-front"),
        ("solarReflectanceBack", "0.18", "change-glazing-material-solar-reflectance-back"),
        ("visibleReflectanceFront", "0.18", "change-glazing-material-visible-reflectance-front"),
        ("visibleReflectanceBack", "0.18", "change-glazing-material-visible-reflectance-back"),
        ("infraredTransmittance", "0.18", "change-glazing-material-infrared-transmittance"),
        ("infraredEmissivityFront", "0.1", "change-glazing-material-infrared-emissivity"),
        ("infraredEmissivityBack", "0.2", "change-glazing-material-infrared-emissivity"),
    ];
    for (property, value, kind) in glazing {
        assert_eq!(emitted_kinds(&snapshot, &glazing_property(22, property, value)), vec![(*kind).to_string()], "glazing property {property} must emit exactly {kind}");
    }
    let gases: &[(&str, &str, &str)] = &[("name", "Argon Gap".into(), "rename-gas-material"), ("thicknessM", "0.016", "change-gas-material-thickness"), ("gas", "argon", "change-gas-material-gas")];
    for (property, value, kind) in gases {
        assert_eq!(emitted_kinds(&snapshot, &gas_property(23, property, value)), vec![(*kind).to_string()], "gas property {property} must emit exactly {kind}");
    }
    assert_eq!(applied(&snapshot, &gas_property(23, "gas", "krypton")).gas_materials[0].gas, semio_s_plugin_energy_engine_model::GasKind::Krypton);
}

#[semio_framework_async_macros::async_test]
async fn the_glazing_and_gas_property_verbs_refuse_the_three_bad_payloads() {
    let snapshot = snapshot_of(&inspector_model());
    assert_eq!(refusal(&snapshot, &glazing_property(22, "solarReflectanceFront", "1.1")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &glazing_property(22, "unknownOpticalField", "0.1")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &glazing_property(22, "thicknessM", "clear")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &glazing_property(9_999, "thicknessM", "0.006")), "mutation.target-missing");
    assert_eq!(refusal(&snapshot, &gas_property(23, "gas", "helium")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &gas_property(9_999, "thicknessM", "0.016")), "mutation.target-missing");
    let model = inspector_model();
    assert!(emitted_kinds(&snapshot, &glazing_property(22, "thicknessM", &model.glazing_materials[0].thickness_m.to_string())).is_empty(), "an unchanged value opens no revision");
}

/// 🧱️ `set-material-property` carries TEXT now, so the material's whole record — including the name
/// and the roughness class `change-material-roughness` just gave a mutation kind — round-trips
/// through the granular vocabulary instead of being read-only in the inspector.
#[semio_framework_async_macros::async_test]
async fn every_material_property_round_trips_through_the_granular_vocabulary() {
    let snapshot = snapshot_of(&inspector_model());
    let cases: &[(&str, &str, &str)] = &[
        ("name", "Heavyweight Concrete", "rename-material"),
        ("roughness", "verySmooth", "change-material-roughness"),
        ("thicknessM", "0.15", "change-material-thickness"),
        ("conductivityWMK", "1.2", "change-material-conductivity"),
        ("densityKgM3", "2100", "change-material-density"),
        ("specificHeatJKgK", "950", "change-material-specific-heat"),
        ("thermalAbsorptance", "0.85", "change-material-thermal-absorptance"),
        ("solarAbsorptance", "0.55", "change-material-solar-absorptance"),
        ("visibleAbsorptance", "0.5", "change-material-visible-absorptance"),
    ];
    for (property, value, kind) in cases {
        assert_eq!(emitted_kinds(&snapshot, &material_property(10, property, value)), vec![(*kind).to_string()], "material property {property} must emit exactly {kind}");
    }
    assert_eq!(applied(&snapshot, &material_property(10, "roughness", "verySmooth")).materials[0].roughness, semio_s_plugin_energy_engine_model::SurfaceRoughness::VerySmooth);
    assert_eq!(applied(&snapshot, &material_property(10, "name", "Heavyweight Concrete")).materials[0].name, "Heavyweight Concrete");
}

/// 🧱️ The four refusal shapes of the widened material verb.
#[semio_framework_async_macros::async_test]
async fn the_material_property_verb_refuses_the_four_bad_payloads() {
    let snapshot = snapshot_of(&inspector_model());
    assert_eq!(refusal(&snapshot, &material_property(10, "roughness", "gritty")), "app.command.invalid-payload", "an unknown roughness spelling is refused, never written");
    assert_eq!(refusal(&snapshot, &material_property(10, "conductivityWMK", "-1")), "app.command.invalid-payload");
    assert_eq!(refusal(&snapshot, &material_property(10, "reflectance", "0.5")), "app.command.invalid-payload", "a property this record does not have is refused");
    assert_eq!(refusal(&snapshot, &material_property(9_999, "name", "Ghost")), "mutation.target-missing");
    let held = inspector_model().materials[0].roughness;
    assert!(emitted_kinds(&snapshot, &material_property(10, "roughness", semio_s_artifact_energy_model_editor_commands::surface_roughness_id(held))).is_empty(), "an unchanged roughness opens no revision");
}

/// 🧱️ `set-construction-property`'s five shapes, each landing on the list kind the vocabulary really
/// declares. `replaceLayer` has no kind of its own, so it travels as the remove/insert pair.
#[semio_framework_async_macros::async_test]
async fn every_construction_property_round_trips_through_the_granular_vocabulary() {
    let snapshot = snapshot_of(&inspector_model());
    let model = inspector_model();
    let construction = model.constructions.iter().find(|entry| entry.layer_material_ids.len() >= 2).expect("the demo has a multi-layer construction");
    let id = construction.id.0;
    let spare = model.materials.iter().find(|material| !construction.layer_material_ids.contains(&material.id)).expect("the demo has a material this construction does not use");

    assert_eq!(emitted_kinds(&snapshot, &construction_property(id, "name", "Insulated Wall")), vec!["rename-construction".to_string()]);
    assert_eq!(emitted_kinds(&snapshot, &construction_property(id, "addLayer", &spare.id.0.to_string())), vec!["add-construction-layer".to_string()]);
    assert_eq!(emitted_kinds(&snapshot, &construction_property(id, "removeLayer", "0")), vec!["remove-construction-layer".to_string()]);
    assert_eq!(emitted_kinds(&snapshot, &construction_property(id, "moveLayerDown", "0")), vec!["reorder-construction-layers".to_string()]);
    assert_eq!(
        emitted_kinds(&snapshot, &construction_property(id, "replaceLayer:0", &spare.id.0.to_string())),
        vec!["remove-construction-layer".to_string(), "add-construction-layer".to_string()],
        "a one-slot exchange is the remove/insert pair at that index"
    );

    let renamed = applied(&snapshot, &construction_property(id, "name", "Insulated Wall"));
    assert_eq!(renamed.constructions.iter().find(|entry| entry.id.0 == id).expect("the construction survives").name, "Insulated Wall");
    let appended = applied(&snapshot, &construction_property(id, "addLayer", &spare.id.0.to_string()));
    assert_eq!(appended.constructions.iter().find(|entry| entry.id.0 == id).expect("the construction survives").layer_material_ids.last(), Some(&spare.id));
    let swapped = applied(&snapshot, &construction_property(id, "moveLayerDown", "0"));
    assert_eq!(swapped.constructions.iter().find(|entry| entry.id.0 == id).expect("the construction survives").layer_material_ids[1], construction.layer_material_ids[0]);
}

/// 🧱️ The construction verb's refusals — including the vocabulary limit that `add-construction-layer`
/// admits an OPAQUE material only, refused here rather than at the store.
#[semio_framework_async_macros::async_test]
async fn the_construction_property_verb_refuses_the_four_bad_payloads() {
    let snapshot = snapshot_of(&inspector_model());
    let model = inspector_model();
    let construction = model.constructions.iter().find(|entry| entry.layer_material_ids.len() >= 2).expect("a multi-layer construction");
    let id = construction.id.0;
    let glazing = model.glazing_materials.first().expect("the demo has a glazing material");
    assert_eq!(refusal(&snapshot, &construction_property(id, "addLayer", &glazing.id.0.to_string())), "app.command.invalid-payload", "a glazing pane has no add-construction-layer");
    assert_eq!(refusal(&snapshot, &construction_property(id, "removeLayer", "99")), "app.command.invalid-payload", "an index past the end is refused");
    assert_eq!(refusal(&snapshot, &construction_property(id, "moveLayerUp", "0")), "app.command.invalid-payload", "the first layer has nothing above it");
    assert_eq!(refusal(&snapshot, &construction_property(id, "thickness", "0.2")), "app.command.invalid-payload", "a property a construction does not have is refused");
    assert_eq!(refusal(&snapshot, &construction_property(9_999, "name", "Ghost")), "mutation.target-missing");
}

/// 🔬️ Each projected field emits its granular mutation through the real editor command and central diff applier.
#[semio_framework_async_macros::async_test]
async fn the_four_projected_collections_emit_a_step_for_every_field_they_carry() {
    let base = inspector_model();
    let snapshot = snapshot_of(&base);
    let mut roughened = base.clone();
    roughened.materials[0].roughness = semio_s_plugin_energy_engine_model::SurfaceRoughness::VerySmooth;
    let command = material_property(base.materials[0].id.0, "roughness", "verySmooth");
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["change-material-roughness".to_string()]);
    assert_eq!(applied(&snapshot, &command), roughened);
    let mut renamed = base.clone();
    renamed.zones[0].name = "Attic".into();
    let command = zone_property(base.zones[0].id.0, "name", "Attic");
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["rename-zone".to_string()]);
    assert_eq!(applied(&snapshot, &command), renamed);
    let mut resurfaced = base.clone();
    resurfaced.surfaces[0].multiplier = 3;
    let command = surface_property(base.surfaces[0].id.0, "multiplier", "3");
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["change-surface-multiplier".to_string()]);
    assert_eq!(applied(&snapshot, &command), resurfaced);
    let mut rehomed = base.clone();
    rehomed.thermostats[0].heating_throttle_range_k = 3.5;
    let thermostat = &base.thermostats[0];
    let command = EnergyModelEditorCommand::SetThermostatSetpoints { thermostat: thermostat.id.0, zone: thermostat.zone_id.0, heating_schedule: thermostat.heating_setpoint_schedule_id.0, cooling_schedule: thermostat.cooling_setpoint_schedule_id.0, heating_throttle_range_k: 3.5, cooling_throttle_range_k: thermostat.cooling_throttle_range_k };
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["change-thermostat-heating-throttle-range".to_string()]);
    assert_eq!(applied(&snapshot, &command), rehomed);
    let mut relayered = base.clone();
    let construction = relayered.constructions.iter_mut().find(|entry| entry.layer_material_ids.len() >= 2).expect("a multi-layer construction");
    construction.layer_material_ids.swap(0, 1);
    let command = construction_property(construction.id.0, "moveLayerDown", "0");
    assert_eq!(emitted_kinds(&snapshot, &command), vec!["reorder-construction-layers".to_string()]);
    assert_eq!(applied(&snapshot, &command), relayered);
}
}
