// ⏪️ Support module 1 of the split test module `🧪️time-travel`: the fixtures that more than one piece uses, as real definitions the pieces import.
use semio_plugin_store_lifecycle::store_lifecycle::{bounded_document_store_owners, cold_replay_document_store_owners, cold_replay_document_store_owners_source_demands};
use semio_plugin_store_lifecycle::store_lifecycle::ArtifactOwnedDisposer;
use semio_plugin_decl_emission::ArtifactMutationOutcome;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_document_store_disposer;
use semio_framework_value::RetainedCloneProgress;
use semio_os_kernel::ArtifactStore;
use semio_os_kernel::ConfigStore;
use serde_json::Value;
use semio_os_kernel::store_schema::ArtifactCommand;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_config_store_owners;
use semio_plugin_store_lifecycle::store_lifecycle::bounded_config_store_disposer;
use semio_plugin_decl_emission::{ActionMeta, AsyncTaskRun, AsyncTaskSource, Emit, HostEvent, ToolCommandCatalog};
use semio_plugin_app_builder::App;
use semio_plugin_abi::{ArtifactAnalysis, ArtifactAnalyzer, ArtifactBuilder, ArtifactChildren, ArtifactComposer, ArtifactComposition, ArtifactDecomposer, ArtifactDeserializer, ArtifactSerializer, DerivedArtifactSpec};
use semio_plugin_decl_app::{ArtifactApp, NaturalFileDecodeCursor};
use semio_plugin_decl_surface::{ArtifactEditor, ArtifactViewer};
use semio_plugin_decl_tool_contract::ArtifactInstanceOperationOwner;
use semio_plugin_decl_app::tool_contract::{ArtifactOwnedToolJobFactory, ArtifactReservedJob};
use store::ArtifactStoreInitializationAuthority;
use semio_plugin_decl_views::{ArtifactView, ConfigView, DraftView, InteractionView, NoDraft, NoDraftMutation, NoPresence, NoPresenceMutation, NoTransient, NoTransientMutation};
use semio_ui_contract::{Buildable, HasBase, HasChildren};
use semio_ui_runtime::ComponentTree;
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use semio_plugin_extension::extension_runtime_lift::extension_retirement::ExtensionResourceOwner;
use semio_ui_layout::layout::FRAMEWORK_HISTORY_BODY_KEY;
use semio_ui_locale::{Label, Locale, LocalizedLabel, Terminology};
use semio_plugin_window_kits::{LabelAxes, WindowKit};
use semio_plugin_mounted_owner::MountedOwnerPolicyV1;
use semio_plugin_reactor_app::PluginApp;
use semio_plugin_plugin_program::PluginProgram;
use semio_framework_job::StepContext;
use semio_ui_contract::SurfaceKind;
use semio_plugin_decl_views::tool_run_contract::ToolRunRetargetableJob;
use semio_plugin_interaction::UiAssemblyResult;
use semio_plugin_instance_app::VcsArtifactApp;
use semio_plugin_window_config::WindowConfigOwner;
use semio_plugin_window_transient::window_transient::WindowTransientOwner;
use semio_plugin_testing_laws::artifact_app_laws;
use semio_plugin_builder as builder;
use semio_plugin_window_transient::built_text_to_component_tree;
use semio_os_kernel::io;
use semio_plugin_transient_publication::transient_publication::transient_store_disposer;
use semio_framework::*;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_count::SetCount;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_label::SetLabel;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::set_slot_children::SetSlotChildren;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::TestConfig;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::config::mutations::TestConfigMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::mutations::TestMutation;
use semio_plugin_testing_fixtures::test_app_mutation_fixture::document::TestSnapshot;
use semio_framework_time_travel::TimeTravelStage;
use store::os_store::backbone::Backbone;


#[doc(hidden)]
pub const TIME_TRAVEL_FIXTURE_JSON: &str = include_str!("../🧫️fixtures/🧫️time-travel/🔣️.json");

#[doc(hidden)]
pub fn fixture() -> Value {
    serde_json::from_str(TIME_TRAVEL_FIXTURE_JSON).expect("time-travel fixture parses")
}

#[doc(hidden)]
pub fn text(value: &Value) -> &str {
    value.as_str().unwrap_or_else(|| panic!("fixture text expected, got {value}"))
}

#[doc(hidden)]
pub fn dsl(value: &Value) -> DslValue {
    semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture value is JSON"))
}

