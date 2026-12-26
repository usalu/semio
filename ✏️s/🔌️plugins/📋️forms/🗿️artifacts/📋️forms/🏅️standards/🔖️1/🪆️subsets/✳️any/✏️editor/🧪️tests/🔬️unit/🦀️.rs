use crate::editor::forms::commands::{duplicate_blocks, duplicate_step, move_blocks, patch_form, remove_blocks, rename_block, rename_step_title, search_outline, select_all_blocks, select_range, show_rows};
use crate::{editor::forms::commands::add_question, editor::forms::commands::add_question_option, editor::forms::commands::add_step, editor::forms::commands::add_vector_field, editor::forms::commands::drop_question_kind, editor::forms::commands::export_snapshot, editor::forms::commands::move_question, editor::forms::commands::move_step, editor::forms::commands::patch_question_options, editor::forms::commands::patch_questions, editor::forms::commands::patch_step, editor::forms::commands::patch_vector_field, editor::forms::commands::remove_question, editor::forms::commands::remove_question_option, editor::forms::commands::remove_step, editor::forms::commands::remove_vector_field, editor::forms::commands::set_active_example, editor::forms::commands::set_contributions, editor::forms::commands::set_spec_json, editor::forms::commands::update_form};
use semio_s_artifact_forms_forms_commands_try::editor::forms::commands::{next_step, previous_step, reset_try, set_try_value, set_try_value_step, set_try_values, submit};
use crate::{forms_config::FormsConfig, forms_config::FormsConfigMutation};
use crate::{editor::forms::modes::blueprint, editor::forms::modes::fill, editor::forms::modes::responses};
use crate::{editor::forms::commands::export_responses, editor::forms::commands::discard_response};
use crate::{editor::forms::commands::export_table, editor::forms::commands::import_table_file, editor::forms::commands::import_table_request};
use crate::{editor::forms::commands::export_responses, editor::forms::commands::discard_response, editor::forms::commands::show_responses};
use crate::{editor::forms::commands::apply_import, editor::forms::commands::cancel_import, editor::forms::commands::import_form};
use crate::editor::forms::modes::blueprint::windows::builder;
use crate::editor::forms::terminology::forms_play_labels;
use crate::{editor::forms::support, editor::forms::support::FORMS_INTERACTION_FIELDS, editor::forms::support::FORMS_INTERACTION_GRANULARITY_SECTION};
use crate::{FormQuestion, FormsSnapshot, FORMS_DOCUMENT_SCHEMA};
use semio_framework_pack_json::object;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::HierarchyProvider;
use semio_framework_test_fixtures::fixture_text;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
pub mod context {
    use crate::editor::forms::*;
use crate::{editor::forms::commands::add_question, editor::forms::commands::add_question_option, editor::forms::commands::add_step, editor::forms::commands::add_vector_field, editor::forms::commands::drop_question_kind, editor::forms::commands::export_snapshot, editor::forms::commands::move_question, editor::forms::commands::move_step, editor::forms::commands::patch_question_options, editor::forms::commands::patch_questions, editor::forms::commands::patch_step, editor::forms::commands::patch_vector_field, editor::forms::commands::remove_question, editor::forms::commands::remove_question_option, editor::forms::commands::remove_step, editor::forms::commands::remove_vector_field, editor::forms::commands::set_active_example, editor::forms::commands::set_contributions, editor::forms::commands::set_spec_json, editor::forms::commands::update_form};
use semio_s_artifact_forms_forms_commands_try::editor::forms::commands::{next_step, previous_step, reset_try, set_try_value, set_try_value_step, set_try_values, submit};
use crate::{forms_config::FormsConfig, forms_config::FormsConfigMutation};
use crate::{editor::forms::modes::blueprint, editor::forms::modes::fill, editor::forms::modes::responses};
use crate::{editor::forms::commands::export_responses, editor::forms::commands::discard_response};
use crate::{editor::forms::commands::export_table, editor::forms::commands::import_table_file, editor::forms::commands::import_table_request};
use crate::editor::forms::modes::blueprint::windows::builder;
use crate::editor::forms::terminology::forms_play_labels;
use crate::{editor::forms::support, editor::forms::support::FORMS_INTERACTION_FIELDS, editor::forms::support::FORMS_INTERACTION_GRANULARITY_SECTION};
use crate::{FormQuestion, FormsSnapshot, FORMS_DOCUMENT_SCHEMA};
use semio_framework_pack_json::object;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactToolPublicationLane;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::HierarchyProvider;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MediaClass;
use semio_plugin::MediaForm;
use semio_plugin::MediaPayload;
use semio_plugin::MediaType;
    use semio_plugin::artifact_app_laws::{meta, new_app_with_registry_and_members};
    use semio_plugin::{App, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    pub type FormsApp = VcsArtifactApp<EditorApp<FormsPlayApp>, crate::FormsMembers>;
    
    /// 🧪️ An app instance with its concrete command registry and retained job proofs, bound to the
    /// live runtime instance `meta("local")` addresses — without the binding every `dispatch_typed`
    /// is refused with `interactive-job.live-instance` ("typed command … does not belong to the live
    /// instance").
    pub async fn forms_app() -> OwnedFormsApp {
        let arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry_and_members::<EditorApp<FormsPlayApp>, crate::FormsMembers>(forms_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        OwnedFormsApp(app, scope, arena)
    }

    /// 🔚 A mounted forms app that RETIRES ITSELF. A live `ArtifactStore` asserts in `Drop`
    /// (`artifact store reached Drop without its exact terminal-empty shallow-shell witness`) unless
    /// it walked its bounded close loop first, so owning the close in the fixture — rather than
    /// asking every law to remember a trailing `close(&mut app)` — is what makes a law that fails an
    /// assertion report ITS failure instead of a close panic. Skipped while unwinding, where the
    /// original panic is the report worth keeping. Derefs to the bare app for every read and dispatch.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the scope pays the caller's terminal retirement after the paid app close.
    pub struct OwnedFormsApp(pub FormsApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope, pub semio_plugin::artifact_app_laws::FixtureUiArena);

    impl OwnedFormsApp {
        /// 🔚 Walks the bounded close protocol; idempotent (a terminal-empty app returns at once).
        pub fn close(&mut self) {
            close(self);
        }
    }

    impl std::ops::Deref for OwnedFormsApp {
        type Target = FormsApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for OwnedFormsApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for OwnedFormsApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                self.close();
            }
        }
    }
    
