use semio_framework_test_fixtures::fixture_text;

pub(crate) mod context {
    use semio_plugin::app::EditorApp;
    use semio_plugin::WindowMeasure;
    use crate::op::WriterMutation;
    use crate::WriterSnapshot;
    use crate::editor::writer::{WriterCommand, WriterPlayApp, create_writer_app, WRITER_PLAY_WINDOW_KIND};
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, new_app_with_registry_and_members as framework_new_app_with_registry_and_members, settle_registered_typed_operation};
    use semio_plugin::{InvocationResult, PluginApp, VcsArtifactApp, ViewModel, ViewWindowInstance};
    
    pub const WRITER_TEST_WINDOW_ID: &str = "writer-main-test";
    
    pub fn main_window_view() -> ViewModel {
        ViewModel { window_id: Some(WRITER_TEST_WINDOW_ID.into()), window_instances: vec![ViewWindowInstance { id: WRITER_TEST_WINDOW_ID.into(), window_kind_id: WRITER_PLAY_WINDOW_KIND.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
    }
    
    /// 🏔️ WriterPlayApp implements the AUTHORING trait ArtifactEditor, not the runtime ArtifactApp --
    /// EditorApp<WriterPlayApp> (SDK adapter, contract 2.1) is the real ArtifactApp implementor
    /// VcsArtifactApp wraps, the same way PluginBuilder::editor::<WriterPlayApp> builds it.
    type MountedWriterApp = VcsArtifactApp<EditorApp<WriterPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>;

    /// 🔒️ Self-closing app handle: every registry-backed app owns Stores that must retire through the
    /// bounded close protocol before drop (`artifact store reached Drop without its exact terminal-empty
    /// shallow-shell witness`), so `Drop` runs `close_registered_fixture_app` for every test that returns
    /// early — a panicking test leaves the witness alone so the FIRST failure stays the reported one.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct WriterApp(pub MountedWriterApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

    impl std::ops::Deref for WriterApp {
        type Target = MountedWriterApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for WriterApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for WriterApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    /// 🧪️ Constructs the Writer app with its declared command registry.
    pub async fn new_app() -> WriterApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = framework_new_app_with_registry_and_members::<EditorApp<WriterPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(writer_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        WriterApp(app, scope)
    }
    
    /// 📱️ Adapts create_writer_app's AppDefinition (contract 2.4) into the App { definition, examples }
    /// shape artifact_app_laws::new_app_with_registry/assert_declared_actions_bridge_to_commands still expect --
    /// framework test context gap (framework crate outside this packet's lease), not modifiable here.
    fn writer_app_manifest_for_tests() -> semio_plugin::App {
        semio_plugin::App { definition: create_writer_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("writer", WriterPlayApp, writer_app_manifest_for_tests, "../..");
    
    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline.
    pub async fn new_app_with_registry() -> WriterApp {
        new_app().await
    }
    
    /// ✍️ Loads the canonical jack fixture into the store, returning the app ready to exercise.
    /// 🌱️ Whole-document replace is not an in-history mutation
    /// (see `reset_document_effect`'s doc comment), so `setActiveExample` no longer lands via
    /// `dispatch_typed` alone; this loads the same document pack a real host would apply from that
    /// command's `Effect::LoadDocument`, through the stepped archive load (`artifact_app_laws::load_document`) — the same
    /// technique `📐️cad`'s own `two_instances_converge_disjoint_edits_via_backbone` test uses.
    pub async fn app_with_jack() -> WriterApp {
        let mut app = new_app().await;
        let document = crate::standards::v1::subsets::any::io::text::snapshot::jack_example_document();
        let (schema, id) = (document.schema.clone(), document.id.clone());
        let envelope = store::os_store::document_materialize::create_document_envelope::<WriterSnapshot, WriterMutation>(&schema, &id, document, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
        let files = store::os_store::text_format::print_document_pack(&envelope).await.expect("print jack document pack");
        retire_writer_envelope(envelope);
        semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("load jack");
        app
    }

    /// 🧹️ A document envelope a test builds only to print a pack is a TERMINAL SHELL: `ArtifactEnvelope`
    /// asserts in `Drop` that an app-owned bounded retirement authority detached its nested owners first
    /// ("artifact envelope terminal shell reached Drop before its app-owned bounded retirement authority
    /// detached every nested owner"), and only a store ever runs that protocol. No store adopts this one,
    /// so the artifact's OWN owner catalog retires it here — the same shape `🖨️raster`'s
    /// `retire_raster_envelope` uses for exactly this fixture pattern.
    pub fn retire_writer_envelope(envelope: store::os_store::store_schema::ArtifactEnvelope<WriterSnapshot, WriterMutation>) {
        crate::editor_unit_tests::context::retire_writer_envelope(envelope);
    }
    
    pub async fn dispatch(app: &mut WriterApp, command: WriterCommand) -> InvocationResult {
        let mut meta = meta("local");
        meta.view_state = Some(main_window_view().into());
        let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        result.requested_effects.extend(drain_typed_operations(app).await);
        for effect in &result.requested_effects {
            if let semio_plugin::Effect::LoadDocument { pack, spr } = effect {
                let files = store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() };
                semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("test host applies load-document effect");
            }
        }
        result
    }

    /// ↩️ An `undo`/`redo` verb is a FRAMEWORK-RESERVED job, not a typed command: admitted, then
    /// committed through its reserved job, then published — all three steps or the projection never moves.
    pub async fn history_verb(app: &mut WriterApp, action: &str) -> InvocationResult {
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, None, &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("history verb {action} admission: {fault:?}"));
        let settled = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.unwrap_or_else(|fault| panic!("history verb {action} reserved-job commit: {fault:?}"));
        drain_typed_operations(app).await;
        settled
    }
    
    /// 🚰️ Completes every admitted retained operation and acknowledges its bounded output pages.
    ///
    /// 🧹️ Delegates to the FRAMEWORK's own settle helper rather than re-rolling the pump. The
    /// hand-rolled loop this replaces drained the lane pages, the effects, the events and the ui
    /// scopes — but never the terminal-witness outbox (`take_typed_operation_completion`), the
    /// composed-result outbox or the local interaction-query replies, all three of which
    /// `has_pending_typed_operations` COUNTS. Every writer command whose operation published no
    /// further lane page therefore spun this loop to its 30 s deadline and failed with "Writer
    /// retained operations did not finish" (fleet-brief stale-test bucket 6; the same defect
    /// ticket 26/09/09/PROCEDURAL-3D-END-TO-END fixed inside the helper). It also takes ONE page
    /// per turn where the helper drains every presented page, so a command publishing an artifact
    /// AND a config lane reported only one of them.
    pub async fn drain_typed_operations(app: &mut WriterApp) -> Vec<semio_plugin::Effect> {
        let receipt = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("Writer retained operations did not settle: {fault:?}"));
        receipt.effects
    }
    
    /// ⌨️ The main text window's typing buffer (its editor surface id).
    pub const WRITER_TYPING_BUFFER: &str = "writer.main";

    /// ⌨️ One live typing delivery of the main text window at `now_ms`: `action` with `args` plus the window's `typing` buffer,
    /// admitted and published — the window folds it into its typing run (design §13.2 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-
    /// EDITING).
    pub async fn type_delivery(app: &mut WriterApp, action: &str, mut args: Vec<(String, semio_framework_value::DslValue)>, now_ms: u64) -> InvocationResult {
        let mut meta = meta("local");
        meta.view_state = Some(main_window_view().into());
        args.push((semio_plugin::TYPING_BUFFER_ARG.into(), semio_framework_value::DslValue::String(WRITER_TYPING_BUFFER.into())));
        app.set_tool_clock_ms(Some(now_ms));
        let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(semio_framework_value::DslValue::Object(args)), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("typing delivery {action}: {fault:?}"));
        drain_typed_operations(app).await;
        result
    }

    /// 🏁️ The host's commit signal for the main text window's run (`reason`, no edit) at `now_ms`.
    pub async fn end_typing_run(app: &mut WriterApp, action: &str, reason: &str, now_ms: u64) -> InvocationResult {
        let args = vec![(semio_plugin::TYPING_COMMIT_ARG.to_string(), semio_framework_value::DslValue::String(reason.into()))];
        type_delivery(app, action, args, now_ms).await
    }

    pub async fn render(app: &mut WriterApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &main_window_view(), app.1.cx()).await.expect("render json")
    }
    
    pub async fn main_window_measures(app: &mut WriterApp) -> Vec<WindowMeasure> {
        app.window_measures(&main_window_view()).await.get(WRITER_TEST_WINDOW_ID).cloned().expect("main window measures")
    }
}

use semio_plugin::{AppActionRegistry, ArtifactView, ConfigView, ContextMenuRequest, ContextMenuTextContext, HierarchyProvider, MediaError, MediaPayload, NoConfig, WindowMeasure};
use pack::snapshot::ArtifactPack;
use semio_plugin::app::EditorApp;
#[cfg(test)]
use serde_json::Value;
use crate::{WRITER_DOCUMENT_SCHEMA, WriterSnapshot, writer_text};
use crate::editor::writer::modes::edit::windows::main::transient::WriterMainWindowTransient;
use crate::op::WriterMutation;
use crate::editor::writer::commands::{commit_rename, engagement_input, engagement_submit, format_document, lint_document, load_document_json, open_document, request_completions, set_active_example, set_camera, set_editor_selection, set_font_px, set_line_height, set_tab_size, set_text, text_edit, text_splice, toggle_line_numbers};
use crate::editor::writer::commands::media::{ExportDocument, ImportDocumentFile, LoadDocumentRequest};
use crate::editor::writer::modes::edit;
use crate::editor::writer::editor_vocabulary::writer_io;
use crate::editor::writer::{WriterCommand, WriterPlayApp, create_writer_app};
use crate::editor::writer::{WriterArtifactPreparationFactory, writer_command_admitted, writer_command_emit, MAX_WRITER_COMMAND_RAW_BYTES, MAX_WRITER_COMMAND_TEXT_BYTES, MAX_WRITER_COMMAND_URI_BYTES, MAX_WRITER_EXAMPLE_ID_BYTES, WRITER_ARTIFACT_STORE_MAXIMUM_BYTES, WRITER_COMMAND_PAYLOAD_SCHEMA, WRITER_COMMAND_TOOL_IDS, WRITER_FILE_TOOL_IDS, WRITER_PLAY_BODY_ARTIFACT, WRITER_PLAY_BODY_CATALOGUE, WRITER_PLAY_BODY_INSPECTION, WRITER_PLAY_BODY_MAIN, WRITER_PLAY_WINDOW_KIND};
use crate::editor::writer::editor_vocabulary::{reset_document_effect, WriterChapterPayload};
use crate::editor_unit_tests::context::{new_app_with_registry, WriterApp};
use crate::editor::writer::commands::media::WRITER_DOCUMENT_TEXT_MAXIMUM_BYTES;
use semio_plugin::PluginApp;
use semio_plugin::ArtifactEditor;

async fn context_menu_items(app: &mut WriterApp, surface: Option<semio_plugin::ContextMenuSurfaceTarget>) -> Value {
    let request = ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "writer.play".into(), args: None }, surface, window_instance_id: None, point: None };
    serde_json::to_value(app.context_menu(&request, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).await).unwrap_or(Value::Null)
}

