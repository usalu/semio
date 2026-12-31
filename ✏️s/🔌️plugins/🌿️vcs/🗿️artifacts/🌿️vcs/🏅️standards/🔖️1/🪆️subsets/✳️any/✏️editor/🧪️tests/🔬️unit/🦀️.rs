use semio_s_artifact_vcs_vcs_editor::editor::vcs::commands::edit as edit_command;
use semio_s_artifact_vcs_vcs_editor::editor::vcs::commands::exchange::{export_file, import_file, import_file_request};
use semio_s_artifact_vcs_vcs_editor::editor::vcs::commands::example::set_active_example;
use semio_s_artifact_vcs_vcs_editor::{editor::vcs::commands::change_counter, editor::vcs::commands::change_notes, editor::vcs::commands::change_status, editor::vcs::commands::canvas_pointer_down, editor::vcs::commands::canvas_pointer_move, editor::vcs::commands::canvas_pointer_up, editor::vcs::commands::canvas_wheel, editor::vcs::commands::increment_counter, editor::vcs::commands::no_operation, editor::vcs::commands::rename_vcs, editor::vcs::commands::text_edit};
use semio_s_artifact_vcs_vcs_editor::{editor::vcs::config::VcsDemoConfig, editor::vcs::config::VcsDemoConfigMutation};
use semio_s_artifact_vcs_vcs_editor::editor::vcs::modes::edit;
use semio_s_artifact_vcs_vcs_editor::{editor::vcs::modes::edit::windows::editor, editor::vcs::modes::edit::windows::history};
use semio_s_artifact_vcs_vcs_editor::{op::VcsDemoMutation, VcsSnapshot};
use semio_framework::ToolExecutionContract;
use semio_plugin::retained_command::ArtifactCommandWork;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::EditorApp;
use semio_plugin::HierarchyProvider;
pub(crate) mod context {
    use super::*;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, new_app_with_registry, render_registered_fixture_app, OriginalFixtureScope};
    use semio_plugin::ActionMeta;
    use semio_plugin::{EditorApp, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    use store::os_store::store_schema::ArtifactEnvelope;
    
    /// ✏️ `VcsPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime `ArtifactApp`
    /// — `EditorApp<VcsPlayApp>` (SDK adapter, contract §2.1) is the real `ArtifactApp` implementor
    /// `VcsArtifactApp` wraps, exactly the way `PluginBuilder::editor::<VcsPlayApp>` builds it.
    /// 🔚 A GUARD, not a bare alias: a registered app's `ArtifactStore` refuses `Drop` without its
    /// exact terminal-empty shallow-shell witness, so every fixture travels the framework's own close
    /// loop when it leaves scope.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `instance.1.cx()`,
    /// and the scope pays the caller's terminal retirement after the paid app close.
    pub struct VcsApp(pub(crate) VcsArtifactApp<EditorApp<VcsPlayApp>>, pub(crate) OriginalFixtureScope);

    impl VcsApp {
        /// 🧹️ Closes the registered app through its exact retained close state machine under the scope's original caller; closing a closed app is a no-op.
        pub fn close_fixture(&mut self) {
            close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
        }
    }

    impl std::ops::Deref for VcsApp {
        type Target = VcsArtifactApp<EditorApp<VcsPlayApp>>;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for VcsApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for VcsApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                self.close_fixture();
            }
        }
    }
    
    /// ✏️ Adapts `create_vcs_app`'s `AppDefinition` (contract §2.4) into the `App { definition,
    /// examples }` shape `context::new_app_with_registry` still expects — framework test context gap, not
    /// modifiable here (`🧰️framework/**` is outside this packet's lease).
    fn vcs_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_vcs_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("vcs", VcsPlayApp, vcs_app_manifest_for_tests, "../../../..");
    
    /// 🧪️ A pre-seeded app instance. It carries the real `AppActionRegistry`, exactly like
    /// `app_with_registry()`: since the framework joins `EditorApp<VcsPlayApp>`'s
    /// `bounded_first_step_tool_proofs!` roster against the registry's MIGRATED declarations while it
    /// constructs the wrapper (`AppActionRegistry::validate_tool_job_rows`), a registry-LESS
    /// `VcsArtifactApp::new` can no longer build an app that declares tool proofs — its empty registry
    /// declares nothing, so every proof row is refused with `interactive-job.catalog-authority`
    /// (`generated_migrated=false`, `migrated={}`). Seeded via `seed_vcs_demo_history` (see its own
    /// doc comment for why this replaced `ArtifactApp::seed`).
    pub async fn app() -> VcsApp {
        app_with_registry().await
    }
    
    /// 🧪️ A pre-seeded app wired to the real manifest registry — enforces View/Shell kind discipline.
    /// 🪪️ MOUNTED: a registered app refuses every typed command whose `ActionMeta.instance_id` is not
    /// its bound live runtime instance (`interactive-job.live-instance`), and `meta("local")` stamps
    /// `1` — so the id is bound here, before the demo history is seeded through that same surface.
    pub async fn app_with_registry() -> VcsApp {
        let scope = OriginalFixtureScope::admit();
        let mut instance = new_app_with_registry::<EditorApp<VcsPlayApp>>(vcs_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        instance.bind_instance_id(meta("local").instance_id).await;
        let mut instance = VcsApp(instance, scope);
        seed_vcs_demo_history(&mut instance).await;
        instance
    }

    /// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does: on a
    /// mounted app `dispatch_typed` only QUEUES the operation, so a reader that skips this step
    /// observes the pre-dispatch document.
    pub async fn settle(instance: &mut VcsApp) -> Vec<semio_plugin::app::TypedOperationResultLane> {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut instance.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx()).await.expect("settle the typed operation").lanes
    }

    /// 🎬️ Admits one framework-reserved action (`commitCheckpoint`, `checkoutCheckpoint`, …) and runs
    /// the spawned reserved job plus the publication it queues — `handle_action` only ADMITS.
    pub async fn settle_action(instance: &mut VcsApp, admitted: InvocationResult) {
        settle_reserved(instance, admitted).await;
    }

    /// 🎬️ [`settle_action`] that hands the SETTLED answer back — a framework-reserved verb's events
    /// (`history-changed`, …) are produced by the spawned job, never by the admission.
    pub async fn settle_reserved(instance: &mut VcsApp, admitted: InvocationResult) -> InvocationResult {
        let settled = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut instance.0, admitted).await.expect("framework reserved admission");
        settle(instance).await;
        settled
    }
    
    /// 🧾️ Builds one flat, string-valued action argument object — the `DslValue` shape
    /// `handle_action`/`command_from_action` take now that the action wire is the DSL value, not JSON.
    pub fn action_args(entries: impl IntoIterator<Item = (&'static str, String)>) -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::object(entries.into_iter().map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value))))
    }
    
    /// 🕳️ The empty action argument object.
    pub fn no_args() -> semio_framework_value::DslValue {
        semio_framework_value::DslValue::Object(Vec::new())
    }
    
    /// 🧾️ A settled dispatch: the immediate answer plus the store lanes the retained publication
    /// actually wrote. A mounted app publishes AFTER it answers, so `result.mutations` is ALWAYS
    /// empty — the document edit is witnessed by the settled receipt's `Artifact` lane instead.
    pub struct Dispatched {
        pub result: InvocationResult,
        pub lanes: Vec<semio_plugin::app::TypedOperationResultLane>,
    }

    impl Dispatched {
        pub fn edited_document(&self) -> bool {
            self.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact)
        }
    }

    impl std::ops::Deref for Dispatched {
        type Target = InvocationResult;
        fn deref(&self) -> &Self::Target {
            &self.result
        }
    }

    pub async fn dispatch(instance: &mut VcsApp, command: VcsCommand) -> Dispatched {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut instance.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx()).await.expect("dispatch");
        let lanes = settle(instance).await;
        Dispatched { result, lanes }
    }
    
    pub async fn render(instance: &mut VcsApp, body_key: &str) -> String {
        render_registered_fixture_app(&mut instance.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), instance.1.cx()).await.expect("render json")
    }
    
    /// 📦️ A parsed document envelope that hands its owners back on the way out. `ArtifactEnvelope`'s
    /// own `Drop` refuses a bare drop (`artifact envelope terminal shell reached Drop before its
    /// app-owned bounded retirement authority detached every nested owner`), so even a test that only
    /// READS checkpoints has to detach — the shell is a terminal witness, not a plain value.
    pub struct SeededEnvelope(Option<ArtifactEnvelope<VcsSnapshot, VcsDemoMutation>>);

    impl std::ops::Deref for SeededEnvelope {
        type Target = ArtifactEnvelope<VcsSnapshot, VcsDemoMutation>;
        fn deref(&self) -> &Self::Target {
            self.0.as_ref().expect("a live seeded envelope")
        }
    }

    impl Drop for SeededEnvelope {
        fn drop(&mut self) {
            let Some(envelope) = self.0.take() else { return };
            let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_capacity_bytes: store::os_store::snapshot_read::retire_document_envelope_birth_bytes::<VcsSnapshot, VcsDemoMutation>(), maximum_depth: 4, ..Default::default() };
            let (mut retirement, _) = store::os_store::snapshot_read::retire_document_envelope(
                envelope,
                std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<VcsSnapshot>::default()),
                std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<VcsDemoMutation>::default()),
                grant,
            )
            .map_err(|(error, ..)| error)
            .expect("seeded envelope retirement admission");
            semio_os_store_test_support::drive_retirement(retirement.as_mut()).expect("seeded envelope retirement");
            assert!(retirement.terminal_is_empty(), "a seeded envelope retires completely");
        }
    }

    /// 📦️ Parses `document_pack()` (the full envelope) for tests that need to inspect raw
    /// checkpoints/alternatives directly — safe here because none of these tests undo/redo, so every
    /// edit in the log is still applied.
    pub async fn seeded_envelope(instance: &VcsApp) -> SeededEnvelope {
        let files = instance.document_pack().await.expect("document pack");
        SeededEnvelope(Some(store::os_store::text_format::parse_document_pack::<VcsSnapshot, VcsDemoMutation>(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("parse document pack").envelope))
    }
    
    /// 🌱️ Seeds a rich, forked checkpoint/alternative history through `VcsApp`'s own public dispatch
    /// surface (`dispatch_typed`/`handle_action`) — this app's whole point is exercising the history UI
    /// (swimlane graph, checkpoints, alternatives, undo/redo), so every test instance starts as a
    /// populated history, not a bare projection. Replaces the old direct-`ArtifactStore`-touch
    /// `seed_vcs_demo_history(&mut ArtifactStore)` dispatched via the now-removed `ArtifactApp::seed`
    /// hook (ticket 26/08/12/ARTIFACTS-ONLY-PLUGIN-ARCHITECTURE M4). Field edits go through
    /// `VcsCommand::TextEdit` (whole-projection diff, matching `patch::text_edit_operations`) so one
    /// call can bundle several field changes into one undo-log entry, mirroring the original narrative's
    /// grouping. Per-checkpoint authorship is lost here: `handle_action`'s `"commitCheckpoint"` arm
    /// hardcodes `authors: Vec::new()` with no wire path for real authors (framework-owned, out of this
    /// plugin's boundary) — no test asserts on authorship, so this is a silent, documented fidelity
    /// loss, not a functional gap.
    async fn seed_edit(app: &mut VcsApp, local: &ActionMeta, mutate: fn(&mut VcsSnapshot)) {
        let mut next = app.snapshot().expect("materialize snapshot");
        mutate(&mut next);
        let text = serde_json::to_string(&next).expect("serialize snapshot");
        semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &VcsCommand::TextEdit(text_edit::TextEdit { text }), local, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("seeded edit is admitted");
        settle(app).await;
    }

    /// 🎬️ One seeding action, admitted AND settled — every one of these verbs publishes through the
    /// retained operation lane on a mounted app, so dropping the receipt left the demo history empty.
    async fn seed_action(app: &mut VcsApp, local: &ActionMeta, action_id: &str, args: semio_framework_value::DslValue) {
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action_id, Some(args.clone()), local, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("seeded action {action_id} is admitted: {fault:?}"));
        settle_action(app, admitted).await;
    }

    async fn seed_commit(app: &mut VcsApp, local: &ActionMeta, message: &str) {
        seed_action(app, local, "commitCheckpoint", action_args([("message", message.to_string())])).await;
    }

    async fn seed_checkout(app: &mut VcsApp, local: &ActionMeta, checkpoint_id: &str) {
        seed_action(app, local, "checkoutCheckpoint", action_args([("checkpointId", checkpoint_id.to_string())])).await;
    }

    async fn seed_create_alternative(app: &mut VcsApp, local: &ActionMeta, name: &str) -> String {
        seed_action(app, local, "createAlternative", action_args([("name", name.to_string())])).await;
        seeded_envelope(app).await.active_alternative_id.clone().expect("alternative id")
    }

    async fn seed_switch_alternative(app: &mut VcsApp, local: &ActionMeta, alternative_id: &str) {
        seed_action(app, local, "switchAlternative", action_args([("alternativeId", alternative_id.to_string())])).await;
    }
    
    async fn seed_last_checkpoint_id(app: &VcsApp) -> String {
        seeded_envelope(app).await.vcs.checkpoints.last().expect("checkpoint just committed").id.clone()
    }
    
    pub async fn seed_vcs_demo_history(app: &mut VcsApp) {
        let local = meta("local");
    
        seed_edit(app, &local, |s| {
            s.counter = 1;
            s.title = "VCS Demo".into();
        })
        .await;
        seed_commit(app, &local, "Bootstrap").await;
        let c1 = seed_last_checkpoint_id(app).await;
    
        seed_edit(app, &local, |s| {
            s.notes = "main line".into();
            s.status = "draft".into();
        })
        .await;
        seed_commit(app, &local, "Annotate main draft").await;
        let c2 = seed_last_checkpoint_id(app).await;
    
        seed_edit(app, &local, |s| {
            s.counter = 2;
        })
        .await;
        seed_commit(app, &local, "Main milestone").await;
        let c3 = seed_last_checkpoint_id(app).await;
    
        seed_checkout(app, &local, &c3).await;
        let feature_a_id = seed_create_alternative(app, &local, "feature-a").await;
        seed_edit(app, &local, |s| {
            s.title = "Feature A".into();
            s.tags.push("feature-a".into());
        })
        .await;
        seed_commit(app, &local, "Start feature A").await;
        let c4 = seed_last_checkpoint_id(app).await;
    
        seed_edit(app, &local, |s| {
            s.counter = 10;
        })
        .await;
        seed_commit(app, &local, "Feature A progress").await;
    
        seed_checkout(app, &local, &c3).await;
        let feature_b_id = seed_create_alternative(app, &local, "feature-b").await;
        seed_edit(app, &local, |s| {
            s.title = "Feature B".into();
            s.notes = "branch b".into();
        })
        .await;
        seed_commit(app, &local, "Start feature B").await;
    
        seed_edit(app, &local, |s| {
            s.counter = 20;
        })
        .await;
        seed_commit(app, &local, "Feature B try").await;
    
        seed_checkout(app, &local, &c3).await;
        seed_edit(app, &local, |s| {
            s.status = "active".into();
        })
        .await;
        seed_commit(app, &local, "Resume main").await;
        let c8 = seed_last_checkpoint_id(app).await;
    
        seed_switch_alternative(app, &local, &feature_a_id).await;
        seed_edit(app, &local, |s| {
            s.counter = 11;
            s.tags.push("wip".into());
        })
        .await;
        seed_commit(app, &local, "Feature A sprint").await;
    
        seed_checkout(app, &local, &c4).await;
        let _ = seed_create_alternative(app, &local, "feature-a-hotfix").await;
        seed_edit(app, &local, |s| {
            s.status = "hotfix".into();
        })
        .await;
        seed_commit(app, &local, "Hotfix off feature A").await;
    
        seed_switch_alternative(app, &local, &feature_b_id).await;
        seed_edit(app, &local, |s| {
            s.tags.push("review".into());
        })
        .await;
        seed_commit(app, &local, "Feature B review").await;
    
        seed_checkout(app, &local, &c8).await;
        seed_edit(app, &local, |s| {
            s.counter = 3;
            s.notes = "main polish".into();
            s.tags.push("release".into());
        })
        .await;
        seed_commit(app, &local, "Main batch polish").await;
    
        seed_edit(app, &local, |s| {
            s.status = "done".into();
        })
        .await;
        seed_commit(app, &local, "Main release").await;
    
        seed_checkout(app, &local, &c2).await;
        let _ = seed_create_alternative(app, &local, "docs").await;
        seed_edit(app, &local, |s| {
            s.notes = "documentation pass".into();
        })
        .await;
        seed_commit(app, &local, "Docs branch").await;
    
        seed_checkout(app, &local, &c1).await;
        let _ = seed_create_alternative(app, &local, "spike").await;
        seed_edit(app, &local, |s| {
            s.title = "Spike prototype".into();
        })
        .await;
        seed_commit(app, &local, "Spike experiment").await;
    }
}