    /// 🚧️ SDK GAP (w0-f-report Gap 3): `new_app_with_registry`/`assert_declared_actions_bridge_to_commands`
    /// still take `fn() -> App` (the pre-migration manifest wrapper), unchanged for this ticket —
    /// `create_forms_app` now returns `AppDefinition`, so wrap it in a throwaway `App` (empty examples)
    /// rather than widen the framework test context signature.
    fn forms_manifest_for_tests() -> App {
        App { definition: create_forms_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("forms", FormsPlayApp, forms_manifest_for_tests, "../../..");
    
    /// 🧪️ An app wired to the real manifest registry — enforces View/Shell kind discipline, and the
    /// `kind` default declared on `addQuestion` materializes host-side.
    pub async fn forms_app_with_registry() -> OwnedFormsApp {
        forms_app().await
    }

    /// 🔁️ Drives one dispatched typed operation to quiescence the way the plugin host does, draining
    /// EVERY result page — on a mounted app `dispatch_typed` only QUEUES the operation, so a test
    /// reading `app.snapshot()` straight afterwards observes the pre-dispatch document.
    pub async fn settle(app: &mut OwnedFormsApp) -> semio_plugin::artifact_app_laws::TypedOperationFixtureReceipt {
        semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle the typed operation")
    }

    /// 🧹️ Closes every store the wrapper opened. A live `ArtifactStore` asserts in `Drop` unless it
    /// was driven to its terminal-empty shallow shell, so every fixture that mounts an app must end here.
    pub fn close(app: &mut OwnedFormsApp) {
        semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
    }
    
    pub async fn config(app: &FormsApp) -> std::sync::Arc<FormsConfig> {
        let files = app.config_pack().await.expect("config pack");
        store::os_store::text_format::parse_document_pack::<FormsConfig, FormsConfigMutation>(&files.pack, &files.spr, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer).await.expect("config projection").snapshot
    }
    
    pub fn action_args(value: &serde_json::Value) -> semio_framework_value::DslValue {
        semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&value.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture JSON"))
    }
    
    pub async fn dispatch_command_verb(app: &mut OwnedFormsApp, command_id: &str, args: Option<semio_framework_value::DslValue>, meta: &semio_plugin::ActionMeta) -> Result<InvocationResult, semio_framework_job::OriginalTurnFailure> {
        let address = semio_framework::manifest::CommandAddress { owner: semio_framework::manifest::CommandOwnerAddress::App { plugin_id: "forms".into(), app_id: create_forms_app().id.clone() }, command_id: command_id.into() };
        semio_plugin::artifact_app_laws::dispatch_fixture_command(&mut app.0, &address, args, None, meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await
    }

    pub async fn dispatch(app: &mut OwnedFormsApp, command: FormsCommand) -> InvocationResult {
        let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        settle(app).await;
        result
    }
    
    pub async fn render(app: &mut OwnedFormsApp, body_key: &str) -> String {
        let view = if body_key == FORMS_PLAY_BODY_TRY {
            ViewModel {
                window_id: Some("forms-try-test".into()),
                window_instances: vec![semio_plugin::ViewWindowInstance { id: "forms-try-test".into(), window_kind_id: support::FORMS_PLAY_WINDOW_TRY.into() }],
                ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
            }
        } else {
            ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
        };
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &view, app.1.cx()).await.expect("rendered component JSON")
    }
    
    /// 🧩️ A host contribution registering `"buildingComponent"` as an extension question kind rendered
    /// by `forms-module-procedural` — shared by every test exercising the extension-question path.
    pub fn building_component_contributions() -> Vec<ProgramContributionEntry> {
        vec![ProgramContributionEntry {
            plugin_id: "forms-module-procedural".into(),
            topic_contribution: Some(semio_plugin::TopicContribution::new(
                "forms.questionKind",
                semio_framework_value::DslValue::object([
                    ("appId".to_string(), semio_framework_value::DslValue::String("forms-module-procedural".to_string())),
                    ("questionKind".to_string(), semio_framework_value::DslValue::String("buildingComponent".to_string())),
                    ("label".to_string(), semio_framework_value::ToValue::to_value(&LocalizedLabel::native("Building Component", "Bauteil"))),
                    ("iconId".to_string(), semio_framework_value::DslValue::String("building".to_string())),
                    ("paramsBodyKey".to_string(), semio_framework_value::DslValue::String("params".to_string())),
                    ("previewBodyKey".to_string(), semio_framework_value::DslValue::String("preview".to_string())),
                ]),
            )),
        }]
    }
    
    /// 🧩️ A standalone `buildingComponent` question, for tests that exercise `render_extension_question`
    /// directly without going through a full document.
    pub fn building_component_question() -> FormQuestion {
        let mut question = crate::editor::forms::questions::question_shell("geometry".into(), "Geometry".into(), "buildingComponent".into());
        question.example_id = Some("hexagonal-mushroom-column".into());
        question.params = Some(crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(&semio_framework_pack_json::json!({ "height": 6.0, "radius": 0.5, "sides": 6.0 })));
        question
    }
}

use crate::editor::forms::*;
use crate::editor::forms::contributions::{catalogue_kinds, render_extension_question};
use semio_framework_pack_json::Object;
use crate::editor::forms::unit_tests::context::{building_component_contributions, building_component_question, dispatch, forms_app, forms_app_with_registry};
use crate::forms_steps;

//#region 🔖️ActionBridge
/// 🌉️ Every command row the shells reach by action id must decode through `command_from_action`
/// (camelCase host keys → the payloads' own snake_case `FromValue` names), and its `command_id`
/// must round-trip — the boundary that was missing entirely before ticket
/// 26/09/16/FORMS-PLUGIN-END-TO-END (every shell action was refused as "not framework-reserved").
#[test]
fn command_from_action_round_trips_every_command_id() {
    for command in every_command() {
        let id = command.command_id();
        let args = semio_framework_value::ToValue::to_value(&command);
        let payload = match &args {
            semio_framework_value::DslValue::Object(entries) if entries.len() == 1 => entries[0].1.clone(),
            other => other.clone(),
        };
        let camel = camel_case_keys(&payload);
        let bridged = FormsPlayApp::command_from_action(id, &mut Some(camel.clone()), &mut None).unwrap_or_else(|error| panic!("action {id} failed to bridge: {}", error.message));
        assert_eq!(bridged.command_id(), id, "command_id mismatch for action {id}");
    }
    assert!(FormsPlayApp::command_from_action("nonsense", &mut None, &mut None).is_err());
}

/// 🐫️ The shell's spelling of the payload keys.
fn camel_case_keys(value: &semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    match value {
        semio_framework_value::DslValue::Object(entries) => semio_framework_value::DslValue::Object(
            entries
                .iter()
                .map(|(key, value)| {
                    let mut camel = String::new();
                    let mut upper = false;
                    for ch in key.chars() {
                        if ch == '_' { upper = true; } else if upper { camel.push(ch.to_ascii_uppercase()); upper = false; } else { camel.push(ch); }
                    }
                    (camel, value.clone())
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// 🧱️ The block-list host's own verbs and the host-merged control `value` reach the same rows.
#[test]
fn command_from_action_bridges_block_list_verbs_and_control_values() {
    let args = |json: serde_json::Value| context::action_args(&json);
    assert_eq!(
        FormsPlayApp::command_from_action("setActiveExample", &mut Some(args(serde_json::json!({ "exampleId": "quiz", "language": "de", "replace": true }))), &mut None).expect("example bridge"),
        FormsCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "quiz".into(), language: Some("de".into()), replace: Some(true) })
    );
    assert_eq!(
        FormsPlayApp::command_from_action("addBlock", &mut Some(args(serde_json::json!({ "stepId": "s1", "kind": "number" }))), &mut None).expect("addBlock bridge"),
        FormsCommand::AddQuestion(add_question::AddQuestion { kind: "number".into(), step_id: Some("s1".into()), index: None })
    );
    assert_eq!(
        FormsPlayApp::command_from_action("removeBlock", &mut Some(args(serde_json::json!({ "stepId": "s1", "blockId": "q1" }))), &mut None).expect("removeBlock bridge"),
        FormsCommand::RemoveQuestion(remove_question::RemoveQuestion { question_id: "q1".into() })
    );
    assert_eq!(
        FormsPlayApp::command_from_action("moveBlock", &mut Some(args(serde_json::json!({ "blockId": "q1", "fromStepId": "s1", "toStepId": "s2", "index": 3 }))), &mut None).expect("moveBlock bridge"),
        FormsCommand::MoveQuestion(move_question::MoveQuestion { question_id: "q1".into(), to_step_id: "s2".into(), target_id: None, position: "after".into(), index: Some(3) })
    );
    let FormsCommand::SetTryValue(try_value) = FormsPlayApp::command_from_action("setTryValue", &mut Some(args(serde_json::json!({ "key": "name", "windowId": "w", "windowKindId": "forms-try", "value": "Column A" }))), &mut None).expect("setTryValue bridge") else {
        panic!("setTryValue must bridge to SetTryValue");
    };
    assert_eq!(try_value.key, "name");
    assert_eq!(try_value.window_kind_id, "forms-try");
    assert_eq!(try_value.value_json.as_deref(), Some("\"Column A\""));
    let FormsCommand::SetTryValue(number) = FormsPlayApp::command_from_action("setTryValue", &mut Some(args(serde_json::json!({ "key": "amount", "windowId": "w", "windowKindId": "forms-try", "value": "9007199254740993" }))), &mut None).expect("exact numeric input bridge") else { panic!("expected number command") };
    assert_eq!(number.value_json.as_deref(), Some("\"9007199254740993\""));
    assert!(FormsPlayApp::command_from_action("patchStep", &mut Some(args(serde_json::json!({ "stepId": "s1" }))), &mut None).is_err(), "a required field must not be defaulted silently");
    let float_index = semio_framework_value::DslValue::object([("stepId".to_string(), semio_framework_value::DslValue::String("s1".into())), ("index".to_string(), semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(2.0)))]);
    assert_eq!(FormsPlayApp::command_from_action("moveStep", &mut Some(float_index.clone()), &mut None).expect("integral float bridge"), FormsCommand::MoveStep(move_step::MoveStep { step_id: "s1".into(), index: 2 }));
}
//#endregion 🔖️ActionBridge

//#region 🔖️CommandSurface
/// 🏷️ Every declared manifest action id must be reachable as exactly one command row, and every row's
/// wire keyword must be distinct — the cross-cutting invariant `app_commands!` is there to hold.
#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(|command| command.command_id()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids, FORMS_RETAINED_TOOL_IDS, "every FormsCommand row must be covered by every_command(), in declaration order");
}

/// ⚖️ Every generated Forms command has one concrete retained-factory key, proof row, and exact
/// nonempty publication contract in the same declaration order.
#[test]
fn retained_route_dispositions_are_exact_and_exhaustive() {
    use semio_framework::{ToolCancellationPolicy, ToolExecutionShape, ToolJobFactory};
    use semio_plugin::ArtifactOwnedToolJobFactory;

    assert_eq!(FormsCommand::TOOL_JOB_IDS, FORMS_RETAINED_TOOL_IDS);
    assert_eq!(<FormsPlayApp as ArtifactEditor>::bounded_first_step_tool_proofs().len(), FORMS_RETAINED_TOOL_IDS.len());
    assert_eq!(FormsBoundedCommandJobFactory::PUBLICATION_CONTRACTS.len() + FormsPagedValueCommandJobFactory::PUBLICATION_CONTRACTS.len() + FormsImportCommandJobFactory::PUBLICATION_CONTRACTS.len() + FormsTableImportJobFactory::PUBLICATION_CONTRACTS.len(), FORMS_RETAINED_TOOL_IDS.len());
    assert_eq!(forms_bounded_contract().shape, ToolExecutionShape::BoundedFirstStep);
    assert_eq!(forms_bounded_contract().cancellation, ToolCancellationPolicy::PerOperation);

    let factory = FormsBoundedCommandJobFactory::new("s.forms.forms@1/*#editor");
    let factory_ids: Vec<&str> = factory.keys().iter().map(|key| key.tool_id.as_str()).collect();
    assert_eq!(factory_ids, FORMS_STANDARD_TOOL_IDS);
    let patch = FormsPagedValueCommandJobFactory::new("s.forms.forms@1/*#editor");
    assert_eq!(patch.keys().iter().map(|key| key.tool_id.as_str()).collect::<Vec<_>>(), vec!["setTryValue", "patchQuestions"]);
    assert_eq!(patch.execution_contract().max_raw_wire_bytes, 131_072);
    assert_eq!(factory.execution_contract().max_raw_wire_bytes, 16_384);
    let table_import = FormsTableImportJobFactory::new("s.forms.forms@1/*#editor");
    assert_eq!(table_import.keys().iter().map(|key| key.tool_id.as_str()).collect::<Vec<_>>(), vec!["importTableFile"]);
    assert_eq!(table_import.execution_contract().max_raw_wire_bytes, FORMS_TABLE_IMPORT_RAW_BYTES);
    assert!(<FormsPlayApp as ArtifactEditor>::import_maximum_bytes("importTableFile") >= import_table_request::FORMS_TABLE_FILE_BYTES);
    let import = FormsImportCommandJobFactory::new("s.forms.forms@1/*#editor");
    assert_eq!(import.keys().iter().map(|key| key.tool_id.as_str()).collect::<Vec<_>>(), vec!["importForm"]);
    assert_eq!(import.execution_contract().max_raw_wire_bytes, FORMS_IMPORT_RAW_BYTES);
    let contracts = FormsBoundedCommandJobFactory::PUBLICATION_CONTRACTS.iter().chain(FormsPagedValueCommandJobFactory::PUBLICATION_CONTRACTS).chain(FormsTableImportJobFactory::PUBLICATION_CONTRACTS).chain(FormsImportCommandJobFactory::PUBLICATION_CONTRACTS);
    for contract in contracts {
        let tool_id = contract.tool_id;
        assert!(FORMS_RETAINED_TOOL_IDS.contains(&tool_id));
        assert!(!contract.lanes.is_empty(), "tool {tool_id} must declare a publication lane");
        assert!(!contract.lanes.contains(&ArtifactToolPublicationLane::HostOnly) || contract.lanes.len() == 1, "HostOnly must be exclusive for tool {tool_id}");
    }
}

/// ⚖️ LAW: text and binary are two projections of the same command, for every single row.
#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_through_text_and_binary() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
    }
}

/// ⚖️ Every command prints its declared domain keyword, including question operations invoked by block-list gestures.
#[semio_framework_async_macros::async_test]
async fn every_printed_op_line_starts_with_the_rows_wire_keyword() {
    for command in every_command() {
        let id = command.command_id();
        let expected = match id {
            "addBlock" => "add-question".to_string(),
            "removeBlock" => "remove-question".to_string(),
            "moveBlock" => "move-question".to_string(),
            "setContributions" => "contributions".to_string(),
            "setTryValue" => "try-value".to_string(),
            "setTryValues" => "try-values".to_string(),
            "setSpecJson" => "spec-json".to_string(),
            "setActiveExample" => "active-example".to_string(),
            "setTryValueStep" => "try-value-step".to_string(),
            _ => id.chars().flat_map(|c| if c.is_ascii_uppercase() { vec!['-', c.to_ascii_lowercase()] } else { vec![c] }).collect(),
        };
        let printed = protocol::OpText::print_op(&command);
        assert_eq!(printed.split(' ').next().unwrap_or_default(), expected, "wire keyword drifted for command {id}: {printed:?}");
    }
}

/// 🧾️ One representative value per row, in declaration (= binary ordinal) order.
pub(crate) fn every_command() -> Vec<FormsCommand> {
    vec![
        FormsCommand::SetTryValue(set_try_value::SetTryValue { key: "q1".into(), value_json: Some("\"Ada\"".into()), ..Default::default() }),
        FormsCommand::SetTryValues(set_try_values::SetTryValues { values_json: r#"{"name":"Ada"}"#.into(), ..Default::default() }),
        FormsCommand::ResetTry(reset_try::ResetTry::default()),
        FormsCommand::PreviousStep(previous_step::PreviousStep::default()),
        FormsCommand::NextStep(next_step::NextStep::default()),
        FormsCommand::Submit(submit::Submit::default()),
        FormsCommand::SetContributions(set_contributions::SetContributions { json: "[]".into() }),
        FormsCommand::AddStep(add_step::AddStep {}),
        FormsCommand::PatchStep(patch_step::PatchStep { step_id: "s1".into(), field: "title".into(), value: "Renamed".into() }),
        FormsCommand::RemoveStep(remove_step::RemoveStep { step_id: "s1".into() }),
        FormsCommand::MoveStep(move_step::MoveStep { step_id: "s1".into(), index: 0 }),
        FormsCommand::UpdateForm(update_form::UpdateForm { title: "My Form".into() }),
        FormsCommand::AddQuestion(add_question::AddQuestion { kind: "text".into(), step_id: Some("s1".into()), index: None }),
        FormsCommand::RemoveQuestion(remove_question::RemoveQuestion { question_id: "q1".into() }),
        FormsCommand::PatchQuestions(patch_questions::PatchQuestions { question_ids: vec!["q1".into(), "q2".into()], field: "required".into(), value_json_chunks: vec!["true".into()], param_key: None }),
        FormsCommand::PatchQuestionOptions(patch_question_options::PatchQuestionOptions { question_ids: vec!["q1".into()], option_value: "a".into(), field: "label".into(), value_json: "\"Option A\"".into() }),
        FormsCommand::AddQuestionOption(add_question_option::AddQuestionOption { question_id: "q1".into(), label: "New option".into() }),
        FormsCommand::RemoveQuestionOption(remove_question_option::RemoveQuestionOption { question_id: "q1".into(), option_value: "a".into() }),
        FormsCommand::PatchVectorField(patch_vector_field::PatchVectorField { question_id: "q1".into(), field_key: "x".into(), field: "value".into(), value_json: "1.0".into() }),
        FormsCommand::AddVectorField(add_vector_field::AddVectorField { question_id: "q1".into(), field_key: "w".into() }),
        FormsCommand::RemoveVectorField(remove_vector_field::RemoveVectorField { question_id: "q1".into(), field_key: "w".into() }),
        FormsCommand::MoveQuestion(move_question::MoveQuestion { question_id: "q1".into(), to_step_id: "s2".into(), target_id: Some("q2".into()), position: "before".into(), index: Some(0) }),
        FormsCommand::DropQuestionKind(drop_question_kind::DropQuestionKind { kind: "slider".into(), target_id: "step:s1".into(), drop_position: "inside".into() }),
        FormsCommand::SetSpecJson(set_spec_json::SetSpecJson { json: "{}".into() }),
        FormsCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "contact".into(), language: Some("en".into()), replace: None }),
        FormsCommand::ExportSnapshot(export_snapshot::ExportSnapshot::default()),
        FormsCommand::SetTryValueStep(set_try_value_step::SetTryValueStep { app_id: "1".into(), document_id: "document".into(), operation_id: "1".into(), generation: 1, cursor: 64, target_index: 128, ..Default::default() }),
        FormsCommand::ExportResponses(export_responses::ExportResponses { format: "json".into() }),
        FormsCommand::DiscardResponse(discard_response::DiscardResponse { id: "response-1".into() }),
        FormsCommand::ExportTable(export_table::ExportTable { format: "csv".into(), table: Some("responses".into()) }),
        FormsCommand::ImportTableRequest(import_table_request::ImportTableRequest {}),
        FormsCommand::ImportTableFile(import_table_file::ImportTableFile { name: "form.csv".into(), payload: "stepId,id,kind\r\n".into() }),
        FormsCommand::ShowResponses(show_responses::ShowResponses { window_id: "w".into(), window_kind_id: "forms-responses".into(), field: Some("view".into()), value: Some("table".into()), id: None }),
        FormsCommand::ImportForm(import_form::ImportForm::default()),
        FormsCommand::ApplyImport(apply_import::ApplyImport {}),
        FormsCommand::CancelImport(cancel_import::CancelImport {}),
        FormsCommand::PatchForm(patch_form::PatchForm { field: "description".into(), value: "About".into(), ..Default::default() }),
        FormsCommand::RenameBlock(rename_block::RenameBlock { step_id: "s1".into(), block_id: "q1".into(), title: "Name".into() }),
        FormsCommand::RenameStepTitle(rename_step_title::RenameStepTitle { step_id: "s1".into(), title: "Start".into() }),
        FormsCommand::RemoveBlocks(remove_blocks::RemoveBlocks { block_ids: vec!["q1".into(), "q2".into()], selection: None }),
        FormsCommand::MoveBlocks(move_blocks::MoveBlocks { block_ids: vec!["q1".into()], direction: Some("up".into()), ..Default::default() }),
        FormsCommand::DuplicateBlocks(duplicate_blocks::DuplicateBlocks { block_ids: Vec::new(), selection: Some(true) }),
        FormsCommand::DuplicateStep(duplicate_step::DuplicateStep { step_id: Some("s1".into()) }),
        FormsCommand::ShowRows(show_rows::ShowRows { first: 10, count: 60 }),
        FormsCommand::SelectRange(select_range::SelectRange { from_id: "q1".into(), to_id: "q2".into() }),
        FormsCommand::SelectAllBlocks(select_all_blocks::SelectAllBlocks {}),
        FormsCommand::SearchOutline(search_outline::SearchOutline { value: "name".into() }),
    ]
}
//#endregion 🔖️CommandSurface

//#region 🔖️ManifestSanity
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let json = semio_framework_pack_json::to_json_string(&create_forms_app());
    for id in [builder::FORMS_PLAY_WINDOW_BLUEPRINT, support::FORMS_PLAY_WINDOW_TRY, responses::results::WINDOW] {
        assert!(json.contains(id), "window kind {id} missing from the manifest: {json}");
    }
    assert!(json.contains(blueprint::FORMS_PLAY_MODE_BLUEPRINT), "mode missing from the manifest");
    for body in [FORMS_PLAY_BODY_ARTIFACT, FORMS_PLAY_BODY_CATALOGUE, FORMS_PLAY_BODY_INSPECTION] {
        assert!(json.contains(body), "panel body {body} missing from the manifest");
    }
    assert!(json.contains("form.dictionary"), "artifact kind missing from the manifest");
}