/// 🧾️ The live-load wire exactly as the host streams it: `vcs.initialPack` is the snapshot's
/// hex `ArtifactPack` SCALAR (the Writer snapshot field authority refuses anything else with
/// `writer-envelope.snapshot-pack-must-be-scalar`), the same shape the Jack/Raster/Presentation
/// live-load fixtures build.
fn writer_envelope_wire() -> Vec<u8> {
    let snapshot = crate::schema::empty_writer_snapshot();
    let snapshot_hex = <WriterSnapshot as ArtifactPack>::encode_pack(&snapshot).iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let wire = format!("{{\"schema\":\"{WRITER_DOCUMENT_SCHEMA}\",\"id\":\"writer-live-load\",\"vcs\":{{\"initialPack\":\"{snapshot_hex}\",\"edits\":[],\"changes\":[],\"checkpoints\":[],\"alternatives\":[]}},\"editMessages\":[],\"conflicts\":[]}}").into_bytes();
    let envelope = store::os_store::document_materialize::create_document_envelope(WRITER_DOCUMENT_SCHEMA, "writer-live-load", snapshot, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer);
    crate::editor_unit_tests::context::retire_writer_envelope(envelope);
    wire
}

#[test]
fn interactive_job_fixture_matches_the_exact_factory_join() {
    let fixture: Value = serde_json::from_str(fixture_text!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🎬️writer-migration/🔣️.json")).expect("language-neutral Writer migration fixture");
    assert_eq!(fixture["payloadSchema"], WRITER_COMMAND_PAYLOAD_SCHEMA);
    assert_eq!(fixture["maxRawWireBytes"], MAX_WRITER_COMMAND_RAW_BYTES);
    assert_eq!(fixture["maxWorkUnitsPerStep"], 1);
    let actions = fixture["migrated"].as_array().expect("migrated action rows").iter().map(|row| row["action"].as_str().expect("action id")).collect::<Vec<_>>();
    assert_eq!(actions, WRITER_COMMAND_TOOL_IDS);
    assert_eq!(fixture["batchOnly"].as_array().map(Vec::len), Some(0));
    assert_eq!(fixture["artifactPreparation"]["maxBaseBytes"], WRITER_ARTIFACT_STORE_MAXIMUM_BYTES);
    assert_eq!(fixture["artifactPreparation"]["maxEditTextBytes"], WRITER_DOCUMENT_TEXT_MAXIMUM_BYTES);
    assert_eq!(fixture["artifactPreparation"]["maxSpliceTextBytes"], MAX_WRITER_COMMAND_TEXT_BYTES);
    let file_tools = fixture["fileTools"].as_array().expect("file tool rows").iter().filter_map(Value::as_str).collect::<Vec<_>>();
    assert_eq!(file_tools, WRITER_FILE_TOOL_IDS);
    assert_eq!(fixture["artifactPreparation"]["workItemsPerAdvance"], 1);
    assert_eq!(fixture["artifactPreparation"]["sealedByStore"], true);
    assert_eq!(fixture["requiredLifecycle"].as_array().map(Vec::len), Some(10));
}

#[test]
fn writer_artifact_store_preparation_admits_only_the_exact_bounded_text_cohort() {
    let factory = WriterArtifactPreparationFactory::shared();
    let edit = |text: String| WriterMutation::EditText(crate::schema::mutations::EditText { text });
    let footprint = factory.preflight(&edit("after".into()), store::os_store::store_schema::HistoryLane::Document).expect("bounded Writer Artifact mutation");
    assert_eq!(footprint.work_items, store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_INVERTIBLE_WORK_ITEMS, "one point-invertible EditText declares its forward AND its inverse row");
    assert!(footprint.is_admissible());
    assert!(factory.preflight(&edit("x".repeat(WRITER_DOCUMENT_TEXT_MAXIMUM_BYTES)), store::os_store::store_schema::HistoryLane::Document).is_ok());
    assert!(factory.preflight(&edit("x".repeat(WRITER_DOCUMENT_TEXT_MAXIMUM_BYTES + 1)), store::os_store::store_schema::HistoryLane::Document).is_err());
    assert!(factory.preflight(&edit("after".into()), store::os_store::store_schema::HistoryLane::Interaction).is_err());
    let rename = |new_id: String| WriterMutation::RenameWriter(crate::schema::mutations::RenameWriter { new_id });
    assert!(factory.preflight(&rename("other".into()), store::os_store::store_schema::HistoryLane::Document).is_ok());
    assert!(factory.preflight(&rename("x".repeat(MAX_WRITER_COMMAND_URI_BYTES + 1)), store::os_store::store_schema::HistoryLane::Document).is_err());
}

#[test]
fn retained_wire_decoder_and_third_party_serde_have_command_parity() {
    let snapshot_json = semio_framework_pack_json::to_json_string(&crate::schema::empty_writer_snapshot());
    let commands = vec![
        WriterCommand::TextEdit(text_edit::TextEdit { text: "ä".into() }),
        WriterCommand::SetText(set_text::SetText { text: "bounded".into() }),
        WriterCommand::SetCamera(set_camera::SetCamera { camera: crate::WriterCamera { x: 1.0, y: 2.0, zoom: 3.0 } }),
        WriterCommand::RequestCompletions(request_completions::RequestCompletions {}),
        WriterCommand::LintDocument(lint_document::LintDocument {}),
        WriterCommand::SetEditorSelection(set_editor_selection::SetEditorSelection { start: 1, end: 2, splice: 0 }),
        WriterCommand::ToggleLineNumbers(toggle_line_numbers::ToggleLineNumbers {}),
        WriterCommand::SetFontPx(set_font_px::SetFontPx { value: 14 }),
        WriterCommand::SetLineHeight(set_line_height::SetLineHeight { value: 20 }),
        WriterCommand::SetTabSize(set_tab_size::SetTabSize { value: 4 }),
        WriterCommand::EngagementInput(engagement_input::EngagementInput { value: "Format".into() }),
        WriterCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "jack".into() }),
        WriterCommand::OpenDocument(open_document::OpenDocument { uri: "writer://brief.md".into(), text: "# Brief".into() }),
        WriterCommand::LoadDocumentJson(load_document_json::LoadDocumentJson { json: snapshot_json }),
        WriterCommand::FormatDocument(format_document::FormatDocument {}),
        WriterCommand::CommitRename(commit_rename::CommitRename { text: "renamed".into() }),
        WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("format".into()) }),
    ];
    for command in commands {
        let wire = <WriterCommand as protocol::OpBinary>::encode_op(&command).expect("owned protocol wire");
        assert!(wire.len() <= MAX_WRITER_COMMAND_RAW_BYTES);
        assert_eq!(<WriterCommand as protocol::OpBinary>::decode_op(&wire).expect("owned retained decoder"), command);
        let owned_wire = semio_framework_pack_json::to_json_string(&command);
        let oracle: Value = serde_json::from_str(&owned_wire).expect("third-party JSON decoder");
        let serde_wire = serde_json::to_string(&oracle).expect("third-party JSON encoder");
        assert_eq!(semio_framework_pack_json::from_json_str::<WriterCommand>(&serde_wire, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("owned command decoder"), command);
    }
}