//#region 🧸️ToyHistoryApp
thread_local! {
    /// 📨️ Every host event the toy app received on this test thread, in order.
    pub static TOY_HOST_EVENTS: std::cell::RefCell<semio_plugin_testing_laws::host_event_observation::HostEventTrace> = const { std::cell::RefCell::new(semio_plugin_testing_laws::host_event_observation::HostEventTrace::new()) };
    /// 🚫️ While set, the toy app's open selection names a domain it does not declare, so the poll that finds a load ready is refused.
    pub static TOY_OPEN_SELECTION_REFUSED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[doc(hidden)]
#[derive(Default)]
pub struct ToyHistoryApp;

impl ArtifactApp for ToyHistoryApp {
    const DIALECT: Dialect = Dialect { artifact_kind: "s.test.time-travel", standard: StandardId("1"), subset: SubsetId::ANY };
    const APP_ID: &'static str = "s.test.time-travel@1/*#editor";
    const DOCUMENT_SCHEMA: &'static str = "semio.testkit-time-travel/v1";
    type Snapshot = TestSnapshot;
    type Mutation = TestMutation;
    type Config = TestConfig;
    type ConfigMutation = TestConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = TestMutation;

    fn host_event_demands(_event:&HostEvent)->Option<semio_framework_value::RetirementDemand>{Some(semio_framework_value::RetirementDemand{depth:1,..Default::default()})}

    fn host_event(event: &HostEvent) -> Option<TestMutation> {
        TOY_HOST_EVENTS.with(|events| events.borrow_mut().push(event));
        None
    }

    fn document_open_selection() -> Option<fn(&TestSnapshot) -> Option<semio_plugin_decl_emission::InteractionWrite>> {
        Some(|_| TOY_OPEN_SELECTION_REFUSED.with(std::cell::Cell::get).then(|| semio_plugin_decl_emission::InteractionWrite { domain: "s.test.undeclared".to_string(), targets: Vec::new(), merge: protocol::MergeMode::Replace }))
    }

    fn entity_label(_snapshot: &TestSnapshot, kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        let child = id.split('!').next().filter(|child| !child.starts_with("anon") && kinds.iter().any(|kind| kind == "s.test.child"))?;
        Some(LocalizedLabel::native(&format!("Child {child}"), &format!("Kind {child}")))
    }

    async fn interaction_topology(doc: &ArtifactView<'_, TestSnapshot>, _cfg: &ConfigView<'_, TestConfig>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        let ordered = if doc.snapshot.label.is_empty() { Vec::new() } else { vec![protocol::TopologyNode { id: "item-1".into(), granularity: "item".into(), parent: None }] };
        Ok(protocol::InteractionTopology { domains: std::collections::BTreeMap::from([("items".into(), protocol::DomainTopology { ordered })]) })
    }

    fn tool_intent_kinds(tool: &str) -> &'static [&'static str] {
        if tool.ends_with("#gesture") {
            &["set-label"]
        } else {
            &[]
        }
    }

    fn catalogue_example_document(example_id: &str) -> Option<Result<String, Fault>> {
        let example = TestSnapshot { count: 5, ..TestSnapshot::default() };
        (example_id == "five").then(|| Ok(semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(&example)))))
    }

    fn reference_birth()->Option<fn()->Result<TestSnapshot,semio_framework::Fault>>{Some(||{
        Ok(TestSnapshot::default())
    })}

    async fn handle(
        command: &TestMutation,
        _doc: &ArtifactView<'_, TestSnapshot>,
        _cfg: &ConfigView<'_, TestConfig>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&ViewModel>,
        _draft: &DraftView<'_, NoDraft>,
        _engines: &semio_framework_2d_compute::EngineHandles,
    ) -> ArtifactMutationOutcome<TestMutation, TestConfigMutation, NoDraftMutation> {
        Ok(Emit { artifact_mutations: vec![command.clone()], ..Default::default() })
    }

    async fn render(_body_key: &str, doc: &ArtifactView<'_, TestSnapshot>, _cfg: &ConfigView<'_, TestConfig>, _view_state: &ViewModel) -> UiAssemblyResult<ComponentTree> {
        built_text_to_component_tree(semio_ui_locale::Label::data(format!("count={} label={}", doc.snapshot.count, doc.snapshot.label)))
    }

    fn document_store_owners_source_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()}

    fn build_document_store_owners(grant:RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(cold_replay_document_store_owners::<Self::Snapshot, Self::Mutation>(grant))
    }

    fn build_config_store_owners(grant:RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Config, Self::ConfigMutation>,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Config, Self::ConfigMutation>>> {
        Some(bounded_config_store_owners::<Self::Config, Self::ConfigMutation>(grant))
    }

    fn build_draft_store_owners(grant:RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Draft, Self::DraftMutation>,RetainedCloneProgress),store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Draft, Self::DraftMutation>>> {
        Some(bounded_document_store_owners::<Self::Draft, Self::DraftMutation>(grant))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn build_document_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<ArtifactStore<Self::Snapshot, Self::Mutation>>>> {
        Some(bounded_document_store_disposer::<Self::Snapshot, Self::Mutation>())
    }

    fn build_config_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<ConfigStore<Self::Config, Self::ConfigMutation>>>> {
        Some(bounded_config_store_disposer::<Self::Config, Self::ConfigMutation>())
    }

    fn build_draft_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::DraftStore<Self::Draft, Self::DraftMutation>>>> {
        Some(bounded_document_store_disposer::<Self::Draft, Self::DraftMutation>())
    }

    fn build_presence_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::PresenceStore<Self::Presence, Self::PresenceMutation>>>> {
        Some(crate::mutation_fixture_no_state::presence_store_disposer())
    }

    fn build_transient_store_disposer() -> Option<Box<dyn ArtifactOwnedDisposer<store::TransientStore<Self::Transient, Self::TransientMutation>>>> {
        Some(crate::mutation_fixture_no_state::transient_store_disposer())
    }

    fn build_presence_peer_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(crate::mutation_fixture_no_state::presence_peer_retirement_factory())
    }

    fn build_presence_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Presence>>> {
        Some(crate::mutation_fixture_no_state::presence_local_root_retirement_factory())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(crate::mutation_fixture_no_state::transient_local_root_retirement_factory())
    }
}
//#endregion 🧸️ToyHistoryApp