#[semio_framework_async_macros::async_test]
async fn app_has_authoring_preview_and_response_windows() {
    let definition = create_forms_app();
    assert_eq!(definition.window_kinds.len(), 3);
    assert_eq!(definition.window_kinds[0].id, builder::FORMS_PLAY_WINDOW_BLUEPRINT);
    assert_eq!(definition.window_kinds[1].id, support::FORMS_PLAY_WINDOW_TRY);
    assert_eq!(definition.window_kinds[2].id, responses::results::WINDOW);
    assert_eq!(definition.modes[0].id, blueprint::FORMS_PLAY_MODE_BLUEPRINT);
    assert_eq!(definition.modes[1].id, fill::MODE);
    assert_eq!(definition.modes[1].layout_id.as_deref(), Some(fill::LAYOUT));
    assert_eq!(definition.modes[2].id, responses::MODE);
    assert!(definition.named_layouts.iter().any(|layout| layout.id == fill::LAYOUT));
}
//#endregion 🔖️ManifestSanity

//#region 🔖️Interaction
/// 🕹️ The `fields` domain is declared `HierarchyProvider::Topology`, transitive on both hover and
/// selection, and scoped to the blueprint (builder) window kind.
#[semio_framework_async_macros::async_test]
async fn fields_interaction_domain_is_declared_topology_and_transitive_on_the_blueprint_window() {
    let definition = create_forms_app();
    let fields = definition.interactions.iter().find(|interaction| interaction.id == FORMS_INTERACTION_FIELDS).expect("fields interaction domain declared");
    assert!(matches!(fields.hierarchy, HierarchyProvider::Topology));
    assert!(fields.hover.transitive, "fields hover must be transitive so a hovered step covers its questions");
    assert!(fields.selection.transitive, "fields selection must be transitive so a selected step covers its questions");
    let builder_window = definition.window_kinds.iter().find(|window| window.id == builder::FORMS_PLAY_WINDOW_BLUEPRINT).expect("blueprint window kind declared");
    assert!(builder_window.interactions.iter().any(|interaction_ref| interaction_ref.as_str() == FORMS_INTERACTION_FIELDS), "blueprint window must reference the fields interaction domain");
}