fn writer_admitted(command: &WriterCommand, text: &str) -> bool {
    let snapshot = crate::writer_snapshot_with_text(WRITER_DOCUMENT_SCHEMA, "writer", "plaintext", "writer://document", text);
    writer_command_admitted(command, &snapshot, Some(&WriterMainWindowTransient::default()))
}

#[test]
fn bounded_text_admission_rejects_plus_one_current_text() {
    for command in [
        WriterCommand::TextEdit(text_edit::TextEdit { text: "changed".into() }),
        WriterCommand::SetText(set_text::SetText { text: "changed".into() }),
        WriterCommand::FormatDocument(format_document::FormatDocument {}),
        WriterCommand::CommitRename(commit_rename::CommitRename { text: "renamed".into() }),
        WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("format".into()) }),
    ] {
        assert!(writer_admitted(&command, &"x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES)));
        assert!(!writer_admitted(&command, &"x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1)));
    }
    let lint = WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("lint".into()) });
    assert!(writer_admitted(&lint, &"x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1)));
}

#[test]
fn bounded_open_document_admission_rejects_maximum_plus_one() {
    let accepted = WriterCommand::OpenDocument(open_document::OpenDocument { uri: "u".repeat(MAX_WRITER_COMMAND_URI_BYTES), text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) });
    assert!(writer_admitted(&accepted, ""));
    let snapshot = crate::schema::empty_writer_snapshot();
    assert_eq!(writer_command_emit(&accepted, &snapshot, None, None, None).expect("bounded open document emission").0.effects.len(), 1);
    for rejected in [
        WriterCommand::OpenDocument(open_document::OpenDocument { uri: "u".repeat(MAX_WRITER_COMMAND_URI_BYTES), text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1) }),
        WriterCommand::OpenDocument(open_document::OpenDocument { uri: "u".repeat(MAX_WRITER_COMMAND_URI_BYTES + 1), text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) }),
    ] {
        assert!(!writer_admitted(&rejected, ""));
    }
}