//#region 🧰️Harness
#[doc(hidden)]
pub type ToyApp = VcsArtifactApp<ToyHistoryApp>;

thread_local!{static ORIGINAL_HISTORY_RECEIPTS:std::cell::RefCell<Vec<(semio_framework_value::retained_clone::RetainedCloneGrant,semio_framework_value::retained_clone::RetainedCloneProgress)>>=const{std::cell::RefCell::new(Vec::new())};}
thread_local!{static ORIGINAL_PREPARATION_RECEIPTS:std::cell::RefCell<Vec<(semio_framework_job::OperationId,semio_framework_value::retained_clone::RetainedCloneGrant,semio_framework_value::retained_clone::RetainedCloneProgress)>>=const{std::cell::RefCell::new(Vec::new())};}
#[doc(hidden)]
pub fn collect_original_history_command_receipt(app:&mut ToyApp){
 if let Some((operation,grant,receipt,_))=app.take_typed_operation_preparation_receipt(){assert_eq!(grant,app.mounted_policy.preparation);assert!(receipt.fits(grant));assert!(grant.maximum_depth>0||receipt==Default::default());ORIGINAL_PREPARATION_RECEIPTS.with(|receipts|receipts.borrow_mut().push((operation,grant,receipt)));}
 if let Some((grant,receipt))=app.take_history_command_receipt(){let policy=app.mounted_policy.maintenance;assert!(grant.maximum_items<=policy.maximum_items&&grant.maximum_copy_bytes<=policy.maximum_copy_bytes&&grant.maximum_capacity_bytes<=policy.maximum_capacity_bytes&&grant.maximum_release_bytes<=policy.maximum_release_bytes&&grant.maximum_depth<=policy.maximum_depth,"a staged history receipt is funded from the turn that stages it, never beyond the mounted maintenance policy");assert!(receipt.fits(grant));ORIGINAL_HISTORY_RECEIPTS.with(|receipts|receipts.borrow_mut().push((grant,receipt)));}
}

/// 🎟️ The interactive component embedding every hub composition grants per host turn, with the authored identity ceiling; it covers the history-replay preparation step the earlier one-item ceiling could never fund.
#[doc(hidden)]
pub fn original_time_travel_fixture_caller()->(semio_plugin_mounted_owner::MountedOwnerPolicyV1,usize){
 let law:Value=serde_json::from_str(include_str!("../🔬️plugin-runtime-runtime-close-budget/🧫️fixtures/🧾️fixture-caller/🔣️.json")).unwrap();
 (artifact_app_laws::fixture_mounted_policy(),law["native"]["maximumIdentityBytes"].as_u64().unwrap()as usize)
}