/// 🌳️ `interaction_topology` walks the document's own step/question nesting into `TopologyNode.parent`
/// links — a step has no parent, every question's parent is its owning step's row id.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_walks_step_nesting_into_parent_links() {
    let document = crate::standards::v1::subsets::any::io::text::snapshot::building_component_spec();
    let config = FormsConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = FormsPlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let fields = topology.domains.get(FORMS_INTERACTION_FIELDS).expect("fields domain present in topology");
    let steps = forms_steps(&document);
    let question_count: usize = steps.iter().map(|step| step.blocks.len()).sum();
    assert!(!steps.is_empty() && question_count > 0, "the building-component fixture must have steps and questions to make this assertion meaningful");
    assert_eq!(fields.ordered.len(), steps.len() + question_count, "topology must cover every step and every question");
}

/// 🌱️ A document with a step but no questions still contributes its (parent-less) section node —
/// only the field-granularity nodes are absent.
#[semio_framework_async_macros::async_test]
async fn interaction_topology_has_a_section_node_and_no_field_nodes_for_a_document_with_no_questions() {
    let document = crate::schema::empty_forms_snapshot();
    let config = FormsConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let cfg = ConfigView { snapshot: &config, window: None };
    let topology = FormsPlayApp::interaction_topology(&doc, &cfg).expect("valid retained interaction fixture");
    let fields = topology.domains.get(FORMS_INTERACTION_FIELDS).expect("fields domain present in topology");
    assert!(!fields.ordered.is_empty(), "the empty document's own single step still contributes a section node");
    assert!(fields.ordered.iter().all(|node| node.granularity == FORMS_INTERACTION_GRANULARITY_SECTION), "an empty document has sections but no fields");
}
//#endregion 🔖️Interaction