#[test]
fn bounded_host_load_and_engagement_admission_reject_plus_one() {
    let accepted = [
        WriterCommand::TextEdit(text_edit::TextEdit { text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) }),
        WriterCommand::SetText(set_text::SetText { text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) }),
        WriterCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "x".repeat(MAX_WRITER_EXAMPLE_ID_BYTES) }),
        WriterCommand::LoadDocumentJson(load_document_json::LoadDocumentJson { json: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) }),
        WriterCommand::EngagementInput(engagement_input::EngagementInput { value: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) }),
        WriterCommand::CommitRename(commit_rename::CommitRename { text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES) }),
        WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES)) }),
    ];
    for command in &accepted {
        assert!(writer_admitted(command, ""));
    }
    let rejected = [
        WriterCommand::TextEdit(text_edit::TextEdit { text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1) }),
        WriterCommand::SetText(set_text::SetText { text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1) }),
        WriterCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "x".repeat(MAX_WRITER_EXAMPLE_ID_BYTES + 1) }),
        WriterCommand::LoadDocumentJson(load_document_json::LoadDocumentJson { json: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1) }),
        WriterCommand::EngagementInput(engagement_input::EngagementInput { value: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1) }),
        WriterCommand::CommitRename(commit_rename::CommitRename { text: "x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1) }),
        WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("x".repeat(MAX_WRITER_COMMAND_TEXT_BYTES + 1)) }),
    ];
    for command in &rejected {
        assert!(!writer_admitted(command, ""));
    }
}

fn admit_writer_envelope(app: &mut WriterApp, wire: &[u8]) -> semio_plugin::ArtifactEnvelopeDecodeOperationHandle {
    let pages = wire.len().div_ceil(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).max(1);
    let handle = app.begin_artifact_envelope_ingress(pages, wire.len().max(1)).expect("Writer live envelope ingress credits");
    for chunk in wire.chunks(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES) {
        let mut bytes = [0; store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES];
        bytes[..chunk.len()].copy_from_slice(chunk);
        let page = store::os_store::owned_schema_decode::ArtifactEnvelopeDecodePage::try_from_array(bytes, chunk.len()).expect("bounded Writer live envelope page");
        app.admit_artifact_envelope_ingress_page(handle, page).unwrap_or_else(|(fault, _page)| panic!("Writer live envelope page admission failed: {fault:?}"));
    }
    assert!(app.0.seal_artifact_envelope_ingress(handle, app.1.cx()).expect("Writer live envelope seal/submit"));
    handle
}