#[doc(hidden)]
pub async fn toy_manifest() -> App {
    let builder = App::builder(ToyHistoryApp::APP_ID, LocalizedLabel::data("Time Travel Fixture"))
        .await
        .document(["state"])
        .mode("edit", LocalizedLabel::data("Edit"), "pencil")
        .await
        .window_kind("main", LocalizedLabel::data("Main"), "time-travel.main", SurfaceKind::Canvas2d, IconName::AppWindow)
        .await;
    App::from_builder(builder).await
}


#[doc(hidden)]
pub async fn redo_work_manifest() -> App {
    let builder = App::builder(ToyHistoryApp::APP_ID, LocalizedLabel::data("Deferred redo")).await.document(["state"]).mode("edit", LocalizedLabel::data("Edit"), "pencil").await.window_kind("main", LocalizedLabel::data("Main"), "time-travel.main", SurfaceKind::Canvas2d, IconName::AppWindow).await
        .interaction(InteractionDefinition { id: "items".into(), label: LocalizedLabel::data("Items"), granularities: vec![GranularityDefinition { id: "item".into(), label: LocalizedLabel::data("Item"), icon_id: IconName::AppWindow }], hierarchy: HierarchyProvider::Topology, hover: HoverSpec::default(), selection: SelectionSpec { modes: vec![SelectionMode::Multiple], methods: vec![SelectionMethod::Pick], merges: vec![MergeMode::Replace], transitive: false, broadcast: true } }).await.window_kind_interactions("main", vec![InteractionRef::new("items")]).await;
    App::from_builder(builder).await
}

#[doc(hidden)]
pub fn seed_op(op: &Value) -> TestMutation {
    match text(&op["kind"]) {
        "setCount" => SetCount { value: op["value"].as_i64().expect("count") as i32 }.into(),
        "setLabel" => SetLabel { value: text(&op["value"]).to_string() }.into(),
        _ => SetSlotChildren { children: op["value"].as_array().expect("children").iter().map(|child| text(child).to_string()).collect() }.into(),
    }
}

