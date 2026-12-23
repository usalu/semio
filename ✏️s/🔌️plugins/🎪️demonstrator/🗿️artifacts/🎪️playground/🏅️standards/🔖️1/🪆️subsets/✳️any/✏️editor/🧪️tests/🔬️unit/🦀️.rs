use crate::{editor::playground::commands::change_schema, editor::playground::commands::set_active_example};
use crate::standards::v1::subsets::any::schema::empty_playground_snapshot;
use crate::standards::v1::subsets::any::schema::mutations::PlaygroundMutation;
use crate::PLAYGROUND_DIALECT;
use semio_framework::{ToolExecutionContract, ToolFactoryKey, ToolJobFactory};
use semio_framework_pack_json::{parse, Value};
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Editor;
use semio_plugin::NoConfig;
use crate::editor::playground::{PLAYGROUND_RETAINED_PAYLOAD_SCHEMA, PLAYGROUND_RETAINED_RAW_BYTES, PLAYGROUND_RETAINED_WORK_ITEMS, playground_retained_extent, PlaygroundCommandJobFactory};
pub(crate) mod context {
    //! 🧪️ `context::assert_declared_actions_bridge_to_commands`'s signature is still
    //! `fn(manifest: fn() -> App)` (framework test context gap, `📓️w0-f-report.md` Gap 3) — `App { definition,
    //! examples }` shape kept alive here purely to satisfy that call.
    use crate::editor::playground::{create_playground_editor, PlaygroundEditor};
    use semio_plugin::App;

    pub fn playground_editor_manifest_for_tests() -> App {
        App { definition: create_playground_editor(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("demonstrator", PlaygroundEditor, playground_editor_manifest_for_tests, "../..");
}

use crate::editor::playground::*;
use semio_plugin::{EditorApp, HistoryView};

static RETAINED_LIMITS: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| runtime_fixture_text("../../🧪️tests/🧫️fixtures/🧫️retained-command-limits/🔣️.json"));

#[test]
fn create_playground_editor_builds_a_definition_for_the_editor_role() {
    let def = create_playground_editor();
    assert_eq!(def.role, semio_plugin::AppRole::Editor);
    assert_eq!(def.dialect, PLAYGROUND_DIALECT.into());
}

#[test]
fn editor_dialect_matches_the_artifact_coordinate() {
    assert_eq!(<PlaygroundEditor as ArtifactEditor>::DIALECT, PLAYGROUND_DIALECT);
}

#[test]
fn change_schema_factory_declares_the_exact_bounded_contract() {
    let factory = PlaygroundCommandJobFactory::new("s.demonstrator.playground@1/*#editor");
    assert_eq!(factory.keys(), &["changeSchema", "setActiveExample", "exportDocument", "openDocumentRequest", "importDocumentFile"].map(|tool| ToolFactoryKey::new("s.demonstrator.playground@1/*#editor", tool)));
    assert_eq!(factory.payload_schema_id(), PLAYGROUND_RETAINED_PAYLOAD_SCHEMA);
    assert_eq!(factory.execution_contract(), ToolExecutionContract::bounded_first_step(8_192, 32, 32, 16_384, 7_500));
}

#[test]
fn change_schema_admission_matches_the_language_neutral_limit_oracle() {
    let fixture: Value = parse((*RETAINED_LIMITS), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("retained command limits decode");
    let maximum = fixture.get("maximumSchemaBytes").and_then(Value::as_u64).expect("maximumSchemaBytes") as usize;
    let additional = fixture.get("rejectedAdditionalBytes").and_then(Value::as_u64).expect("rejectedAdditionalBytes") as usize;
    let expected_items = fixture.get("expectedWorkItems").and_then(Value::as_u64).expect("expectedWorkItems") as usize;
    assert_eq!(maximum, PLAYGROUND_RETAINED_RAW_BYTES);
    assert_eq!(expected_items, PLAYGROUND_RETAINED_WORK_ITEMS);
    let accepted = PlaygroundCommand::ChangeSchema(change_schema::ChangeSchema { new_schema: "s".repeat(maximum) });
    let rejected = PlaygroundCommand::ChangeSchema(change_schema::ChangeSchema { new_schema: "s".repeat(maximum + additional) });
    let snapshot = empty_playground_snapshot();
    let interaction = protocol::InteractionState::default();
    assert_eq!(playground_retained_extent(&accepted, &snapshot, &interaction), Some(expected_items));
    assert_eq!(playground_retained_extent(&rejected, &snapshot, &interaction), None);
    assert!(PlaygroundEditor::command_from_action("changeSchema", &mut Some(semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum)))])), &mut None).is_ok());
    assert!(PlaygroundEditor::command_from_action("changeSchema", &mut Some(semio_framework_value::DslValue::object([("newSchema".to_string(), semio_framework_value::DslValue::String("s".repeat(maximum + additional)))])), &mut None).is_err());
}

#[semio_framework_async_macros::async_test]
async fn change_schema_command_mutates_the_schema_field() {
    let document = empty_playground_snapshot();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let command = PlaygroundCommand::ChangeSchema(change_schema::ChangeSchema { new_schema: "playground.custom".into() });
    let emit = command.dispatch(&doc, &cfg).expect("dispatch");
    assert_eq!(emit.artifact_mutations, vec![PlaygroundMutation::ChangeSchema(crate::standards::v1::subsets::any::schema::mutations::change_schema::ChangeSchema { new_schema: "playground.custom".into() })]);
}

#[semio_framework_async_macros::async_test]
async fn registry_backed_editor_installs_its_exact_bounded_command_proof() {
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<EditorApp<PlaygroundEditor>>(context::playground_editor_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, scope.cx()).expect("original caller paid app close");
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    use semio_plugin::PluginApp as _;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<EditorApp<PlaygroundEditor>>(context::playground_editor_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, "playground.artifact", &view, scope.cx()).await.expect("the artifact body renders");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}

#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_the_declared_action_and_rejects_unknown_ones() {
    semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<EditorApp<PlaygroundEditor>>(context::playground_editor_manifest_for_tests).await;
    assert!(PlaygroundEditor::command_from_action("noSuchAction", &mut None, &mut None).is_err());
}

#[test]
fn set_active_example_loads_the_demo_schema() {
    let document = empty_playground_snapshot();
    let history = HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let config = NoConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let command = PlaygroundCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: crate::examples::demo::ID.into() });
    let emit = command.dispatch(&doc, &cfg).expect("demo loads");
    assert_eq!(emit.artifact_mutations, vec![PlaygroundMutation::ChangeSchema(crate::standards::v1::subsets::any::schema::mutations::change_schema::ChangeSchema { new_schema: "playground.playground".into() })]);
    assert!(create_playground_editor().commands.iter().any(|command| command.id == "setActiveExample"));
}

/// 🎯️ LAW: the editor declares the artifact kind it edits (the artifact's own `artifact_kind()`), which is
/// what the hub's one open-target rule (`app_opens_kind`, `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🦀️.rs`)
/// pairs with this editor and the viewer of its dialect — so a playground document can be created and opened as a hub document.
#[semio_framework_async_macros::async_test]
async fn the_editor_declares_the_artifact_kind_it_edits() {
    assert_eq!(create_playground_editor().artifact_kinds, vec![crate::artifact_kind()]);
}

fn runtime_fixture_text(relative: &str) -> &'static str {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    Box::leak(std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display())).into_boxed_str())
}