fn drive_writer_live_load(app: &mut WriterApp, handle: semio_plugin::ArtifactEnvelopeDecodeOperationHandle) -> semio_plugin::ArtifactEnvelopeDecodeOperationPoll {
    for _ in 0..100_000 {
        app.0.maintenance_step(app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("one Writer live maintenance turn");
        let poll = app.0.advance_artifact_envelope_load(handle, app.1.cx()).expect("Writer live load advancement");
        if matches!(poll, semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready | semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Cancelled | semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Fault) {
            return poll;
        }
        std::thread::yield_now();
    }
    panic!("Writer live envelope load did not reach terminal")
}

#[semio_framework_async_macros::async_test]
async fn writer_live_envelope_submit_pump_swap_displaced_store_and_exact_ack_succeed() {
    let mut app = context::new_app().await;
    let base_generation = app.artifact_generation_now();
    let handle = admit_writer_envelope(&mut app, &writer_envelope_wire());
    assert_eq!(handle.generation, base_generation);
    assert_eq!(drive_writer_live_load(&mut app, handle), semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Ready);
    assert_eq!(app.artifact_generation_now().0, base_generation.0 + 1);
    assert!(app.acknowledge_artifact_store_replacement(handle).expect("first exact Writer load acknowledgement"));
    assert!(!app.acknowledge_artifact_store_replacement(handle).expect("duplicate Writer load acknowledgement is a no-op"));
}

#[semio_framework_async_macros::async_test]
async fn writer_live_envelope_cancel_closes_retained_pages_without_publication() {
    let mut app = context::new_app().await;
    let base_generation = app.artifact_generation_now();
    let wire = writer_envelope_wire();
    let pages = wire.len().div_ceil(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES).max(1);
    let handle = app.begin_artifact_envelope_ingress(pages, wire.len()).expect("cancelled Writer ingress credits");
    let first = &wire[..wire.len().min(store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES)];
    let mut bytes = [0; store::os_store::owned_schema_decode::ARTIFACT_ENVELOPE_DECODE_PAGE_BYTES];
    bytes[..first.len()].copy_from_slice(first);
    let page = store::os_store::owned_schema_decode::ArtifactEnvelopeDecodePage::try_from_array(bytes, first.len()).expect("cancelled Writer first page");
    app.admit_artifact_envelope_ingress_page(handle, page).unwrap_or_else(|(fault, _page)| panic!("cancelled Writer page admission failed: {fault:?}"));
    app.cancel_artifact_envelope_load(handle).expect("cancel exact Writer ingress");
    assert_eq!(drive_writer_live_load(&mut app, handle), semio_plugin::ArtifactEnvelopeDecodeOperationPoll::Fault);
    assert_eq!(app.artifact_generation_now(), base_generation);
}

#[semio_framework_async_macros::async_test]
async fn jack_completions_use_example_fixture() {
    let json = crate::standards::v1::subsets::any::io::text::snapshot::jack_completions_json("RETURN a.", 9).unwrap_or_default();
    assert!(!json.is_empty());
}

//#region 🔖️CommandSurface
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row (`setEditorSetting`
/// legitimately covers three rows — see the `app_commands!` doc comment above), and every row's wire
/// keyword must be distinct — the cross-cutting invariant `app_commands!` is there to hold.
#[semio_framework_async_macros::async_test]
async fn command_surface_has_the_expected_row_count_and_distinct_wire_keywords() {
    let commands = every_command();
    assert_eq!(commands.len(), WriterCommand::TOOL_JOB_IDS.len(), "every WriterCommand row must be covered by every_command()");
    let mut keywords: Vec<String> = commands.iter().map(|command| protocol::OpText::print_op(command).split(' ').next().unwrap_or_default().to_string()).collect();
    keywords.sort();
    keywords.dedup();
    assert_eq!(keywords.len(), commands.len(), "every row's wire keyword must be distinct");
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ LAW: the leading token of every printed op line is the row's `dsl` wire keyword — what a
/// missing `#[dsl(keyword = ..)]` on a payload struct silently breaks (the record prints with no
/// keyword at all and no longer parses).
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_declared_wire_keyword() {
    let expectations: Vec<(&str, WriterCommand)> = vec![
        ("text-edit", WriterCommand::TextEdit(text_edit::TextEdit { text: "x".into() })),
        ("set-text", WriterCommand::SetText(set_text::SetText { text: "x".into() })),
        ("open-document", WriterCommand::OpenDocument(open_document::OpenDocument { uri: "writer://jack".into(), text: "x".into() })),
        ("load-document-json", WriterCommand::LoadDocumentJson(load_document_json::LoadDocumentJson { json: "{}".into() })),
        ("active-example", WriterCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "jack".into() })),
        ("format-document", WriterCommand::FormatDocument(format_document::FormatDocument {})),
        ("commit-rename", WriterCommand::CommitRename(commit_rename::CommitRename { text: "x".into() })),
        ("camera", WriterCommand::SetCamera(set_camera::SetCamera { camera: crate::WriterCamera::default() })),
        ("request-completions", WriterCommand::RequestCompletions(request_completions::RequestCompletions {})),
        ("lint-document", WriterCommand::LintDocument(lint_document::LintDocument {})),
        ("editor-selection", WriterCommand::SetEditorSelection(set_editor_selection::SetEditorSelection { start: 0, end: 1, splice: 0 })),
        ("toggle-line-numbers", WriterCommand::ToggleLineNumbers(toggle_line_numbers::ToggleLineNumbers {})),
        ("font-px", WriterCommand::SetFontPx(set_font_px::SetFontPx { value: 16 })),
        ("line-height", WriterCommand::SetLineHeight(set_line_height::SetLineHeight { value: 24 })),
        ("tab-size", WriterCommand::SetTabSize(set_tab_size::SetTabSize { value: 4 })),
        ("engagement-input", WriterCommand::EngagementInput(engagement_input::EngagementInput { value: "x".into() })),
        ("engagement-submit", WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: Some("x".into()) })),
        ("text-splice", WriterCommand::TextSplice(text_splice::TextSplice { start: 0, deleted: String::new(), insert: "x".into(), before: String::new(), after: String::new(), seq: 1, anchor: 1, caret: 1 })),
    ];
    for (expected_keyword, command) in expectations {
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected_keyword, "wire keyword drifted for {command:?}: {printed:?}");
    }
}