//#region 🔖️CrossCutting
#[semio_framework_async_macros::async_test]
async fn add_question_materializes_kind_default() {
    let mut app = forms_app_with_registry().await;
    let steps_before = forms_steps(&app.snapshot().expect("projection")).len();
    assert!(steps_before > 0, "seeded fixture has at least one step to receive the question");
    dispatch(&mut app, FormsCommand::AddQuestion(add_question::AddQuestion { kind: "text".into(), step_id: None, index: None })).await;
    let spec = app.snapshot().expect("projection");
    assert!(crate::schema::flatten_questions(&spec).iter().any(|(_, question)| question.kind == "text"), "kind default materialized from the registry");
}

#[semio_framework_async_macros::async_test]
async fn initial_document_starts_with_a_blank_editable_form() {
    let app = forms_app().await;
    let spec = app.snapshot().expect("projection");
    assert_eq!(spec.definition.steps.len(), 1);
    let expected: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧪️tests/🧫️fixtures/🔬️contract/🌱️blank/🔣️.json")).unwrap();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&spec.definition)).unwrap(), expected);
    assert!(crate::schema::flatten_questions(&spec).is_empty());
    assert!(spec.responses.is_empty());
    let mut app = app;
    dispatch(&mut app, FormsCommand::AddQuestion(add_question::AddQuestion { kind: "text".into(), step_id: None, index: None })).await;
    assert_eq!(crate::schema::flatten_questions(&app.snapshot().unwrap()).len(), 1);
}