use semio_s_artifact_vcs_vcs_editor::editor::vcs::*;
use crate::unit_tests::context::{action_args, app, dispatch, no_args, seeded_envelope, settle_action, settle_reserved};
use semio_plugin::artifact_app_laws::meta;
use semio_plugin::PluginApp;
use serde_json::{from_str as parse, Value};
use store::HistoryColumn;

static RETAINED_LIMITS: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../🧫️fixtures/🧫️retained-command-limits/🔣️.json"));
static RETAINED_EDIT_LIMITS: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../🧫️fixtures/✍️retained-edit-limits/🔣️.json"));
static RETAINED_ROUTES: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../../🧫️fixtures/🛣️retained-command-routes.json"));

//#region 🔖️CommandSurface
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every row's
/// wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to hold.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_match_the_declared_manifest_actions() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    let mut declared: Vec<&str> = VcsCommand::TOOL_JOB_IDS.to_vec();
    declared.sort_unstable();
    assert_eq!(sorted, declared, "every VcsCommand row must be covered by every_command()");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword — the
/// undeclared host-pushed command). This is what a missing `#[dsl(keyword = ..)]` on a payload struct
/// silently breaks (the record prints with no keyword at all and no longer parses).
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_wire_keyword() {
    for command in every_command() {
        let id = command.command_id();
        let expected = if id == "noOperation" { "no-operation".to_string() } else { id.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect() };
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected, "wire keyword drifted for command {id}: {printed:?}");
    }
}