/// ✍️ Hand-built representative document — used across the app's own command-surface tests.
fn jack_snapshot() -> WriterSnapshot {
    crate::writer_snapshot_with_text("writer.document", "jack", "jack", "writer://jack", "MATCH (a:Piece)-[r:Connection]->(b:Piece)\nWHERE a.name = \"core\"\nRETURN a.name, b.name")
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(super) fn every_command() -> Vec<WriterCommand> {
    vec![
        WriterCommand::TextEdit(text_edit::TextEdit { text: "hello".into() }),
        WriterCommand::SetText(set_text::SetText { text: "MATCH (a) RETURN a".into() }),
        WriterCommand::OpenDocument(open_document::OpenDocument { uri: "writer://jack".into(), text: String::new() }),
        WriterCommand::LoadDocumentJson(load_document_json::LoadDocumentJson { json: "{}".into() }),
        WriterCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "jack".into() }),
        WriterCommand::FormatDocument(format_document::FormatDocument {}),
        WriterCommand::CommitRename(commit_rename::CommitRename { text: "piece".into() }),
        WriterCommand::SetCamera(set_camera::SetCamera { camera: crate::WriterCamera { x: 1.0, y: 2.0, zoom: 1.5 } }),
        WriterCommand::RequestCompletions(request_completions::RequestCompletions {}),
        WriterCommand::LintDocument(lint_document::LintDocument {}),
        WriterCommand::SetEditorSelection(set_editor_selection::SetEditorSelection { start: 3, end: 7, splice: 0 }),
        WriterCommand::ToggleLineNumbers(toggle_line_numbers::ToggleLineNumbers {}),
        WriterCommand::SetFontPx(set_font_px::SetFontPx { value: 16 }),
        WriterCommand::SetLineHeight(set_line_height::SetLineHeight { value: 24 }),
        WriterCommand::SetTabSize(set_tab_size::SetTabSize { value: 4 }),
        WriterCommand::EngagementInput(engagement_input::EngagementInput { value: "format".into() }),
        WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: None }),
        WriterCommand::TextSplice(text_splice::TextSplice { start: 5, deleted: String::new(), insert: "!".into(), before: "hello".into(), after: String::new(), seq: 1, anchor: 6, caret: 6 }),
        WriterCommand::ExportDocument(ExportDocument { format: "docx".into() }),
        WriterCommand::LoadDocumentRequest(LoadDocumentRequest {}),
        WriterCommand::ImportDocumentFile(ImportDocumentFile { name: "a.md".into(), payload: "# Title".into() }),
    ]
}

/// ⚖️ The rows whose `Option` fields make `None`/`Some` distinct wire cases, pinned to the exact
/// bytes captured from the pre-merge `writer_protocol` crate (this ticket's
/// `🧪️wire-baseline-before.txt`, row 22 — rows 15/16 (`ast-hover`/`text-hover`) dissolved into the
/// framework's own `ast` interaction domain and no longer exist as writer commands). A regression
/// here is a real format break, not a test-fixture mismatch.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let cases: [(WriterCommand, &str, &str); 1] = [(WriterCommand::EngagementSubmit(engagement_submit::EngagementSubmit { value: None }), "engagement-submit engagement-submit", "01120000")];
    for (command, text, hex) in cases {
        assert_eq!(protocol::OpText::print_op(&command), text);
        assert_eq!(protocol::OpBinary::encode_op(&command).expect("encode").iter().map(|b| format!("{b:02x}")).collect::<String>(), hex);
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}
//#endregion 🔖️CommandSurface

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = serde_json::to_string(&create_writer_app()).expect("app definition json");
    assert!(json.contains(WRITER_PLAY_WINDOW_KIND), "window kind missing from the manifest: {json}");
    assert!(json.contains(edit::WRITER_PLAY_MODE_EDIT), "mode missing from the manifest");
    for body in [WRITER_PLAY_BODY_ARTIFACT, WRITER_PLAY_BODY_CATALOGUE, WRITER_PLAY_BODY_INSPECTION] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("text.document"), "artifact kind missing from the manifest");
}

/// 🔣️ SDK GAP (contract 2.4): create_writer_app() now returns a bare AppDefinition -- .example(...)
/// does not exist on Editor::builder, so the "jack"/"dag.jack" example registrations this test
/// used to assert on no longer exist to assert on (App{definition,examples} no longer flows through
/// this builder path at all). Deleted rather than left compiling against a field that is gone;
/// tracked as a real regression in the migration notes, not silently dropped.
//#endregion 🔖️ManifestSanity

//#region 🔖️Interaction
/// 🕹️ The `ast` domain is declared `HierarchyProvider::Topology`, transitive on both hover and
/// selection, and scoped to writer's one window kind — the manifest side of THE TRANSITIVE
/// TEMPLATE (ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
#[semio_framework_async_macros::async_test]
async fn ast_interaction_domain_is_declared_topology_and_transitive_on_the_main_window() {
    let definition = create_writer_app();
    let ast = definition.interactions.iter().find(|interaction| interaction.id == "ast").expect("ast interaction domain declared");
    assert!(matches!(ast.hierarchy, HierarchyProvider::Topology));
    assert!(ast.hover.transitive, "ast hover must be transitive for the covering-node behavior");
    assert!(ast.selection.transitive, "ast selection must be transitive for the covering-node behavior");
    let main_window = definition.window_kinds.iter().find(|window| window.id == WRITER_PLAY_WINDOW_KIND).expect("main window kind declared");
    assert!(main_window.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == "ast"), "main window must reference the ast interaction domain");
}

/// 🌳️ `interaction_topology` walks the jack AST's own `children` into `TopologyNode.parent` links —
/// root has no parent, every child's parent is its syntactic parent's id.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_walks_the_jack_ast_into_parent_links() {
    let document = crate::standards::v1::subsets::any::io::text::snapshot::jack_example_document();
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = WriterPlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let ast = topology.domains.get("ast").expect("ast domain present in topology");
    assert!(!ast.ordered.is_empty(), "jack document must produce a non-empty ast topology");
    let root = &ast.ordered[0];
    assert!(root.parent.is_none(), "the first (pre-order) node is the AST root and has no parent");
    assert!(ast.ordered.iter().skip(1).all(|node| node.parent.is_some()), "every non-root node must carry its syntactic parent's id");
}