#[semio_framework_async_macros::async_test]
async fn extension_question_falls_back_without_contribution() {
    for (locale, expected) in [(semio_ui_locale::Locale::En, "Extension unavailable"), (semio_ui_locale::Locale::De, "Erweiterung nicht verfügbar")] {
        let view = semio_plugin::ViewModel { locale, ..semio_plugin::ViewModel::new(locale, semio_ui_locale::Terminology::Native) };
        let node = render_extension_question(&building_component_question(), &Object::new(), &[], crate::question_extensions::ExtensionSurface::Try { window_id: "fill-1", window_kind_id: "forms-try" }, true, forms_play_labels(&view));
        let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("semantic component"))).expect("component JSON");
        assert!(json.contains(expected));
    }
}

#[semio_framework_async_macros::async_test]
async fn extension_question_emits_external_slot_when_contribution_registered() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let node = render_extension_question(&building_component_question(), &Object::new(), &building_component_contributions(), crate::question_extensions::ExtensionSurface::Try { window_id: "fill-1", window_kind_id: "forms-try" }, true, forms_play_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)));
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("semantic component"))).expect("component JSON");
    assert!(json.contains("\"type\":\"extension\""));
    assert!(json.contains("forms-module-procedural"));
}

/// 🗂️ The open `forms.questionKind` topic shape must resolve the extension question.
#[semio_framework_async_macros::async_test]
async fn extension_question_emits_external_slot_when_topic_contribution_registered() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let topic_only = vec![ProgramContributionEntry {
        plugin_id: "forms-module-procedural".into(),
        topic_contribution: Some(semio_plugin::TopicContribution::new(
            "forms.questionKind",
            semio_framework_value::DslValue::object([
                ("appId".to_string(), semio_framework_value::DslValue::String("forms-module-procedural".to_string())),
                ("questionKind".to_string(), semio_framework_value::DslValue::String("buildingComponent".to_string())),
                ("label".to_string(), semio_framework_value::ToValue::to_value(&LocalizedLabel::native("Building Component", "Bauteil"))),
                ("iconId".to_string(), semio_framework_value::DslValue::String("building".to_string())),
                ("paramsBodyKey".to_string(), semio_framework_value::DslValue::String("params".to_string())),
                ("previewBodyKey".to_string(), semio_framework_value::DslValue::String("preview".to_string())),
            ]),
        )),
    }];
    let node = render_extension_question(&building_component_question(), &Object::new(), &topic_only, crate::question_extensions::ExtensionSurface::Try { window_id: "fill-1", window_kind_id: "forms-try" }, true, forms_play_labels(&semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)));
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("semantic component"))).expect("component JSON");
    assert!(json.contains("\"type\":\"extension\""));
    assert!(json.contains("forms-module-procedural"));
}