// 🧷️ No `VcsCommand` payload has an `Option` field (unlike flow's `AddWidget`/`SetGridVisible`), so
// there is no `None`/`Some`-distinguishing wire case here and no
// `optional_field_rows_keep_their_pre_migration_bytes`-style pinning test is needed.

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order. Matches the pilot's
/// wire baseline dump byte-for-byte (ticket `🧪️wire-baseline-before.txt`).
pub(crate) fn every_command() -> Vec<VcsCommand> {
    vec![
        VcsCommand::IncrementCounter(increment_counter::IncrementCounter {}),
        VcsCommand::RenameVcs(rename_vcs::RenameVcs { title: "Renamed".into() }),
        VcsCommand::ChangeCounter(change_counter::ChangeCounter { value: 7 }),
        VcsCommand::ChangeStatus(change_status::ChangeStatus { status: "reviewed".into() }),
        VcsCommand::ChangeNotes(change_notes::ChangeNotes { notes: "Jotted".into() }),
        VcsCommand::TextEdit(text_edit::TextEdit { text: "{}".into() }),
        VcsCommand::Edit(edit_command::Edit { text: "{}".into() }),
        VcsCommand::NoOperation(no_operation::NoOperation {}),
        VcsCommand::CanvasPointerDown(canvas_pointer_down::CanvasPointerDown {}),
        VcsCommand::CanvasPointerMove(canvas_pointer_move::CanvasPointerMove { samples: vec![[1.0, 2.0], [3.0, 4.0]] }),
        VcsCommand::CanvasPointerUp(canvas_pointer_up::CanvasPointerUp { cancelled: false }),
        VcsCommand::CanvasWheel(canvas_wheel::CanvasWheel {}),
        VcsCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: semio_s_artifact_vcs_vcs_editor::examples::demo::ID.into() }),
        VcsCommand::ExportFile(export_file::ExportFile { format: "csv".into() }),
        VcsCommand::ImportFileRequest(import_file_request::ImportFileRequest {}),
        VcsCommand::ImportFile(import_file::ImportFile { name: "vcs.csv".into(), payload: "title\nImported\n".into() }),
    ]
}