/// 🌱️ A registered toy instance holding the fixture's seed, one edit per op, authored by the fixture actor.
#[doc(hidden)]
pub async fn seeded_app(fixture: &Value, mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ToyApp {
    seeded_app_as(fixture, text(&fixture["actor"]), mounted_policy, identity).await
}

/// 🪪️ Opens the toy under its acting actor while preserving each neutral seed edit's author.
#[doc(hidden)]
pub async fn seeded_app_as(fixture: &Value, actor: &str, mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> ToyApp {
    let mut app = artifact_app_laws::new_registered_app::<ToyHistoryApp, _>(toy_manifest(), protocol::ActorId(actor.into()), mounted_policy, identity).await;
    assert_eq!(app.stores.store.local_actor_id(), &protocol::ActorId(actor.into()));
    for op in fixture["seed"].as_array().expect("seed") {
        publish_as(&mut app, text(&fixture["actor"]), seed_op(op));
    }
    app.render_ctx().refresh_cache().await.expect("the command log backfills the seed");
    app
}

#[doc(hidden)]
pub fn meta(fixture: &Value) -> ActionMeta {
    ActionMeta { view_state: Some(semio_plugin_testing_laws::receive_view_fixture(ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), semio_plugin_testing_laws::OriginalWorkFixture::stock())), ..artifact_app_laws::meta(text(&fixture["actor"])) }
}

/// ✏️ The mutation id of seeded edit `index` (each seeded edit holds one op).
#[doc(hidden)]
pub fn seeded_mutation(app: &ToyApp, index: usize) -> String {
    app.stores.store.mutation_ops().expect("mutation ops")[index].mutation_id.0.clone()
}

#[doc(hidden)]
pub async fn verb(app: &mut ToyApp, fixture: &Value, action: &str, args: Vec<(String, DslValue)>, mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> InvocationResult {
    assert_eq!(app.mounted_policy,mounted_policy);
    let args=DslValue::Object(args);
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns(){
        let acting=ActionMeta{view_state:meta(fixture).view_state,..artifact_app_laws::meta(app.stores.store.local_actor_id().0.as_str())};
        match artifact_app_laws::dispatch_fixture_action(app,action,Some(args.clone()),&acting,identity,cx,mounted_policy.maintenance).await{
            Ok(result)=>{if rejected(&result).is_none(){pump_until(app,"the draft preview settles",|app|app.time_travel.preview_progress().is_none()&&!app.time_travel.is_ui_dirty(),mounted_policy,identity,cx).await;}return result}
            Err(failure)if failure.primary_fault().is_some_and(|fault|fault.message.contains("must settle before another selected input"))=>{
                pump_until(app,"the cancelled preview settles",|app|!app.time_travel.has_pending_work(),mounted_policy,identity,cx).await;
            }
            Err(fault)=>panic!("{action}: {fault:?}"),
        }
    }
    panic!("{action} did not settle under the original fixture caller")
}

#[doc(hidden)]
pub fn rejected(result: &InvocationResult) -> Option<&str> {
    result.output.get("rejected").and_then(DslValue::as_str)
}

fn history_census_bucket(before:u8,after:u8)->usize{if before==after{usize::from(before)}else{25}}
fn history_census_scope(what:&str)->bool{matches!(what,"the history verb lands"|"the undo lands")}

#[test]
fn history_census_uses_neutral_phase_vectors(){let rows:Value=serde_json::from_str(include_str!("../🧫️fixtures/🧫️time-travel/census.json")).unwrap();for row in rows["turns"].as_array().unwrap(){assert_eq!(history_census_bucket(row["before"].as_u64().unwrap()as u8,row["after"].as_u64().unwrap()as u8),row["bucket"].as_u64().unwrap()as usize)}for row in rows["scopes"].as_array().unwrap(){assert_eq!(history_census_scope(row["name"].as_str().unwrap()),row["measure"].as_bool().unwrap())}}

#[test]
fn replay_unit_census_uses_neutral_vectors(){eprintln!("cold replay frames: {:?}",semio_os_store_paged_one_item::cold_replay_frame_sizes::<TestSnapshot,TestMutation>());eprintln!("native receiving effect frame sizes: birth={} semantic={}",std::mem::size_of::<semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::ValueError>>(),std::mem::size_of::<semio_framework_value::native_decoding::NativeReceivingEffect<semio_framework_value::OriginalRetirementFailure>>());let rows:Value=serde_json::from_str(include_str!("../🧫️fixtures/🧫️time-travel/census.json")).unwrap();for row in rows["units"].as_array().unwrap(){assert_eq!(store::replay_census::classify(row["mask"].as_u64().unwrap()as u16),row["bucket"].as_u64().unwrap()as usize)}for row in rows["transitions"].as_array().unwrap(){assert_eq!(store::replay_census::transition(row["prepBefore"].as_bool().unwrap(),row["prepAfter"].as_bool().unwrap(),row["retireBefore"].as_bool().unwrap(),row["retireAfter"].as_bool().unwrap()),row["bits"].as_u64().unwrap()as u8)}}

#[test]
fn renewed_host_turn_keeps_original_event_stock(){let rows:Value=serde_json::from_str(include_str!("../🧫️fixtures/🧫️time-travel/census.json")).unwrap();for row in rows["renewals"].as_array().unwrap(){let mut cx=artifact_app_laws::fixture_step_context();let mut event=cx.original_turn_ceiling().0;event.maximum_copy_bytes=row["eventStock"].as_u64().unwrap()as usize;semio_framework_job::testkit::issue_initiating_event(&mut cx,event).unwrap();let mut turn=event;turn.maximum_copy_bytes=row["turnCeiling"].as_u64().unwrap()as usize;let _guard=artifact_app_laws::arm_host_turn_grant(turn);let mut remaining=row["eventSpent"].as_u64().unwrap()as usize;while remaining>0{artifact_app_laws::fixture_next_host_turn(&mut cx).unwrap();let copy=remaining.min(cx.retained_grant().maximum_copy_bytes);assert!(copy>0);cx.consume_retained(RetainedCloneProgress{copied_bytes:copy,..Default::default()}).unwrap();remaining-=copy;}artifact_app_laws::fixture_next_host_turn(&mut cx).unwrap();assert_eq!(cx.retained_grant().maximum_copy_bytes,row["nextGrant"].as_u64().unwrap()as usize);}}

#[doc(hidden)]
pub async fn pump_until(app: &mut ToyApp, what: &str, done: impl Fn(&ToyApp) -> bool, mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) {
    assert_eq!(app.mounted_policy,mounted_policy);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut copied=[0usize;26];let mut turns=[0usize;26];let census=history_census_scope(what);let unit_scope=if what=="the history verb lands"{Some(store::replay_census::Scope::start().expect("exclusive original replay census"))}else{None};let mut turn=0usize;
    while std::time::Instant::now() < deadline {
        if done(app) {
            if census{eprintln!("history copy census [{what}]: phase 0..15 publication, 16 preparation, 17 other, 19 preparation retirement, 20 prepared, 21 settlement, 22 plan, 23 input/birth, 24 other replay, 25 mixed; turns={turns:?} copied={copied:?}");}
            if let Some(scope)=unit_scope.as_ref(){let snapshot=scope.snapshot();assert!(!snapshot.identity_mismatch&&!snapshot.overflow,"original replay census requires one owner and bounded totals: {snapshot:?}");eprintln!("history replay unit census: {snapshot:?}");}
            return;
        }
        let phase=app.time_travel.original_history_census_phase();let before=cx.retained_progress();
        artifact_app_laws::fixture_next_host_turn(cx).unwrap_or_else(|fault|panic!("{what}: host turn {turn} renewal fault {fault:?}; phase={phase} progress={:?} turn_grant={:?} total_grant={:?} fuel={} total_fuel={}; census turns={turns:?} copied={copied:?} units={:?}",cx.retained_progress(),cx.retained_grant(),cx.original_total_retained_grant(),cx.fuel_remaining(),cx.original_total_fuel_remaining(),unit_scope.as_ref().map(|scope|scope.snapshot())));
        let turn_grant=cx.retained_grant();let total_grant=cx.original_total_retained_grant();let fuel=cx.fuel_remaining();let total_fuel=cx.original_total_fuel_remaining();
        app.advance_typed_operation_publication(identity,cx).await.unwrap_or_else(|fault| panic!("{what}: driver turn {turn} faulted: {fault:?}; phase={phase} after_phase={} before={before:?} after={:?} turn_grant={turn_grant:?} remaining_turn={:?} total_grant={total_grant:?} remaining_total={:?} fuel={fuel} remaining_fuel={} total_fuel={total_fuel} remaining_total_fuel={}; census turns={turns:?} copied={copied:?} units={:?}",app.time_travel.original_history_census_phase(),cx.retained_progress(),cx.retained_grant(),cx.original_total_retained_grant(),cx.fuel_remaining(),cx.original_total_fuel_remaining(),unit_scope.as_ref().map(|scope|scope.snapshot())));
        if census{let after=app.time_travel.original_history_census_phase();let bucket=history_census_bucket(phase,after);turns[bucket]+=1;copied[bucket]+=cx.retained_progress().copied_bytes.checked_sub(before.copied_bytes).expect("original copy receipt remains monotone");}
        turn+=1;collect_original_history_command_receipt(app);
        while app.take_typed_operation_ui_progress().is_some() {}
    }
    panic!("{what} never settled after {turn} turns; stage {:?}, processed {:?}, replaying {}, preview live {}, queued {}, base {:?} vs store {:?}; {} progress {:?} turn_grant {:?} total_grant {:?} fuel {} total_fuel {}; census turns={turns:?} copied={copied:?}", app.time_travel.session().stage, app.time_travel.processed(), app.time_travel.replaying(), app.time_travel.preview_live(), !app.time_travel.queued.is_empty(), app.time_travel.session().base.content_revision, app.stores.store.content_revision(), app.time_travel.original_history_diagnostic(), cx.retained_progress(), cx.retained_grant(),cx.original_total_retained_grant(),cx.fuel_remaining(),cx.original_total_fuel_remaining());
}

#[doc(hidden)]
pub async fn render_body(app: &mut ToyApp,cx:&mut semio_framework_job::StepContext<'_>) -> String {
    let view=ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    semio_plugin_testing_instance_laws::render_registered_fixture_app_over(app,"time-travel.main",None,&view,cx).await.unwrap_or_else(|fault| panic!("render: {fault:?}"))
}

#[doc(hidden)]
pub async fn render_history(app: &mut ToyApp, locale: Locale,cx:&mut semio_framework_job::StepContext<'_>) -> Value {
    let view = ViewModel { locale, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    serde_json::from_str(&semio_plugin_testing_instance_laws::render_registered_fixture_app_over(app,FRAMEWORK_HISTORY_BODY_KEY,None,&view,cx).await.unwrap_or_else(|fault| panic!("history render: {fault:?}"))).expect("history projection parses")
}

#[doc(hidden)]
pub fn find_node<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| find_node(child, key))
}

/// ⏯️ Runs one fixture step through the real verbs (a `replay` pumps the per-turn Report replay to completion).
#[doc(hidden)]
pub async fn run_step(app: &mut ToyApp, fixture: &Value, step: &Value, mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) -> Option<InvocationResult> {
    let (name, value) = step.as_object().and_then(|step| step.iter().next()).expect("one-key step");
    Some(match name.as_str() {
        "begin" => {
            let mutation = seeded_mutation(app, value.as_u64().expect("edit index") as usize);
            verb(app, fixture, "historyEditBegin", vec![("mutationId".into(), DslValue::String(mutation))], mounted_policy, identity,cx).await
        }
        "input" => verb(app, fixture, "historyEditInput", vec![("path".into(), dsl(&value["path"])), ("value".into(), dsl(&value["value"]))], mounted_policy, identity,cx).await,
        "withdraw" => verb(app, fixture, "historyEditWithdraw", Vec::new(), mounted_policy, identity,cx).await,
        "withdrawRow" | "restore" => {
            let mutation = seeded_mutation(app, value.as_u64().expect("edit index") as usize);
            verb(app, fixture, if name == "restore" { "historyEditRestore" } else { "historyEditWithdraw" }, vec![("mutationId".into(), DslValue::String(mutation))], mounted_policy, identity,cx).await
        }
        "accept" => verb(app, fixture, "historyEditAccept", Vec::new(), mounted_policy, identity,cx).await,
        "discard" => {
            let result=verb(app, fixture, "historyEditDiscard", Vec::new(), mounted_policy, identity,cx).await;
            if rejected(&result).is_none(){pump_until(app,"original Discard publication settles",|app| !app.time_travel.has_pending_work(), mounted_policy, identity,cx).await;}
            result
        },
        "finalize" => verb(app, fixture, "historyEditFinalize", Vec::new(), mounted_policy, identity,cx).await,
        "exit" => verb(app, fixture, "historyEditExit", Vec::new(), mounted_policy, identity,cx).await,
        "commit" => {
            let mut args = Vec::new();
            if let Some(name) = value["name"].as_str() {
                args.push(("name".to_string(), DslValue::String(name.to_string())));
            }
            if let Some(choice) = value["choice"].as_str() {
                args.push(("choice".to_string(), DslValue::String(choice.to_string())));
            }
            verb(app, fixture, "historyEditCommit", args, mounted_policy, identity,cx).await
        }
        "replay" => {
            pump_until(app, "replay completes", |app| app.time_travel.session().stage != TimeTravelStage::Replaying, mounted_policy, identity,cx).await;
            return None;
        }
        other => panic!("unknown fixture step {other}"),
    })
}

/// 🧹️ Closes the instance and proves the history-edit ledger retired every owner.
#[doc(hidden)]
pub fn close(app: &mut ToyApp,cx:&mut semio_framework_job::StepContext<'_>) {
    collect_original_history_command_receipt(app);
    let mounted_policy=app.mounted_policy;artifact_app_laws::close_registered_fixture_app(app,mounted_policy,cx).expect("original history fixture paid terminal close");
    assert!(app.time_travel.terminal_is_empty(), "the history-edit ledger retires every owner on close");
}

/// 🏁️ Runs fixture scenario `id`, which ends in a commit, on `app`.
#[doc(hidden)]
pub async fn commit_scenario(app: &mut ToyApp, fixture: &Value, id: &str, mounted_policy:semio_plugin_mounted_owner::MountedOwnerPolicyV1, identity:&mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>,cx:&mut semio_framework_job::StepContext<'_>) {
    let scenario = fixture["scenarios"].as_array().expect("scenarios").iter().find(|scenario| text(&scenario["id"]) == id).unwrap_or_else(|| panic!("scenario {id}"));
    for step in scenario["steps"].as_array().expect("steps") {
        if let Some(result) = run_step(app, fixture, step, mounted_policy, identity,cx).await {
            assert_eq!(rejected(&result), None, "{id}: step {step} was refused");
        }
    }
    pump_until(app, "the finalize retires", |app| !app.time_travel.has_pending_work(), mounted_policy, identity,cx).await;
}

#[doc(hidden)]
pub fn head(app: &ToyApp) -> (i32, String) {
    let snapshot = app.stores.store.snapshot().expect("head");
    (snapshot.count, snapshot.label.clone())
}
/// 🧱️ One long edit applied in batches that each fit the Store's fixed displaced-owner retirement authority, drained between batches.
#[doc(hidden)]
pub async fn apply_long_edit(app: &mut ToyApp, count: i32, _identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) {
    const BATCH: i32 = 128;
    let mut start = 0;
    while start < count {
        let end = (start + BATCH).min(count);
        let batch: Vec<TestMutation> = (start..end).map(|value| SetCount { value }.into()).collect();
        app.stores.store.dispatch(ArtifactCommand::Apply { mutations: batch, transaction: None }, &mut artifact_app_laws::fixture_identity()).await.expect("a long edit applies");
        semio_plugin_testing_laws::artifact_app_laws::drain_store_displaced_retirements(&mut app.stores.store);
        start = end;
    }
}

/// 🪶️ Publishes one edit with an explicit author while preserving the opened instance actor.
#[doc(hidden)]
pub fn publish_as(app: &mut ToyApp, actor: &str, mutation: TestMutation) {
    let mut receiving_job=semio_plugin_testing_laws::artifact_app_laws::FixtureOriginalJob::new(semio_framework::kernel::RetainedTurnInput{operation:71,generation:3,epoch:1,work: semio_framework::kernel::OriginalActorTurnWork{clock_binding:1,absolute_deadline_us:u64::MAX,fuel:1_000_000}, grant:app.mounted_policy.close});
    let grant = store::os_store::one_item::ArtifactStoreOneItemGrant::from_retained(app.mounted_policy.preparation);
    let body = app.mounted_policy.preparation.maximum_copy_bytes;
    let mut publication = app
        .stores.store
        .begin_apply_batch(semio_framework_job::OperationId(1), app.stores.store.generation_now(), app.stores.store.content_revision_now(), actor.into(), vec![mutation], store::os_store::store_schema::HistoryLane::Document, app.stores.artifact_one_item_factory.as_ref(), None)
        .unwrap_or_else(|rejected| panic!("the edit is admitted: {}", rejected.into_owners().0));
    let published = (0..65_536).any(|_| matches!(receiving_job.receive(app.mounted_policy.preparation, |receiving| app.stores.store.advance_apply_batch(&mut publication, body, grant, receiving)).expect("the edit publishes"), store::os_store::one_item_publication::ArtifactStoreOneItemAdvance::Published(..)));
    assert!(published && publication.acknowledge(), "the edit is published and acknowledged");
    publication.begin_close();
    let mut closer = semio_framework_job::OriginalJobFixtureCaller::admit(semio_framework_job::OperationId(72), semio_framework_job::Generation(3), app.mounted_policy.close, semio_framework_job::default_now_us, u64::MAX, 1 << 30);
    let closed = (0..4_096).any(|_| {
        let grant = app.mounted_policy.close;
        match closer.with_effect(grant, |effect| publication.close_step(effect)) {
            Ok(Ok(step)) => { assert!(step.progress().fits(grant)); matches!(step, semio_framework_value::retained_clone::RetainedCloneStep::Complete(_)) }
            Ok(Err(_)) => panic!("the publication closes"),
            Err(_) => false,
        }
    });
    assert!(closed && publication.terminal_is_empty(), "the publication retires every owner");
    closer.retire(app.mounted_policy.close);
}
//#endregion ⏱️WallDeadline

/// 🫵️ The author of every edit of `app`'s document, oldest first.
#[doc(hidden)]
pub fn edit_authors(app: &ToyApp) -> Vec<Option<String>> {
    app.stores.store.envelope().vcs.edits.iter().map(|edit| edit.actor.as_ref().map(|actor| actor.as_str().to_owned())).collect()
}

/// 🎬️ The row actions of a rendered mutation row: each verb, label, whether it is disabled and why.
#[doc(hidden)]
pub fn row_actions(row: &Value) -> Vec<(String, String, bool, Option<String>)> {
    let text = |value: &Value| value.as_str().map(str::to_string);
    row["component"]["rowActions"].as_array().into_iter().flatten().map(|action| (text(&action["verb"]).unwrap_or_default(), text(&action["label"]).unwrap_or_default(), action["disabled"] == Value::Bool(true), text(&action["reason"]))).collect()
}

/// 🎬️ Dispatches one action on the caller's context until it settles.
#[doc(hidden)]
pub async fn act(app: &mut ToyApp, action: &str, args: Option<&DslValue>, action_meta: &ActionMeta, cx: &mut semio_framework_job::StepContext<'_>) -> InvocationResult {
    let mut source = args.cloned();
    let mut action_meta = Some(action_meta.clone());
    for _ in 0..semio_plugin_testing_caller::OriginalFixtureCaller::maximum_turns() {
        if let Some(result) = app.handle_action(action, &mut source, &mut action_meta, &mut artifact_app_laws::fixture_identity(), cx).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}")) {
            return result;
        }
    }
    panic!("{action} did not settle under the original fixture caller")
}