/// 🗂️ `catalogue_kinds` must surface topic-contributed kinds.
#[semio_framework_async_macros::async_test]
async fn catalogue_kinds_includes_topic_contributed_kinds() {
    let contributions = vec![ProgramContributionEntry {
        plugin_id: "forms-module-procedural".into(),
        topic_contribution: Some(semio_plugin::TopicContribution::new(
            "forms.questionKind",
            semio_framework_value::DslValue::object([
                ("appId".to_string(), semio_framework_value::DslValue::String("forms-module-procedural".to_string())),
                ("questionKind".to_string(), semio_framework_value::DslValue::String("buildingComponent".to_string())),
                ("label".to_string(), semio_framework_value::ToValue::to_value(&LocalizedLabel::native("Building Component", "Bauteil"))),
                ("iconId".to_string(), semio_framework_value::DslValue::String("building".to_string())),
                ("paramsBodyKey".to_string(), semio_framework_value::DslValue::String("params".to_string())),
                ("previewBodyKey".to_string(), semio_framework_value::DslValue::String("preview".to_string())),
            ]),
        )),
    }];
    let kinds = catalogue_kinds(&contributions, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    assert!(kinds.iter().any(|(kind, label, _)| kind == "buildingComponent" && label == "Building Component"));
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_renders_a_diagnostic_instead_of_panicking() {
    use crate::editor::forms::unit_tests::context::render;
    let mut app = forms_app().await;
    assert!(render(&mut app, "forms.play.nope").await.contains("Unknown body"));
}

/// 🧬️ REGISTERED convergence pair: forms publishes bounded tool proofs, so a registry-less pair faults
/// `interactive-job.catalog-authority` at construction before any edit lands.
#[semio_framework_async_macros::async_test]
async fn two_instances_converge_disjoint_edits() {
    semio_plugin::artifact_app_laws::assert_two_registered_instances_converge_with_members::<EditorApp<FormsPlayApp>, crate::FormsMembers, (usize, usize), _, _>(
        "mem://forms-convergence",
        || async { semio_plugin::App { definition: create_forms_app(), examples: Vec::new() } },
        FormsCommand::AddQuestion(add_question::AddQuestion { kind: "text".into(), step_id: None, index: None }),
        FormsCommand::AddStep(add_step::AddStep {}),
        |app| {
            let projection = app.snapshot().expect("materialize projection");
            let steps = forms_steps(&projection);
            (steps.len(), steps[0].blocks.len())
        },
        semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(),
    )
    .await;
}
//#endregion 🔖️CrossCutting

//#region 🔖️MediaPorts
#[semio_framework_async_macros::async_test]
async fn export_media_dictionary_out_returns_default_values() {
    let app = forms_app().await;
    let document = app.snapshot().expect("projection");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let media = <FormsPlayApp as ArtifactEditor>::export_media("dictionary:out", &doc).expect("export dictionary:out");
    assert_eq!(media.media_type, MediaType { class: MediaClass::Data, form: MediaForm::Value });
    let MediaPayload::Intrinsic { schema, value } = media.payload else { panic!("expected intrinsic payload") };
    assert_eq!(schema, "form.dictionary");
    assert!(value.as_object().is_some());
    let dictionary=semio_framework_value_dictionary::QuestionDictionary::from_intrinsic(value).expect("actual configured dictionary");
    assert_eq!(dictionary,crate::schema::configured_dictionary(&document).expect("configured defaults"));
}

#[semio_framework_async_macros::async_test]
async fn export_media_document_out_round_trips_through_pack() {
    let app = forms_app().await;
    let document = app.snapshot().expect("projection");
    let history = semio_plugin::HistoryView::empty();
    let doc = ArtifactView::new(&document, &history);
    let media = <FormsPlayApp as ArtifactEditor>::export_media("artifact:out", &doc).expect("export document:out");
    let MediaPayload::Structured { schema, json } = media.payload else { panic!("expected structured payload") };
    assert_eq!(schema, FORMS_DOCUMENT_SCHEMA);
    let bytes = store::pack_rt::pack_value_from_base64(&json).expect("decode base64 pack");
    let decoded = <FormsSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode pack");
    assert_eq!(decoded, document);
}

#[semio_framework_async_macros::async_test]
async fn forms_io_exposes_dictionary_out_port() {
    let io = FormsPlayApp::io().expect("forms declares io");
    assert!(io.ports.iter().any(|port| port.id == "dictionary:out"));
}

/// 🔌️ Relocated from the deleted artifact `⚙️engine`'s own `forms_io()` unit test (ticket
/// 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) — asserts the full port shape, not just
/// presence, alongside `forms_io_exposes_dictionary_out_port` above.
#[semio_framework_async_macros::async_test]
async fn forms_io_declares_dictionary_out_port() {
    let io = forms_io();
    assert_eq!(io.artifact_schema, FORMS_DOCUMENT_SCHEMA);
    let dictionary_out = io.ports.iter().find(|port| port.id == "dictionary:out").expect("dictionary:out declared");
    assert_eq!(dictionary_out.direction, semio_plugin::MediaPortDirection::Out);
    assert_eq!(dictionary_out.kind_id.as_deref(), Some("form.dictionary"));
    assert_eq!(dictionary_out.multiplicity, semio_framework::PortMultiplicity::Many);
    let all_ports = io.all_ports().await;
    assert!(all_ports.iter().any(|port| port.id == "artifact:in"));
    assert!(all_ports.iter().any(|port| port.id == "artifact:out"));
}
//#endregion 🔖️MediaPorts

/// 🌐️ Contributed field labels resolve from the same explicit axes as built-in fields.
#[semio_framework_async_macros::async_test]
async fn contributed_question_labels_follow_selected_axes() {
    let vectors: serde_json::Value = serde_json::from_str(fixture_text!("../../../🧩️extensions/🧪️tests/🧫️fixtures/🔣️contribution.json")).unwrap();
    let payload = semio_framework_pack_json::from_json_str(&vectors["payload"].to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let contributions = vec![ProgramContributionEntry { plugin_id: "playbook-module-procedural".into(), topic_contribution: Some(semio_plugin::TopicContribution::new("forms.questionKind", payload)) }];
    for case in vectors["cases"].as_array().unwrap() {
        let view = semio_plugin::ViewModel { locale: semio_ui_locale::Locale::parse(case["locale"].as_str().unwrap()).unwrap(), terminology: semio_ui_locale::Terminology::parse(case["terminology"].as_str().unwrap()).unwrap(), ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::parse(case["locale"].as_str().unwrap()).unwrap(), semio_ui_locale::Terminology::parse(case["terminology"].as_str().unwrap()).unwrap()) };
        let expected = vectors["payload"]["label"][case["terminology"].as_str().unwrap()][case["locale"].as_str().unwrap()].as_str().unwrap();
        assert_eq!(expected, case["expected"].as_str().unwrap());
        let kinds = catalogue_kinds(&contributions, &view);
        assert_eq!(kinds.iter().find(|(kind, _, _)| kind == "buildingComponent").map(|(_, label, _)| label.as_str()), Some(expected));
    }
}

#[semio_framework_async_macros::async_test]
async fn extension_question_preserves_large_utf8_payload_in_bounded_ui_chunks() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut question = building_component_question();
    question.params = Some(semio_framework_value::DslValue::object([("program".into(), semio_framework_value::DslValue::String("Höhe 高さ 🌊".repeat(100)))]));
    let surface = crate::question_extensions::ExtensionSurface::Try { window_id: "fill-utf8", window_kind_id: "forms-try" };
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let expected = crate::question_extensions::render_payload(&question, &Object::new(), support::FORMS_PLAY_APP_ID, surface, true).to_string();
    assert!(expected.len() > semio_ui_contract::UI_TEXT_MAX_BYTES);
    let node = render_extension_question(&question, &Object::new(), &building_component_contributions(), surface, true, forms_play_labels(&view)).unwrap();
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node)).unwrap();
    let tree: serde_json::Value = serde_json::from_str(&json).unwrap();
    for slot in tree["children"].as_array().unwrap() {
        let chunks = slot["component"]["props"]["paramsJsonChunks"].as_array().unwrap();
        assert!(chunks.len() > 1);
        assert!(chunks.iter().all(|value| value.as_str().unwrap().len() <= semio_ui_contract::UI_TEXT_MAX_BYTES));
        assert_eq!(chunks.iter().map(|value| value.as_str().unwrap()).collect::<String>(), expected);
    }
}