#[test]
fn bounded_command_factory_matches_the_language_neutral_maximum_oracle() {
    let fixture: Value = parse((*RETAINED_LIMITS)).expect("VCS retained limits decode");
    let maximum = fixture.get("maximumTextBytes").and_then(Value::as_u64).expect("maximumTextBytes") as usize;
    let additional = fixture.get("rejectedAdditionalBytes").and_then(Value::as_u64).expect("rejectedAdditionalBytes") as usize;
    let expected_items = fixture.get("expectedWorkItems").and_then(Value::as_u64).expect("expectedWorkItems") as usize;
    let tool_ids = fixture.get("toolIds").and_then(Value::as_array).expect("toolIds").iter().map(|value| value.as_str().expect("tool id")).collect::<Vec<_>>();
    assert_eq!(maximum, VCS_BOUNDED_RAW_BYTES);
    assert_eq!(expected_items, VCS_BOUNDED_WORK_ITEMS);
    assert_eq!(tool_ids, VCS_BOUNDED_TOOL_IDS);
    let snapshot = VcsPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let interaction = protocol::InteractionState::default();
    let accepted = VcsCommand::ChangeNotes(change_notes::ChangeNotes { notes: "v".repeat(maximum) });
    let rejected = VcsCommand::ChangeNotes(change_notes::ChangeNotes { notes: "v".repeat(maximum + additional) });
    assert_eq!(vcs_bounded_extent(&accepted, &snapshot, &interaction), Some(expected_items));
    assert_eq!(vcs_bounded_extent(&rejected, &snapshot, &interaction), None);
    let factory = VcsBoundedCommandJobFactory::new("s.vcs.vcs@1/*#editor");
    assert_eq!(factory.execution_contract(), ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500));
    assert!(VcsPlayApp::command_from_action("changeNotes", Some((action_args([("value", "v".repeat(maximum + additional))])).clone()), None).is_err());
}

#[test]
fn retained_factories_publish_only_their_exact_declared_lanes() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let fixture: Value = parse((*RETAINED_ROUTES)).expect("VCS retained route fixture decodes");
    let routes = fixture.get("routes").and_then(Value::as_array).expect("routes");
    assert_eq!(routes.len(), VCS_BOUNDED_PUBLICATION_CONTRACTS.len() + VCS_RESUMABLE_PUBLICATION_CONTRACTS.len() + VCS_FILE_PUBLICATION_CONTRACTS.len());
    assert_eq!(<VcsFileCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS, VCS_FILE_PUBLICATION_CONTRACTS);
    assert_eq!(<VcsBoundedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS, VCS_BOUNDED_PUBLICATION_CONTRACTS);
    assert_eq!(<VcsResumableCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS, VCS_RESUMABLE_PUBLICATION_CONTRACTS);
    for route in routes {
        let id = route.get("id").and_then(Value::as_str).expect("route id");
        let lane = route.get("lanes").and_then(Value::as_array).and_then(|lanes| lanes.first()).and_then(Value::as_str).expect("route lane");
        let contract = VCS_BOUNDED_PUBLICATION_CONTRACTS.iter().chain(VCS_RESUMABLE_PUBLICATION_CONTRACTS).chain(VCS_FILE_PUBLICATION_CONTRACTS).find(|row| row.tool_id == id).expect("route contract");
        let expected = match lane {
            "Artifact" => ArtifactToolPublicationLane::Artifact,
            "Config" => ArtifactToolPublicationLane::Config,
            "HostOnly" => ArtifactToolPublicationLane::HostOnly,
            _ => panic!("unknown fixture lane"),
        };
        assert_eq!(contract.lanes, &[expected]);
    }
    assert_eq!(VCS_BOUNDED_PUBLICATION_CONTRACTS.iter().find(|row| row.tool_id == "noOperation").map(|row| row.lanes), Some(&[ArtifactToolPublicationLane::HostOnly][..]));
    assert!(VCS_RESUMABLE_PUBLICATION_CONTRACTS.iter().all(|row| row.lanes == [ArtifactToolPublicationLane::Artifact]));
}

#[test]
fn one_item_store_preparation_rejects_non_document_lanes() {
    use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory;
    let artifact = store::cold_mutation_apply_preparation_factory::<VcsSnapshot, VcsDemoMutation>();
    let config = store::cold_mutation_apply_preparation_factory::<VcsDemoConfig, VcsDemoConfigMutation>();
    assert!(artifact.preflight(&semio_s_artifact_vcs_vcs_editor::mutations::change_counter(1), store::os_store::store_schema::HistoryLane::Document).is_ok());
    assert!(artifact.preflight(&semio_s_artifact_vcs_vcs_editor::mutations::change_counter(1), store::os_store::store_schema::HistoryLane::Interaction).is_err());
    let mutation = VcsDemoConfigMutation::Noop;
    assert!(config.preflight(&mutation, store::os_store::store_schema::HistoryLane::Document).is_ok());
    assert!(config.preflight(&mutation, store::os_store::store_schema::HistoryLane::Interaction).is_err());
}