/// 🌱️ A non-jack document has no AST to select — an empty topology, matching `Flat`-vs-empty
/// pruning semantics: every stale `ast` selection id gets pruned for a document with no AST.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_is_empty_for_non_jack_documents() {
    let document = crate::schema::empty_writer_snapshot();
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = WriterPlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    assert!(topology.domains.get("ast").expect("ast domain present in topology").ordered.is_empty());
}
//#endregion 🔖️Interaction

//#region 🔖️PortTests
#[semio_framework_async_macros::async_test]
async fn writer_io_declares_the_extra_text_out_port() {
    let io = writer_io();
    let ports = io.all_ports().await;
    assert!(ports.iter().any(|port| port.id == "artifact:in"));
    assert!(ports.iter().any(|port| port.id == "artifact:out"));
    let text_out = ports.iter().find(|port| port.id == "text:out").expect("text:out port declared");
    assert_eq!(text_out.kind_id.as_deref(), Some("text.document"));
    assert_eq!(text_out.multiplicity, semio_plugin::PortMultiplicity::Many);
}

#[semio_framework_async_macros::async_test]
async fn export_media_text_out_projects_the_document_as_a_chapter() {
    let document = crate::standards::v1::subsets::any::io::text::snapshot::jack_example_document();
    let history = semio_plugin::HistoryView::empty();
    let doc_view = ArtifactView::new(&document, &history);
    let media = WriterPlayApp::export_media("text:out", &doc_view).expect("export text:out");
    let MediaPayload::Structured { schema, json } = media.payload else { panic!("expected structured payload") };
    assert_eq!(schema, "text.document");
    let payload: WriterChapterPayload = serde_json::from_str(&json).expect("decode chapter payload");
    assert_eq!(payload.text, writer_text(&document));
    assert_eq!(payload.language_id, document.language_id);
}

#[semio_framework_async_macros::async_test]
async fn export_media_rejects_unknown_ports() {
    let document = crate::schema::empty_writer_snapshot();
    let history = semio_plugin::HistoryView::empty();
    let doc_view = ArtifactView::new(&document, &history);
    assert!(matches!(WriterPlayApp::export_media("nonsense:out", &doc_view), Err(MediaError::NotImplemented)));
}
//#endregion 🔖️PortTests

//#region 🔖️ContextMenu
/// 🗂️ GROUPED-PROGRESSIVELY-DISCLOSED-CONTEXT-MENUS: the writer text-editor context menu stays a
/// shallow, disclosed list (top-level verbs + a handful of taxonomy groups) rather than a flat wall
/// of rows, and the destructive `cut` row stays the trailing item.
#[semio_framework_async_macros::async_test]
async fn context_menu_is_grouped_and_keeps_cut_last_and_destructive() {
    let document = crate::standards::v1::subsets::any::io::text::snapshot::jack_example_document();
    let config = NoConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let registry = AppActionRegistry::from_definition(&create_writer_app());
    let request = ContextMenuRequest {
        menu: semio_plugin::UiMenuRef { id: WRITER_PLAY_BODY_MAIN.into(), args: None },
        surface: Some(semio_plugin::ContextMenuSurfaceTarget {
            surface_id: "writer.play".into(),
            kind: "textEditor".into(),
            hits: Vec::new(),
            selection: Vec::new(),
            text: Some(ContextMenuTextContext { caret: 0, has_selection: true, word: None, can_rename: true, has_completions: true }),
        }),
        window_instance_id: None,
        point: None,
    };
    let items = WriterPlayApp::context_menu(&request, &doc, &cfg, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &registry);
    assert!(items.len() <= 9, "top-level writer context menu should stay progressively disclosed: {items:?}");
    assert_eq!(items.last().map(|item| item.id.as_str()), Some("writer-cut"), "cut must stay the trailing destructive item: {items:?}");
    assert_eq!(items.last().and_then(|item| item.destructive), Some(true), "trailing writer-cut must be marked destructive: {items:?}");
}

#[semio_framework_async_macros::async_test]
async fn context_menu_via_the_registry_still_starts_with_select_token() {
    let mut app = new_app_with_registry().await;
    let menu = context_menu_items(&mut app, Some(semio_plugin::ContextMenuSurfaceTarget { surface_id: "writer.play".into(), kind: "textEditor".into(), hits: vec![], selection: vec![], text: None })).await;
    assert!(menu.to_string().contains("writer-select-token"), "menu should be {menu}");
}
//#endregion 🔖️ContextMenu

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    use crate::editor_unit_tests::context::{new_app, render};
    let mut app = new_app().await;
    assert!(render(&mut app, "writer.play.nope").await.contains("Unknown body"));
}

#[semio_framework_async_macros::async_test]
async fn window_engagements_expose_format_lint_placeholder() {
    let mut app = context::new_app().await;
    let engagements = app.window_engagements(&context::main_window_view()).await;
    let main = engagements.get(context::WRITER_TEST_WINDOW_ID).expect("main engagement");
    let placeholder = main.input.as_ref().and_then(|i| i.placeholder.as_ref()).expect("placeholder");
    assert!(placeholder.contains("Format"));
    assert_eq!(main.possible_engagements.as_ref().map(|v| v.len()), Some(3));
}

#[semio_framework_async_macros::async_test]
async fn window_engagements_include_format_and_lint_possible_engagements() {
    let mut app = context::new_app().await;
    let engagements = app.window_engagements(&context::main_window_view()).await;
    let engagement = engagements.get(context::WRITER_TEST_WINDOW_ID).expect("writer window engagement");
    let ids: Vec<&str> = engagement.possible_engagements.as_ref().expect("possible engagements").iter().map(|possible| possible.id.as_str()).collect();
    assert!(ids.contains(&"writer-format"));
    assert!(ids.contains(&"writer-lint"));
}