#[test]
fn paged_answer_factory_admits_exact_answer_and_baseline_wire_budgets() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_framework::ToolJobFactory;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🎮️commands/🎯️set-try-value/🧪️tests/🧫️fixtures/🔣️target.json")).unwrap();
    let contract = FormsPagedValueCommandJobFactory::new("s.forms.forms@1/*#editor").execution_contract();
    for row in fixture["paged"].as_array().unwrap() {
        let fragment = row["fragment"].as_str().unwrap();
        let answer = serde_json::to_string(&fragment.repeat(row["answerRepeat"].as_u64().unwrap() as usize)).unwrap();
        let baseline = serde_json::json!({"note":fragment.repeat(row["baselineRepeat"].as_u64().unwrap() as usize)}).to_string();
        let answer = semio_ui_contract::UiValue::try_text_chunks(&answer,16_384).unwrap();
        let baseline = semio_ui_contract::UiValue::try_text_chunks(&baseline,16_384).unwrap();
        let args = serde_json::json!({"key":"q","paramKey":"note","windowId":"fill-window","windowKindId":"forms-try","valueJsonChunks":serde_json::to_value(&answer).unwrap(),"initialValueJsonChunks":serde_json::to_value(&baseline).unwrap()});
        let raw = semio_framework_pack_json::parse(&args.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let value = crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(&raw);
        let FormsCommand::SetTryValue(payload) = FormsPlayApp::command_from_action("setTryValue",&mut Some(value),&mut None).unwrap() else { panic!("exact paged answer tool"); };
        for chunk in payload.value_json_chunks.as_ref().unwrap().iter().chain(payload.initial_value_json_chunks.as_ref().unwrap()) {
            assert!(chunk.len() <= 512);
            assert!(chunk.chars().map(semio_framework::public_invocation_char_cost).sum::<usize>() <= semio_framework::PUBLIC_INVOCATION_STRING_BYTES);
        }
        let wire = serde_json::json!({"action":"setTryValue","args":args}).to_string();
        let mut escaped = String::new();
        for character in wire.chars() {
            if character.is_ascii() { escaped.push(character); }
            else { for unit in character.encode_utf16(&mut [0;2]) { escaped.push_str(&format!("\\u{unit:04x}")); } }
        }
        assert!(escaped.len() > 16_384);
        assert!(escaped.len() <= contract.max_raw_wire_bytes);
        assert_eq!(contract.max_raw_wire_bytes,131_072);
        assert_eq!(contract.max_decoded_items,640);
    }
}

#[semio_framework_async_macros::async_test]
async fn paged_factory_admits_both_maximum_chunk_arrays_without_duplicate_routes() {
    let mut answer = vec![String::new();256];
    answer[255] = "null".into();
    let mut baseline = vec![String::new();256];
    baseline[255] = "{}".into();
    assert_eq!(semio_ui_contract::UiValue::join_text_chunks(answer.iter().map(String::as_str),16_384).unwrap(),"null");
    let mut excess = answer.clone();
    excess.push(String::new());
    assert!(semio_ui_contract::UiValue::join_text_chunks(excess.iter().map(String::as_str),16_384).is_err());
    let input = serde_json::json!({"key":"q","windowId":"fill-padding","windowKindId":"forms-try","valueJsonChunks":answer,"initialValueJsonChunks":baseline});
    let raw = semio_framework_pack_json::parse(&input.to_string(),semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let args = crate::standards::v1::subsets::any::io::text::snapshot::value_to_dsl(&raw);
    let view = semio_plugin::ViewModel { window_id:Some("fill-padding".into()),window_instances:vec![semio_plugin::ViewWindowInstance{id:"fill-padding".into(),window_kind_id:support::FORMS_PLAY_WINDOW_TRY.into()}],..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native) };
    let mut meta = semio_plugin::artifact_app_laws::meta("local");
    meta.view_state = Some(std::sync::Arc::new(view));
    let mut app = forms_app().await;
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0,"setTryValue",Some(args),&meta,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx(),semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("both maximum page arrays reach their exact registered factory");
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0,meta.instance_id,semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.expect("paged factory completes initial staging");
    assert!(receipt.effects.iter().any(|effect|matches!(effect,semio_framework::kernel::Effect::DispatchAction{action,..} if action==set_try_value::SET_TRY_VALUE_STEP_ACTION_ID)));
    app.close();
}