#[test]
fn action_bridge_covers_all_vcs_owned_commands_and_rejects_unknown_actions() {
    let rows = [
        ("incrementCounter", no_args()),
        ("renameVcs", action_args([("value", "next".to_string())])),
        ("changeCounter", action_args([("value", "3".to_string())])),
        ("changeStatus", action_args([("value", "next".to_string())])),
        ("changeNotes", action_args([("value", "next".to_string())])),
        ("textEdit", action_args([("text", "{}".to_string())])),
        ("edit", action_args([("text", "{}".to_string())])),
        ("noOperation", no_args()),
        ("canvasPointerDown", no_args()),
        ("canvasPointerMove", semio_framework_value::DslValue::Object(vec![("samples".into(), semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::float(1.0), semio_framework_value::DslValue::float(2.0)])]))])),
        ("canvasPointerUp", semio_framework_value::DslValue::Object(vec![("cancelled".into(), semio_framework_value::DslValue::Bool(false))])),
        ("canvasWheel", no_args()),
        ("setActiveExample", action_args([("exampleId", semio_s_artifact_vcs_vcs_editor::examples::demo::ID.to_string())])),
        ("exportFile", action_args([("format", "csv".to_string())])),
        ("importFileRequest", no_args()),
        ("importFile", action_args([("name", "vcs.csv".to_string()), ("payload", "title\nImported\n".to_string())])),
    ];
    let mut bridged: Vec<&str> = rows.iter().map(|(id, _)| *id).collect();
    bridged.sort_unstable();
    let mut declared: Vec<&str> = VcsCommand::TOOL_JOB_IDS.to_vec();
    declared.sort_unstable();
    assert_eq!(bridged, declared, "every VcsCommand row must have an action-bridge row here");
    for (id, args) in rows {
        assert_eq!(VcsPlayApp::command_from_action(id, Some((args).clone()), None).expect("declared action bridge").command_id(), id);
    }
    assert!(VcsPlayApp::command_from_action("unknown", None, None).is_err());
}

/// 🧵️ LAW (design L4 / §2 D): the pointer wire carries its batch and its release flag explicitly — a move keeps every
/// `[x, y]` sample in order and the bounded extent prices each one; a move without `samples`, a malformed sample or a
/// release without `cancelled` is refused as `app.command.invalid-args`, never folded or defaulted.
#[test]
fn canvas_pointer_wire_requires_samples_and_cancelled() {
    let f = semio_framework_value::DslValue::float;
    let pair = |x: f64, y: f64| semio_framework_value::DslValue::Array(vec![f(x), f(y)]);
    let batched = semio_framework_value::DslValue::Object(vec![("x".into(), f(3.0)), ("y".into(), f(4.0)), ("samples".into(), semio_framework_value::DslValue::Array(vec![pair(1.0, 1.5), pair(3.0, 4.0)]))]);
    let VcsCommand::CanvasPointerMove(moved) = VcsPlayApp::command_from_action("canvasPointerMove", Some((batched).clone()), None).expect("batched move") else { panic!("move") };
    assert_eq!(moved.samples, vec![[1.0, 1.5], [3.0, 4.0]]);
    assert_eq!(moved.last_sample(), Some([3.0, 4.0]));
    let snapshot = VcsPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    let interaction = protocol::InteractionState::default();
    assert_eq!(vcs_bounded_extent(&VcsCommand::CanvasPointerMove(moved), &snapshot, &interaction), Some(VCS_BOUNDED_WORK_ITEMS), "two samples are priced within the bounded raw budget");
    let refused = |action: &str, args: Option<&semio_framework_value::DslValue>| VcsPlayApp::command_from_action(action, args, None).err().map(|fault| fault.code);
    let invalid = Some(semio_plugin::FaultCode::new("app.command.invalid-args"));
    let unbatched = semio_framework_value::DslValue::Object(vec![("x".into(), f(5.0)), ("y".into(), f(6.0))]);
    assert_eq!(refused("canvasPointerMove", Some(&unbatched)), invalid, "a move without `samples` is refused");
    assert_eq!(refused("canvasPointerMove", None), invalid, "a bare move is refused");
    let malformed = semio_framework_value::DslValue::Object(vec![("samples".into(), semio_framework_value::DslValue::Array(vec![pair(1.0, 2.0), semio_framework_value::DslValue::Array(vec![f(3.0)])]))]);
    assert_eq!(refused("canvasPointerMove", Some(&malformed)), invalid, "a malformed sample refuses the batch");
    assert_eq!(refused("canvasPointerUp", Some(&unbatched)), invalid, "a release without `cancelled` is refused");
    let flag = |cancelled: bool| semio_framework_value::DslValue::Object(vec![("cancelled".into(), semio_framework_value::DslValue::Bool(cancelled))]);
    let VcsCommand::CanvasPointerUp(released) = VcsPlayApp::command_from_action("canvasPointerUp", Some((flag(false)).clone()), None).expect("release") else { panic!("up") };
    assert!(!released.cancelled);
    let VcsCommand::CanvasPointerUp(released) = VcsPlayApp::command_from_action("canvasPointerUp", Some((flag(true)).clone()), None).expect("cancel") else { panic!("up") };
    assert!(released.cancelled);
    assert_eq!(refused("unknown", None), Some(semio_plugin::FaultCode::new("app.command.unsupported")));
}

#[test]
fn resumable_text_edit_matches_the_serde_json_batch_oracle() {
    let fixture: Value = parse((*RETAINED_EDIT_LIMITS)).expect("VCS retained edit limits decode");
    assert_eq!(fixture.get("toolIds").and_then(Value::as_array).expect("toolIds").iter().map(|value| value.as_str().expect("tool id")).collect::<Vec<_>>(), VCS_RESUMABLE_TOOL_IDS);
    assert_eq!(fixture.get("maximumTextBytes").and_then(Value::as_u64), Some(VCS_BOUNDED_RAW_BYTES as u64));
    assert_eq!(fixture.get("maximumTags").and_then(Value::as_u64), Some(VCS_EDIT_MAXIMUM_TAGS as u64));
    assert_eq!(fixture.get("maximumOutputBytes").and_then(Value::as_u64), Some(VCS_EDIT_MAXIMUM_OUTPUT_BYTES as u64));
    assert_eq!(fixture.get("maximumWorkItems").and_then(Value::as_u64), Some(VCS_EDIT_MAXIMUM_WORK_ITEMS as u64));

    let mut current = VcsPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    current.title = "before".into();
    current.tags = vec!["keep".into(), "remove".into()];
    let mut next = current.clone();
    next.title = "after".into();
    next.counter = 42;
    next.tags = vec!["keep".into(), "add".into()];
    let text = serde_json::to_string(&next).expect("serde_json oracle encodes next snapshot");
    let command = VcsCommand::TextEdit(text_edit::TextEdit { text: text.clone() });
    let expected = edit_command::text_edit_operations(&text, &current);
    let mut work = VcsEditCommandWork::new("textEdit");
    let mut turns = 0;
    let actual = loop {
        turns += 1;
        if let Some(emit) = work.advance(&command, &current).expect("resumable edit turn") {
            break emit;
        }
        assert!(turns <= VCS_EDIT_MAXIMUM_WORK_ITEMS);
    };
    assert!(turns > 1, "text edit must cross real scheduler turns");
    assert_eq!(actual.artifact_mutations, expected.artifact_mutations);
}