/// 🗣️ Cross-cutting locale check across every rendering surface (inspection, catalogue,
/// engagements, measures) at once — narrower per-node locale tests live beside each node, but this
/// is the integration-level guarantee that locale threads through the whole app consistently.
#[semio_framework_async_macros::async_test]
async fn writer_labels_resolve_native_english_by_default_across_every_surface() {
    let mut app = context::new_app().await;
    let inspection_json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, WRITER_PLAY_BODY_INSPECTION, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render JSON");
    assert!(inspection_json.contains("\"Artifact\""), "{inspection_json}");
    assert!(!inspection_json.contains("Artefakt"), "{inspection_json}");
    let catalogue_json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, WRITER_PLAY_BODY_CATALOGUE, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("render JSON");
    assert!(catalogue_json.contains("\"Language\""));
    assert!(catalogue_json.contains("Cypher-inspired"));
    let engagements = app.window_engagements(&context::main_window_view()).await;
    let engagements_json = serde_json::to_string(&engagements).unwrap();
    assert!(engagements_json.contains("\"Format\""));
    assert!(engagements_json.contains("\"Lint\""));
    let measures = app.window_measures(&context::main_window_view()).await;
    let measures_json = serde_json::to_string(&measures).unwrap();
    assert!(measures_json.contains("Font size"));
    assert!(measures_json.contains("Line numbers"));
    assert!(!measures_json.contains("Schriftgröße"));
}

//#endregion 🔖️CrossCutting

//#region 🔖️ExampleArchiveLoad
/// 🚪️ The browser host answers the boot `setActiveExample`'s `Effect::LoadDocument` by handing the
/// pack/spr pair back through the document archive door with an empty member roster (`ShellHost`
/// `loadDocumentPair`); every composed `#[child]` slot must then be derived through
/// `genesis_child_pack`, or the closure completes `Incomplete` and the load is refused
/// (`document-archive-replacement.closure-rejected`).
#[semio_framework_async_macros::async_test]
async fn demo_example_load_settles_through_the_host_document_archive_door() {
    use semio_plugin::{artifact_app_laws, PluginApp};
    let mut app = new_app_with_registry().await;
    let instance = 7;
    app.bind_instance_id(instance).await;
    let meta = semio_plugin::ActionMeta { instance_id: instance, ..artifact_app_laws::meta("fixture") };
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &WriterCommand::SetActiveExample(crate::editor::writer::commands::set_active_example::SetActiveExample { example_id: "demo".into() }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("example dispatch");
    let mut loaded = None;
    for _ in 0..100_000 {
        app.0.maintenance_step(app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).unwrap();
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
        if let Some(mut page) = artifact_app_laws::take_fixture_result_page(&mut app.0, instance, semio_framework_value::retained_clone::RetainedCloneGrant { maximum_items: 1 << 16, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 24, maximum_release_bytes: 1 << 24, maximum_depth: 4096 }, app.1.cx()).expect("result page") {
            let token = artifact_app_laws::close_fixture_result_page(&mut page, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close, app.1.cx()).expect("close result page");
            assert!(app.acknowledge_typed_operation_result(token).unwrap());
        }
        if let Some(semio_plugin::kernel::Effect::LoadDocument { pack, spr }) = app.take_typed_operation_effect() {
            loaded = Some((pack, spr));
        }
        app.take_typed_operation_event();
        app.take_typed_operation_ui_scope();
        if !app.has_pending_typed_operations() {
            break;
        }
        std::thread::yield_now();
    }
    let (parent_pack, parent_spr) = loaded.expect("the demo example publishes a document load");
    artifact_app_laws::admit_document_archive_load(&mut app.0, 91, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }, app.1.cx()).expect("archive admission");
    artifact_app_laws::settle_document_archive_load(&mut app.0, 91, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("archive load settles");
    let snapshot = app.snapshot().expect("loaded snapshot");
    for (slot, child_id) in [("document", snapshot.document.child_id.clone())] {
        assert!(app.child_store(slot, &child_id).await.is_some(), "the genesis-derived {slot} member is live after the load");
    }
    assert!(!crate::writer_text(&snapshot).is_empty(), "the demo example must survive the archive door with its authored body, not an empty document");
    let derived = crate::genesis_writer_child_pack(&snapshot, "document", &snapshot.document.child_id).expect("the loaded snapshot still derives its own document member");
    let document = <semio_s_artifact_stdio_semio_document::schema::snapshot::SemioDocumentSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&derived).expect("the derived document member decodes");
    let body: String = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            semio_s_artifact_stdio_semio_document::schema::snapshot::DocBlock::Code { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(body, crate::writer_text(&snapshot), "the genesis-derived document member must carry the loaded document's authored body");
    assert!(!body.is_empty(), "the genesis-derived document member must not be empty after a member-less archive load");
    artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}
//#endregion 🔖️ExampleArchiveLoad

#[semio_framework_async_macros::async_test]
async fn an_imported_file_is_one_undoable_edit_and_exports_back() {
    let mut app = context::app_with_jack().await;
    let before = app.snapshot().expect("loaded snapshot");
    let markdown = "# Imported\n\n- alpha\n".repeat(400);
    context::dispatch(&mut app, WriterCommand::ImportDocumentFile(ImportDocumentFile { name: "notes.md".into(), payload: markdown.clone() })).await;
    let imported = app.snapshot().expect("imported snapshot");
    assert_eq!((imported.text.as_str(), imported.language_id.as_str()), (markdown.as_str(), "markdown"));
    let exported = context::dispatch(&mut app, WriterCommand::ExportDocument(ExportDocument { format: "md".into() })).await;
    assert!(exported.requested_effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::DownloadMediaExport { data, .. } if *data == markdown)));
    context::history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("undone snapshot"), before);
}