#[test]
fn resumable_text_edit_enforces_maximum_plus_one_and_retires_incrementally() {
    use semio_plugin::retained_command::ArtifactCommandWork;
    let fixture: Value = parse((*RETAINED_EDIT_LIMITS)).expect("VCS retained edit limits decode");
    let maximum = fixture.get("maximumTextBytes").and_then(Value::as_u64).expect("maximumTextBytes") as usize;
    let additional = fixture.get("rejectedAdditionalBytes").and_then(Value::as_u64).expect("rejectedAdditionalBytes") as usize;
    assert!(VcsPlayApp::command_from_action("textEdit", Some((action_args([("text", "x".repeat(maximum + additional))])).clone()), None).is_err());
    let mut oversized_snapshot = VcsPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    oversized_snapshot.tags = (0..=VCS_EDIT_MAXIMUM_TAGS).map(|index| format!("tag-{index}")).collect();
    let command = VcsCommand::Edit(edit_command::Edit { text: "{}".into() });
    assert_eq!(vcs_edit_extent(&command, &oversized_snapshot, &protocol::InteractionState::default()), None);

    let mut work = VcsEditCommandWork::new("edit");
    work.next = Some(VcsSnapshot { tags: vec!["retire".into()], ..VcsPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births") });
    work.current_tags.insert("current".into());
    work.next_tags.insert("next".into());
    work.mutations.push(semio_s_artifact_vcs_vcs_editor::mutations::add_tag("mutation".into()));
    work.begin_close();
    let mut turns = 0;
    while !work.terminal_is_empty() {
        turns += 1;
        let copy = work.next_close_copy_byte_demand().expect("quoted copy demand");
        let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: copy.max(VCS_EDIT_MAXIMUM_OUTPUT_BYTES), maximum_capacity_bytes: work.next_close_capacity_byte_demand(copy).expect("quoted capacity demand"), maximum_release_bytes: work.next_close_release_byte_demand().expect("quoted release demand"), maximum_depth: work.next_close_depth_demand().expect("quoted depth demand").max(1) };
        let step = semio_framework_job::close_with_self_funded_context(grant, |cx| work.close_step(cx)).expect("original fixture close turn");
        assert!(!matches!(step, semio_framework_job::InteractiveJobCloseStep::Blocked));
        assert!(step.progress().fits(grant));
        assert!(turns < 4_096);
    }
    assert!(turns >= 2, "the nested owners must retire through separate close grants");
}

#[test]
fn every_resumable_edit_turn_stays_below_the_interaction_ceiling() {
    let mut current = VcsPlayApp::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births");
    current.tags = (0..64).map(|index| format!("current-{index:04}-{}", "x".repeat(32))).collect();
    let mut next = current.clone();
    next.notes = "n".repeat(256);
    next.tags.rotate_left(1);
    next.tags.push("z".repeat(4_096));
    let command = VcsCommand::TextEdit(text_edit::TextEdit { text: serde_json::to_string(&next).expect("maximum-turn fixture") });
    assert!(vcs_edit_text(&command).expect("text").len() <= VCS_BOUNDED_RAW_BYTES);
    let mut work = VcsEditCommandWork::new("textEdit");
    loop {
        let started = std::time::Instant::now();
        let step = work.advance(&command, &current).expect("timed edit turn");
        assert!(started.elapsed().as_micros() < 8_000, "one VCS edit turn exceeded 8 ms");
        if step.is_some() {
            break;
        }
    }
}
/// ⌨️ LAW: a typing run far longer than the store's fixed applied-edit ledger (64) — the SDK typing run (1137 typed
/// characters with pauses, caret moves and corrections) typed inside the snapshot's `notes` string, so every changed key
/// delivers the whole snapshot JSON the vcs text editor shows as one `textEdit` typing delivery — is ONE run (design §13.2 of
/// ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING): no key lands while it is open, the idle commit lands it as ONE edit
/// stamped with its `TransactionRef`, and ONE undo reverts the whole run, ONE redo restores it (ticket 26/09/23 F1: the
/// retained edit work emitted one uncoalesced edit per keystroke).
#[semio_framework_async_macros::async_test]
async fn a_typing_run_longer_than_the_edit_ledger_saves_and_undoes_as_one_step() {
    let mut original_caller=semio_plugin::artifact_app_laws::OriginalFixtureCaller::admit().expect("closed original coupled fixture caller");let mut original_context=original_caller.context();let cx=&mut original_context;let result=async{
    let run = semio_plugin::artifact_app_laws::typing_run();
    assert!(run.texts.len() > 64 * 10, "the run must outlast the edit ledger many times over");
    let mut instance = app().await;
    dispatch(&mut instance, VcsCommand::ChangeNotes(change_notes::ChangeNotes { notes: run.initial.clone() })).await;
    let start = instance.snapshot().expect("snapshot");
    assert_eq!(start.notes, run.initial);
    let window = semio_plugin::ViewModel { window_id: Some("vcs-editor-main".into()), window_instances: vec![semio_plugin::ViewWindowInstance { id: "vcs-editor-main".into(), window_kind_id: editor::VCS_PLAY_WINDOW_EDITOR.into() }], ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let typing_meta = semio_plugin::ActionMeta { view_state: Some(window), ..meta("local") };
    let buffer = (semio_plugin::TYPING_BUFFER_ARG.to_string(), semio_framework_value::DslValue::String("vcs.editor".into()));
    let edits = instance.edit_transactions().len();
    let mut now = 50_000;
    for (index, notes) in run.texts.iter().enumerate() {
        let mut next = start.clone();
        next.notes = notes.clone();
        now += 40;
        instance.set_tool_clock_ms(Some(now));
        let args = semio_framework_value::DslValue::Object(vec![("text".into(), semio_framework_value::DslValue::String(serde_json::to_string(&next).expect("snapshot json"))), buffer.clone()]);
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "textEdit", Some(args.clone()), &typing_meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("keystroke {index} was refused: {fault:?}"));
        settle_action(&mut instance, admitted).await;
        semio_plugin::artifact_app_laws::drain_maintenance_pressure(&mut *instance,cx);
    }
    assert_eq!(instance.rendered_snapshot().notes, run.expected, "every render reads the open run");
    assert_eq!((instance.snapshot().expect("snapshot").notes, instance.edit_transactions().len()), (run.initial.clone(), edits), "no key lands while the run is open");
    instance.set_tool_clock_ms(Some(now + 750));
    let commit = semio_framework_value::DslValue::Object(vec![buffer.clone(), (semio_plugin::TYPING_COMMIT_ARG.into(), semio_framework_value::DslValue::String("idle".into()))]);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "textEdit", Some(commit.clone()), &typing_meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("the idle commit");
    settle_action(&mut instance, admitted).await;
    assert_eq!(instance.snapshot().expect("snapshot").notes, run.expected);
    let transactions = instance.edit_transactions();
    assert_eq!(transactions.len(), edits + 1, "the run lands as ONE edit");
    assert!(transactions.last().cloned().flatten().is_some_and(|transaction| transaction.tool.ends_with("#textEdit")), "the edit carries the run's TransactionRef: {transactions:?}");
    for (verb, expected) in [("undo", &run.initial), ("redo", &run.expected)] {
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, verb, None, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{verb} admission: {fault:?}"));
        settle_reserved(&mut instance, admitted).await;
        assert_eq!(&instance.snapshot().expect("snapshot").notes, expected, "one {verb} moves the whole run");
    }
    }.await;let fuel=cx.fuel_remaining();drop(original_context);original_caller.retire(fuel).expect("original coupled fixture caller closes");result
}

//#endregion 🔖️CommandSurface

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = serde_json::to_string(&create_vcs_app()).expect("app definition json");
    for id in [editor::VCS_PLAY_WINDOW_EDITOR, history::VCS_PLAY_WINDOW_HISTORY] {
        assert!(json.contains(id), "window kind {id} missing from the manifest: {json}");
    }
    assert!(json.contains(edit::VCS_PLAY_MODE_EDIT), "mode missing from the manifest");
    for body in [VCS_PLAY_BODY_ARTIFACT, VCS_PLAY_BODY_INSPECTION] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("vcs.vcs"), "artifact kind missing from the manifest");
}

/// 🧪️ The registry-enforced app (View/Shell kind discipline) must still dispatch every declared
/// manifest action — exercises `context::app_with_registry`, the counterpart to the bare `app()`
/// every other node's tests use.
#[semio_framework_async_macros::async_test]
async fn registry_enforced_app_dispatches_a_declared_action() {
    use crate::unit_tests::context::app_with_registry;
    let mut instance = app_with_registry().await;
    let before = instance.snapshot().expect("materialize snapshot").counter;
    dispatch(&mut instance, VcsCommand::IncrementCounter(increment_counter::IncrementCounter {})).await;
    assert_eq!(instance.snapshot().expect("materialize snapshot").counter, before + 1);
}
//#endregion 🔖️ManifestSanity

//#region 🔖️Interaction
/// 🕹️ The "history" domain is declared `HierarchyProvider::Flat`, Pick-only, and scoped to the
/// history window kind — see `VCS_INTERACTION_HISTORY`'s doc comment for why this is entity
/// selection over checkpoints, not the per-row `checkoutCheckpoint`/`switchAlternative` navigation.
#[semio_framework_async_macros::async_test]
async fn history_interaction_domain_is_declared_flat_and_scoped_to_the_history_window() {
    let definition = create_vcs_app();
    let history_domain = definition.interactions.iter().find(|interaction| interaction.id == VCS_INTERACTION_HISTORY).expect("history interaction domain declared");
    assert!(matches!(history_domain.hierarchy, HierarchyProvider::Flat));
    assert!(!history_domain.selection.transitive, "checkpoints have no selectable-entity nesting");
    assert_eq!(history_domain.granularities.iter().map(|granularity| granularity.id.as_str()).collect::<Vec<_>>(), ["commit", "alternative"]);
    let history_window = definition.window_kinds.iter().find(|window| window.id == history::VCS_PLAY_WINDOW_HISTORY).expect("history window kind declared");
    assert!(history_window.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == VCS_INTERACTION_HISTORY), "history window must reference the history interaction domain");
    let editor_window = definition.window_kinds.iter().find(|window| window.id == editor::VCS_PLAY_WINDOW_EDITOR).expect("editor window kind declared");
    assert!(editor_window.interactions.is_empty(), "the editor window has no checkpoint tree, so no interaction domain is scoped to it");
}
//#endregion 🔖️Interaction

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn seeded_history_has_checkpoints() {
    let instance = app().await;
    let envelope = seeded_envelope(&instance).await;
    assert!(envelope.vcs.alternatives.len() >= 5, "expected >=5 alternatives, got {}", envelope.vcs.alternatives.len());
    assert!(envelope.vcs.checkpoints.len() >= 14, "expected >=14 checkpoints, got {}", envelope.vcs.checkpoints.len());
    let mut children_by_parent: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for checkpoint in &envelope.vcs.checkpoints {
        if let Some(parent_id) = &checkpoint.parent_id {
            *children_by_parent.entry(parent_id.clone()).or_insert(0) += 1;
        }
    }
    assert!(children_by_parent.values().any(|count| *count >= 2), "seed must contain a real fork (a checkpoint with >=2 children)");
    let lanes: std::collections::HashSet<usize> = store::build_history_columns(&envelope).await.into_iter().map(|column: HistoryColumn| column.lane).collect();
    assert!(lanes.len() >= 3, "expected >=3 distinct swimlanes, got {lanes:?}");
}

#[semio_framework_async_macros::async_test]
async fn checkout_then_commit_forks_across_actions() {
    let mut instance = app().await;
    let envelope_before = seeded_envelope(&instance).await;
    let root_checkpoint_id = envelope_before.vcs.checkpoints[0].id.clone();
    let children_of_root_before = envelope_before.vcs.checkpoints.iter().filter(|checkpoint| checkpoint.parent_id.as_deref() == Some(root_checkpoint_id.as_str())).count();

    let checkout = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "checkoutCheckpoint", Some(action_args([("checkpointId", root_checkpoint_id.clone())])), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("checkout");
    assert!(checkout.mutations.is_empty(), "history actions never emit KernelMutations");
    settle_action(&mut instance, checkout).await;

    dispatch(&mut instance, VcsCommand::IncrementCounter(increment_counter::IncrementCounter {})).await;
    let commit = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "commitCheckpoint", Some(action_args([("message", "forked from root".to_string())])), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("commit");
    settle_action(&mut instance, commit).await;

    let envelope_after = seeded_envelope(&instance).await;
    let children_of_root_after = envelope_after.vcs.checkpoints.iter().filter(|checkpoint| checkpoint.parent_id.as_deref() == Some(root_checkpoint_id.as_str())).count();
    assert_eq!(children_of_root_after, children_of_root_before + 1, "checking out the root then committing through actions must add a new fork of the root, not extend the trunk");
}

/// 🕹️ The per-row command actions of the artifact panel dispatch the framework-owned history ids: the first checkpoint
/// row's verb and entity argument, taken from the rendered row itself, move this viewer's head through the framework
/// action (`checkoutCheckpoint`) without emitting any document mutation.
#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_row_actions_dispatch_the_framework_history_ids() {
    let mut instance = app().await;
    let envelope = seeded_envelope(&instance).await;
    let columns = store::build_history_columns(&envelope).await;
    let history = semio_plugin::HistoryView { columns, ..semio_plugin::HistoryView::empty() };
    let tree = panels::document::render(&history, vcs_play_labels_en(), &semio_plugin::TreeWindows::unhosted()).expect("document tree");
    let section = tree.children.iter().find(|child| child.key.as_str() == "vcs-play-document.checkpoints").expect("checkpoints");
    let row = section.children.iter().next().expect("a checkpoint row");
    let semio_plugin::Component::TreeItem(props) = &row.component else { panic!("tree item") };
    let verb = props.row_actions.iter().next().expect("row action").verb.as_str().to_string();
    assert_eq!(verb, "checkoutCheckpoint");
    let target = props.target.as_ref().expect("row target");
    let (_, semio_plugin::UiValue::Text(checkpoint_id)) = target.args.as_ref().expect("args").iter().find(|(key, _)| key.as_str() == "checkpointId").expect("checkpointId") else { panic!("checkpoint id text") };
    let checkout = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, &verb, Some(action_args([("checkpointId", checkpoint_id.as_str().to_string())])), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("the framework owns the verb");
    assert!(checkout.mutations.is_empty());
}

fn vcs_play_labels_en() -> &'static terminology::VcsPlayLabels {
    terminology::vcs_play_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native))
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut instance = app().await;
    let before = instance.snapshot().expect("materialize snapshot").counter;
    dispatch(&mut instance, VcsCommand::IncrementCounter(increment_counter::IncrementCounter {})).await;
    assert_eq!(instance.snapshot().expect("materialize snapshot").counter, before + 1);
    let undo = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "undo", None, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("undo");
    assert!(undo.mutations.is_empty());
    let undone = settle_reserved(&mut instance, undo).await;
    assert!(undone.events.iter().any(|event| event.kind == "history-changed"));
    assert_eq!(instance.snapshot().expect("materialize snapshot").counter, before);
    let redo = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "redo", None, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("redo");
    settle_action(&mut instance, redo).await;
    assert_eq!(instance.snapshot().expect("materialize snapshot").counter, before + 1);
}

#[semio_framework_async_macros::async_test]
async fn create_and_switch_alternative_round_trip_through_the_wrapper() {
    let mut instance = app().await;
    let create = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "createAlternative", Some(action_args([("name", "trying-something".to_string())])), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("create alternative");
    assert!(create.mutations.is_empty());
    settle_action(&mut instance, create).await;
    let envelope = seeded_envelope(&instance).await;
    assert!(envelope.active_alternative_id.is_some(), "createAlternative must set an active alternative");
}
//#endregion 🔖️CrossCutting


//#region 📬️StorePreparation
/// 🧺️ One point-invertible durable item folds TWO staged rows — its `forwards` row plus the row
/// `Mutation::inverse` yields — and `ArtifactStore::fold_batch_item` compares
/// `forwards.len() + inverse.len()` against this declaration. Declaring `1` fail-closed every
/// Actions-pane `incrementCounter` with `batched item candidate failed its exact fixed fold
/// contract` while the plain dispatch lane above stayed green, which is why no test caught it
/// (ticket 26/09/18, slice F1).
#[semio_framework_async_macros::async_test]
async fn the_one_item_preflight_declares_room_for_a_point_inverse() {
    let factory = store::cold_mutation_apply_preparation_factory::<VcsSnapshot, VcsDemoMutation>();
    let footprint = store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory::preflight(&*factory, &semio_s_artifact_vcs_vcs_editor::mutations::change_counter(1), store::os_store::store_schema::HistoryLane::Document)
        .expect("the document lane admits its own counter mutation");
    assert_eq!(footprint.work_items, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS);
    assert!(footprint.is_admissible());
    assert!(
        store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory::preflight(&*factory, &semio_s_artifact_vcs_vcs_editor::mutations::change_counter(1), store::os_store::store_schema::HistoryLane::Interaction).is_err(),
        "the declared lane is part of the envelope the factory admits"
    );
}
//#endregion 📬️StorePreparation

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}

/// ⚖️ LAW: one imported file is one edit of document mutations — tag order survives, what the table lacks stays, and one undo reverts it.
#[semio_framework_async_macros::async_test]
async fn importing_a_file_is_one_undoable_edit() {
    let mut instance = app().await;
    let before = instance.snapshot().expect("snapshot");
    let edits = instance.edit_transactions().len();
    let payload = "title,counter,tags\nImported,7,b;a\n".to_string();
    assert!(dispatch(&mut instance, VcsCommand::ImportFile(import_file::ImportFile { name: "vcs.csv".into(), payload })).await.edited_document());
    let after = instance.snapshot().expect("snapshot");
    assert_eq!((after.title.as_str(), after.counter, after.tags.clone()), ("Imported", 7, vec!["b".to_string(), "a".to_string()]));
    assert_eq!((after.notes, after.status), (before.notes.clone(), before.status.clone()));
    assert_eq!(instance.edit_transactions().len(), edits + 1);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut instance.0, "undo", None, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), instance.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("undo");
    settle_action(&mut instance, admitted).await;
    assert_eq!(instance.snapshot().expect("snapshot"), before);
}

#[semio_framework_async_macros::async_test]
async fn editor_action_rows_wrap_and_keep_history_bindings() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🎛️history-row.json")).unwrap();
    for (locale, language) in [(semio_ui_locale::Locale::En, "en"), (semio_ui_locale::Locale::De, "de")] {
        let labels = terminology::vcs_play_labels(&semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native));
        let root = editor::render(&VcsSnapshot::default(), labels).expect("VCS editor");
        for key in ["vcs-play-editor.increment-row", "vcs-play-editor.commit-row", "vcs-play-editor.history-row"] {
            let row = root.children.iter().find(|node| node.key.as_str() == key).expect("editor action row");
            let semio_ui_contract::LayoutSpec::Stack(layout) = &row.layout else { panic!("action row is a stack") };
            assert_eq!(layout.wrap, fixture["wrap"].as_bool().unwrap());
            assert_eq!(layout.gap, semio_ui_contract::SpaceToken::None);
        }
        let history = root.children.iter().find(|node| node.key.as_str() == "vcs-play-editor.history-row").unwrap();
        for (node, (label, action)) in history.children.iter().zip([("previous", "undo"), ("next", "redo")]) {
            let semio_plugin::Component::Button(button) = &node.component else { panic!("history action is a button") };
            assert_eq!(button.label.0.as_str(), fixture[language][label].as_str().unwrap());
            assert!(node.bindings.iter().any(|binding| binding.action.name.as_str() == action));
        }
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(root)).expect("fixture projection");
    }
}
