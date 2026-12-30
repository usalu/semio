use crate::editor::architect::catalog::analysis_kind_picker_options;
use crate::{editor::architect::commands::adjacency::set_adjacency_field, editor::architect::commands::adjacency::set_adjacency_filter, editor::architect::commands::adjacency::set_adjacency_kind};
use crate::{editor::architect::commands::analysis::run_analysis, editor::architect::commands::analysis::run_report, editor::architect::commands::analysis::run_validation};
use crate::{editor::architect::commands::element::add_element, editor::architect::commands::element::remove_element};
use crate::editor::architect::commands::example::set_active_example;
use crate::{editor::architect::commands::exchange::export_program, editor::architect::commands::exchange::import_program, editor::architect::commands::exchange::import_program_request};
use crate::{editor::architect::commands::graph::node_graph_edit, editor::architect::commands::graph::node_graph_viewport};
use crate::{editor::architect::commands::register::add_register_item, editor::architect::commands::register::patch_register_item, editor::architect::commands::register::remove_register_item, editor::architect::commands::register::select_register};
use crate::{editor::architect::commands::register::add_step, editor::architect::commands::register::remove_step, editor::architect::commands::register::rename_step};
use crate::editor::architect::commands::search::query;
use crate::editor::architect::commands::template::apply;
use crate::{editor::architect::config::ArchitectConfig, editor::architect::config::ArchitectConfigMutation};
use crate::{editor::architect::modes::edit::windows::adjacency as adjacency_window, editor::architect::modes::edit::windows::graph as graph_window, editor::architect::modes::edit::windows::register as register_window, editor::architect::modes::edit::windows::report as report_window, editor::architect::modes::edit::windows::trace as trace_window};
use crate::{editor::architect::panels::catalogue as catalogue_panel, editor::architect::panels::document as document_panel, editor::architect::panels::inspection as inspection_panel};
use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
use crate::{standards::v1::subsets::any::schema::snapshot::sample_plugin, standards::v1::subsets::any::schema::snapshot::ProgramSnapshot};
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::HistoryView;
#[allow(unused_imports)]
use crate::{editor::architect::catalog::adjacency_kind_from_id, editor::architect::catalog::parse_entity_id, editor::architect::catalog::parse_entity_id_from_args, editor::architect::catalog::parse_register_id, editor::architect::catalog::report_kind_picker_options, editor::architect::catalog::REGISTER_IDS};
#[allow(unused_imports)]
use crate::editor::architect::modes::edit as edit_mode;
#[allow(unused_imports)]
use crate::{editor::architect::modes::report as report_mode, editor::architect::modes::review as review_mode};
#[allow(unused_imports)]
use crate::{editor::architect::presence::ArchitectPresence, editor::architect::presence::ArchitectPresenceMutation};
#[allow(unused_imports)]
use crate::standards::v1::subsets::any::schema::snapshot::ARCHITECT_PROGRAM_SCHEMA;
#[allow(unused_imports)]
use semio_framework_value::DslValue as Value;
#[allow(unused_imports)]
use semio_plugin::{app::ArtifactOwnedToolJobContext, app::ArtifactOwnedToolJobRequest, app::Dialect, app::InteractionView};
#[allow(unused_imports)]
use semio_plugin::{retained_command::ArtifactCommandWork, retained_command::ArtifactRetainedCommandInputs, retained_command::ArtifactRetainedCommandJob, retained_command::ArtifactRetainedCommandPayload, retained_command::BoundedArtifactCommandWork};
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionArgOption;
#[allow(unused_imports)]
use semio_plugin::ActionDefinition;
#[allow(unused_imports)]
use semio_plugin::ActionKind;
#[allow(unused_imports)]
use semio_plugin::AppOperationContext;
#[allow(unused_imports)]
use semio_plugin::ArtifactEditor;
#[allow(unused_imports)]
use semio_plugin::ArtifactOwnedToolJobFactory;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationContract;
#[allow(unused_imports)]
use semio_plugin::ArtifactToolPublicationLane;
#[allow(unused_imports)]
use semio_plugin::DraftView;
#[allow(unused_imports)]
use semio_plugin::Editor;
#[allow(unused_imports)]
use semio_plugin::GranularityDefinition;
#[allow(unused_imports)]
use semio_plugin::HierarchyProvider;
#[allow(unused_imports)]
use semio_plugin::HoverSpec;
#[allow(unused_imports)]
use semio_plugin::InteractionDefinition;
#[allow(unused_imports)]
use semio_plugin::InteractionRef;
#[allow(unused_imports)]
use semio_plugin::InteractiveJobClassification;
#[allow(unused_imports)]
use semio_ui_locale::Label;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::MergeMode;
#[allow(unused_imports)]
use semio_plugin::NoDraft;
#[allow(unused_imports)]
use semio_plugin::NoDraftMutation;
#[allow(unused_imports)]
use semio_plugin::SelectionMethod;
#[allow(unused_imports)]
use semio_plugin::SelectionMode;
#[allow(unused_imports)]
use semio_plugin::SelectionSpec;
#[allow(unused_imports)]
use semio_plugin::ToolExecutionContract;
#[allow(unused_imports)]
use semio_plugin::ToolFactoryKey;
#[allow(unused_imports)]
use semio_plugin::ToolJobFactory;
#[allow(unused_imports)]
use semio_plugin::ToolJobFactoryError;
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
pub(crate) mod context {
    use crate::editor::architect::*;
use crate::editor::architect::catalog::analysis_kind_picker_options;
use crate::{editor::architect::commands::adjacency::set_adjacency_field, editor::architect::commands::adjacency::set_adjacency_filter, editor::architect::commands::adjacency::set_adjacency_kind};
use crate::{editor::architect::commands::analysis::run_analysis, editor::architect::commands::analysis::run_report, editor::architect::commands::analysis::run_validation};
use crate::{editor::architect::commands::element::add_element, editor::architect::commands::element::remove_element};
use crate::editor::architect::commands::example::set_active_example;
use crate::{editor::architect::commands::exchange::export_program, editor::architect::commands::exchange::import_program, editor::architect::commands::exchange::import_program_request};
use crate::{editor::architect::commands::graph::node_graph_edit, editor::architect::commands::graph::node_graph_viewport};
use crate::{editor::architect::commands::register::add_register_item, editor::architect::commands::register::patch_register_item, editor::architect::commands::register::remove_register_item, editor::architect::commands::register::select_register};
use crate::editor::architect::commands::search::query;
use crate::editor::architect::commands::template::apply;
use crate::{editor::architect::config::ArchitectConfig, editor::architect::config::ArchitectConfigMutation};
use crate::{editor::architect::modes::edit::windows::adjacency as adjacency_window, editor::architect::modes::edit::windows::graph as graph_window, editor::architect::modes::edit::windows::register as register_window, editor::architect::modes::edit::windows::report as report_window, editor::architect::modes::edit::windows::trace as trace_window};
use crate::{editor::architect::panels::catalogue as catalogue_panel, editor::architect::panels::document as document_panel, editor::architect::panels::inspection as inspection_panel};
use crate::standards::v1::subsets::any::schema::mutations::ProgramMutation;
use crate::{standards::v1::subsets::any::schema::snapshot::sample_plugin, standards::v1::subsets::any::schema::snapshot::ProgramSnapshot};
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::EditorApp;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::HistoryView;
    use semio_plugin::artifact_app_laws::{close_registered_fixture_app, meta, new_app_with_registry_and_members, settle_registered_typed_operation};
    use semio_plugin::{App, Effect, InvocationResult, PluginApp, VcsArtifactApp, ViewModel};
    
    /// ✏️ `ArchitectPlayApp` implements the AUTHORING trait `ArtifactEditor`, not the runtime
    /// `ArtifactApp` — `EditorApp<ArchitectPlayApp>` (SDK adapter, contract §2.1) is the real
    /// `ArtifactApp` implementor `VcsArtifactApp` wraps, exactly the way
    /// `PluginBuilder::editor::<ArchitectPlayApp>` builds it.
    type MountedArchitectApp = VcsArtifactApp<EditorApp<ArchitectPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>;

    /// 🔒️ Self-closing app handle: every registry-backed app owns Stores that must retire through the
    /// bounded close protocol before drop (`artifact store reached Drop without its exact terminal-empty
    /// shallow-shell witness`), so `Drop` runs `close_registered_fixture_app` for every test that returns
    /// early — a panicking test leaves the witness alone so the FIRST failure stays the reported one.
    /// Field `1` is the fixture's ONE original caller scope: every call that needs a `cx` threads `app.1.cx()`, and the
    /// scope pays the caller's terminal retirement after the paid app close.
    pub struct ArchitectApp(pub MountedArchitectApp, pub semio_plugin::artifact_app_laws::OriginalFixtureScope);

    impl std::ops::Deref for ArchitectApp {
        type Target = MountedArchitectApp;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }

    impl std::ops::DerefMut for ArchitectApp {
        fn deref_mut(&mut self) -> &mut Self::Target {
            &mut self.0
        }
    }

    impl Drop for ArchitectApp {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                close_registered_fixture_app(&mut self.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, self.1.cx()).expect("original caller paid app close");
            }
        }
    }
    
    /// 🧪️ The app instance every test builds — registry-backed, because there is no other kind.
    /// `EditorApp<ArchitectPlayApp>` publishes a `bounded_first_step_tool_proofs!` roster, and
    /// `with_registry_on_bus` joins that roster against the registry's `Migrated` tool ids
    /// (`AppActionRegistry::validate_tool_job_rows`): an empty registry declares none of them, so the
    /// registry-LESS `VcsArtifactApp::new` fails construction outright with
    /// `interactive-job.catalog-authority … generated_migrated=false, migrated={}`.
    pub async fn new_app() -> ArchitectApp {
        app_with_registry().await
    }
    
    /// 🚧️ SDK GAP (w0-f-report Gap 3): `new_app_with_registry`/`assert_declared_actions_bridge_to_commands`
    /// still take `fn() -> App` (the pre-migration manifest wrapper), unchanged for this ticket —
    /// `create_architect_app` now returns `AppDefinition`, so wrap it in a throwaway `App` (empty
    /// examples) rather than widen the framework test context signature.
    pub fn architect_app_manifest_for_tests() -> App {
        App { definition: create_architect_app(), examples: Vec::new() }
    }

    semio_plugin::history_edit_acceptance_law!("architect", ArchitectPlayApp, architect_app_manifest_for_tests, "../..");
    
    /// 🧬️ A wrapper carrying the real registry so kind discipline (View-emits-operations rejection) runs.
    pub async fn app_with_registry() -> ArchitectApp {
        let scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
        let mut app = new_app_with_registry_and_members::<EditorApp<ArchitectPlayApp>, semio_s_artifact_stdio_semio::SemioMembers>(architect_app_manifest_for_tests, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
        app.bind_instance_id(meta("local").instance_id).await;
        ArchitectApp(app, scope)
    }
    
    /// 🧾️ A SETTLED dispatch: a mounted app answers first and publishes afterwards, so every caller
    /// must drive the same bounded continuation and ACK protocol the plugin host drives
    /// (`settle_registered_typed_operation`) before reading the snapshot back — and must apply the
    /// `LoadDocument` effects the host would apply. Without the `bind_instance_id`/settle pair every
    /// typed command is refused with `interactive-job.live-instance`.
    pub async fn dispatch(app: &mut ArchitectApp, command: ArchitectCommand) -> InvocationResult {
        let mut result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("dispatch");
        let settled = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("settle");
        result.requested_effects.extend(settled.effects);
        for effect in &result.requested_effects {
            if let Effect::LoadDocument { pack, spr } = effect {
                let files = store::os_store::serialization::ArtifactPackFiles { pack: pack.clone(), spr: spr.clone(), ops: String::new() };
                semio_plugin::artifact_app_laws::load_document(&mut app.0, &files, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("test host applies load-document effect");
            }
        }
        result
    }

    /// ↩️ An `undo`/`redo` verb is a FRAMEWORK-RESERVED job, not a typed command: admitted, then
    /// committed through its reserved job, then published — all three steps or the projection never moves.
    pub async fn history_verb(app: &mut ArchitectApp, action: &str) {
        semio_plugin::artifact_app_laws::settle_history_verb(&mut app.0, action, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    }

    /// 🕹️ The framework's own injected `interactionSelect` verb takes that same reserved-job lane.
    pub async fn framework_verb(app: &mut ArchitectApp, action: &str, payload: &semio_framework_value::DslValue) {
        let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, Some(payload.clone()), &meta("local"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{action} admission: {fault:?}"));
        semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} reserved-job commit: {fault:?}"));
        settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action} publication: {fault:?}"));
    }
    
    pub async fn render(app: &mut ArchitectApp, body_key: &str) -> String {
        semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app.0, body_key, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), app.1.cx()).await.expect("retire app render")
    }
    
    /// 🔀️ Drives a typed `ArchitectCommand` straight through `ArchitectCommand::dispatch` — mirrors
    /// `cad`'s `drive`/`drive_with_config` harness.
    ///
    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: dispatches through
    /// `ArchitectCommand::dispatch` directly instead of `ArtifactEditor::handle` — `handle`'s
    /// `interaction: &semio_plugin::app::InteractionView<'_>` parameter has `pub(crate)`
    /// fields in that crate, so this crate's own tests cannot construct one; no `ArchitectCommand`
    /// row reads the "program" domain's live selection (see `handle`'s own doc comment), so
    /// `dispatch`'s plain 2-arg shape (no `ctx`) already carries everything every handler needs.
    pub fn drive(command: &ArchitectCommand, program: &ProgramSnapshot) -> Emit<ProgramMutation, ArchitectConfigMutation> {
        drive_with_config(command, program, &ArchitectPlayApp::initial_config())
    }
    
    pub fn drive_with_config(command: &ArchitectCommand, program: &ProgramSnapshot, config: &ArchitectConfig) -> Emit<ProgramMutation, ArchitectConfigMutation> {
        let history = HistoryView::empty();
        let doc = ArtifactView::new(program, &history);
        let cfg = ConfigView { snapshot: config, window: None };
        command.dispatch(&doc, &cfg).expect("dispatch")
    }
    
    /// 🧮️ Folds an `Emit`'s `config_mutations` onto a base `ArchitectConfig` — mirrors what
    /// `VcsArtifactApp`'s config store does when it dispatches them.
    pub fn config_after(emit: &Emit<ProgramMutation, ArchitectConfigMutation>, base: &ArchitectConfig) -> ArchitectConfig {
        use protocol::{ColdMutation, Mutation};
        let mut next = base.clone();
        for operation in &emit.config_mutations {
            let diff = operation.diff(&next).into_parts().0;
            next = protocol::apply_diff_cold(&diff, &next).expect("config mutation diff");
        }
        next
    }
    
    pub fn project_render(node: semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>) -> String {
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node.expect("render"))).expect("retire semantic tree")
    }
    
    pub fn render_direct(body_key: &str, program: &ProgramSnapshot, config: &ArchitectConfig) -> String {
        let history = HistoryView::empty();
        let tree = ArchitectPlayApp::render(body_key, &ArtifactView::new(program, &history), &ConfigView { snapshot: config, window: None }, &ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("editor render");
        semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("retire editor tree")
    }
}

use crate::editor::architect::*;
use crate::editor::architect::catalog::analysis_kind_from_str;
use crate::standards::v1::subsets::any::schema::mutations::create_register_row;
use crate::standards::v1::subsets::any::schema::registers::{catalog::{RegisterKey, RegisterRow}, AdjacencyKind, AnalysisKind};
use semio_plugin::PluginApp;
use serde_json::json;

//#region 🔖️CommandSurface
/// 🎯️ One value per `app_commands!` row — the fixture behind the wire laws below.
fn every_command() -> Vec<ArchitectCommand> {
    vec![
        ArchitectCommand::SelectRegister(select_register::SelectRegister { register_id: "risks".into() }),
        ArchitectCommand::AddRegisterItem(add_register_item::AddRegisterItem { register_id: "elements".into(), name: "Room".into(), template_id: None }),
        ArchitectCommand::RemoveRegisterItem(remove_register_item::RemoveRegisterItem { register_id: "elements".into(), entity_id: "e1".into() }),
        ArchitectCommand::PatchRegisterItem(patch_register_item::PatchRegisterItem { register_id: "elements".into(), entity_id: "e1".into(), patch_json: "{\"name\":\"X\"}".into() }),
        ArchitectCommand::SetAdjacencyField(set_adjacency_field::SetAdjacencyField { entity_id: "a1".into(), field: "kind".into(), value_json: "\"required\"".into() }),
        ArchitectCommand::ApplyTemplate(apply::ApplyTemplate { template_id: "t1".into() }),
        ArchitectCommand::AddElement(add_element::AddElement { name: "Room".into() }),
        ArchitectCommand::RemoveElement(remove_element::RemoveElement { element_id: "e1".into() }),
        ArchitectCommand::RunValidation(run_validation::RunValidation {}),
        ArchitectCommand::RunAnalysis(run_analysis::RunAnalysis { analysis_kind: "gap".into() }),
        ArchitectCommand::RunReport(run_report::RunReport { report_kind: "executiveSummary".into() }),
        ArchitectCommand::ExportProgram(export_program::ExportProgram { format: "xlsx".into() }),
        ArchitectCommand::ImportProgramRequest(import_program_request::ImportProgramRequest {}),
        ArchitectCommand::ImportProgram(import_program::ImportProgram { name: "a.csv".into(), payload: "text".into() }),
        ArchitectCommand::NodeGraphEdit(node_graph_edit::NodeGraphEdit { operations_json: "[]".into() }),
        ArchitectCommand::NodeGraphViewport(node_graph_viewport::NodeGraphViewport { viewport: semio_os_kernel::Viewport2d::default() }),
        ArchitectCommand::SetAdjacencyKind(set_adjacency_kind::SetAdjacencyKind { element_a_id: "a".into(), element_b_id: "b".into(), kind: None, cycle: true }),
        ArchitectCommand::Search(query::Search { query: "hall".into() }),
        ArchitectCommand::SetAdjacencyFilter(set_adjacency_filter::SetAdjacencyFilter { kind: None }),
        ArchitectCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: "demo".into() }),
        ArchitectCommand::RemoveStep(remove_step::RemoveStep { step_id: "e1".into() }),
        ArchitectCommand::RenameStep(rename_step::RenameStep { step_id: "e1".into(), title: "Main Hall".into() }),
        ArchitectCommand::AddStep(add_step::AddStep {}),
    ]
}

#[semio_framework_async_macros::async_test]
async fn command_ids_are_unique_and_cover_every_row() {
    let commands = every_command();
    let ids: Vec<&str> = commands.iter().map(ArchitectCommand::command_id).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate command ids in {ids:?}");
    assert_eq!(ids.len(), 23, "every ArchitectCommand row must be covered by every_command()");
}

#[semio_framework_async_macros::async_test]
async fn every_command_round_trips_text_and_binary_under_its_declared_wire_keyword() {
    for command in every_command() {
        semio_os_store_test_support::assert_op_text_binary_equivalence(&command);
        let printed = protocol::OpText::print_op(&command);
        let keyword = printed.split_whitespace().next().unwrap_or_default().to_string();
        assert!(keyword.contains('-') || keyword == "search", "row {} printed a non-kebab keyword {printed:?}", command.command_id());
    }
}

/// 🧷️ Pins the exact pre-migration bytes for every row whose `Option`/`bool` fields make the
/// `None`/`Some` cases distinct on the wire — copied verbatim out of the ticket's
/// `🧪️wire-baseline-before.txt`, captured from the pre-migration hand-written `ArchitectCommand`.
#[semio_framework_async_macros::async_test]
async fn optional_field_rows_keep_their_pre_migration_bytes() {
    let hex = |command: &ArchitectCommand| protocol::OpBinary::encode_op(command).expect("encode").iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    assert_eq!(hex(&ArchitectCommand::AddRegisterItem(add_register_item::AddRegisterItem { register_id: "elements".into(), name: "Room".into(), template_id: None })), "01010204526f6f6d08656c656d656e747302000601010600");
    assert_eq!(hex(&ArchitectCommand::AddRegisterItem(add_register_item::AddRegisterItem { register_id: "elements".into(), name: "Room".into(), template_id: Some("t1".into()) })), "01010304526f6f6d08656c656d656e747302743103000601010600020602");
    assert_eq!(hex(&ArchitectCommand::RunValidation(run_validation::RunValidation {})), "01080000");
    assert_eq!(hex(&ArchitectCommand::ImportProgramRequest(import_program_request::ImportProgramRequest {})), "010c0000");
    assert_eq!(hex(&ArchitectCommand::SetAdjacencyKind(set_adjacency_kind::SetAdjacencyKind { element_a_id: "a".into(), element_b_id: "b".into(), kind: None, cycle: true })), "01100201610162030006000106010302");
    assert_eq!(
        hex(&ArchitectCommand::SetAdjacencyKind(set_adjacency_kind::SetAdjacencyKind { element_a_id: "a".into(), element_b_id: "b".into(), kind: Some("required".into()), cycle: false })),
        "01100301610162087265717569726564040006000106010206020301"
    );
    assert_eq!(hex(&ArchitectCommand::SetAdjacencyFilter(set_adjacency_filter::SetAdjacencyFilter { kind: None })), "01120000");
    assert_eq!(hex(&ArchitectCommand::SetAdjacencyFilter(set_adjacency_filter::SetAdjacencyFilter { kind: Some("required".into()) })), "01140108726571756972656401000600");
}

/// 🎯️ Every app-declared action must bridge through `command_from_action` and round-trip
/// `command_id`.
#[semio_framework_async_macros::async_test]
async fn command_from_action_covers_every_declared_action_and_rejects_unknown_ones() {
    semio_plugin::artifact_app_laws::assert_declared_actions_bridge_to_commands::<semio_plugin::EditorApp<ArchitectPlayApp>>(context::architect_app_manifest_for_tests).await;
    assert!(ArchitectPlayApp::command_from_action("notARealAction", &mut None, &mut None).is_err());
}

/// 🎯️ Spot-check a representative sample of action ids round-tripping into the expected typed
/// `ArchitectCommand` variant.
#[semio_framework_async_macros::async_test]
async fn command_from_action_bridges_declared_actions() {
    assert!(matches!(ArchitectPlayApp::command_from_action("runValidation", &mut None, &mut None), Ok(ArchitectCommand::RunValidation(_))));
    assert!(matches!(ArchitectPlayApp::command_from_action("search", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "query": "hall" }))).clone()), &mut None), Ok(ArchitectCommand::Search(query::Search { query })) if query == "hall"));
    assert!(matches!(
        ArchitectPlayApp::command_from_action("selectRegister", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "registerId": "risks" }))).clone()), &mut None),
        Ok(ArchitectCommand::SelectRegister(select_register::SelectRegister { register_id })) if register_id == "risks"
    ));
}

/// 📚️ The playground navbar dispatches `setActiveExample` on boot; before it was declared the shell
/// dropped it as an undeclared action and logged this app's only console error. It must bridge, be
/// admitted by the retained catalogue, and reload the document outside undo history.
#[semio_framework_async_macros::async_test]
async fn set_active_example_is_declared_bridged_and_loads_the_document() {
    assert!(ARCHITECT_RETAINED_TOOL_IDS.contains(&"setActiveExample"), "setActiveExample must carry a retained catalogue row");
    assert!(ARCHITECT_DOCUMENT_TOOL_IDS.contains(&"setActiveExample"), "setActiveExample takes the document reduce lane");
    let definition = create_architect_app();
    assert!(
        definition.commands.iter().any(|command| command.id == "setActiveExample"),
        "setActiveExample must sit in the app-level command roster, else the shell drops the navbar's boot dispatch"
    );
    let command = ArchitectPlayApp::command_from_action("setActiveExample", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "demo" }))).clone()), &mut None).expect("setActiveExample bridges");
    assert!(matches!(&command, ArchitectCommand::SetActiveExample(payload) if payload.example_id == "demo"));
    assert_eq!(ArchitectPlayApp::command_id(&command), "setActiveExample");
    let emit = context::drive(&command, &sample_plugin());
    assert!(emit.artifact_mutations.is_empty(), "whole-document load must not go through the Mutation enum");
    assert!(matches!(emit.effects.first(), Some(semio_plugin::Effect::LoadDocument { .. })), "setActiveExample must emit a LoadDocument effect");
}

/// 🙈️ An example id this app does not publish is a no-op, not a fault — the navbar dispatches
/// whatever its combobox holds, including ids belonging to a sibling plugin.
#[semio_framework_async_macros::async_test]
async fn an_unknown_example_id_loads_nothing() {
    let command = ArchitectPlayApp::command_from_action("setActiveExample", &mut Some((semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "exampleId": "not-an-architect-example" }))).clone()), &mut None).expect("setActiveExample bridges");
    let emit = context::drive(&command, &sample_plugin());
    assert!(emit.effects.is_empty() && emit.artifact_mutations.is_empty());
}
//#endregion 🔖️CommandSurface

//#region 🔖️Manifest
#[semio_framework_async_macros::async_test]
async fn the_manifest_stitches_every_taxonomy_node() {
    let definition = create_architect_app();
    assert_eq!(definition.modes.len(), 3);
    assert_eq!(definition.window_kinds.len(), 5);
    for body_key in [document_panel::ARCHITECT_BODY_ARTIFACT, catalogue_panel::ARCHITECT_BODY_CATALOGUE, inspection_panel::ARCHITECT_BODY_INSPECTION] {
        assert!(definition.panel_tabs.iter().any(|tab| tab.body_key.as_deref() == Some(body_key)), "panel tab {body_key} is stitched into the manifest");
    }
    for window in [adjacency_window::ARCHITECT_WINDOW_ADJACENCY, graph_window::ARCHITECT_WINDOW_GRAPH, register_window::ARCHITECT_WINDOW_REGISTER, report_window::ARCHITECT_WINDOW_REPORT, trace_window::ARCHITECT_WINDOW_TRACE] {
        assert!(definition.window_kinds.iter().any(|kind| kind.id == window), "window kind {window} is stitched into the manifest");
    }
}

#[semio_framework_async_macros::async_test]
async fn an_unknown_body_key_falls_back_to_a_text_node() {
    let mut app = context::new_app().await;
    assert!(context::render(&mut app, "architect.nope").await.contains("Unknown body"));
}
//#endregion 🔖️Manifest

//#region 🔖️Behavior
#[semio_framework_async_macros::async_test]
async fn adjacency_matrix_renders_triangle_strip() {
    let program = sample_plugin();
    let json = context::render_direct(adjacency_window::ARCHITECT_BODY_ADJACENCY, &program, &ArchitectPlayApp::initial_config());
    assert!(json.contains('▲'));
    assert!(json.contains("Reception"));
}

#[semio_framework_async_macros::async_test]
async fn graph_body_emits_node_graph_scene() {
    let program = sample_plugin();
    let history = semio_plugin::HistoryView::empty();
    let cfg = ArchitectPlayApp::initial_config();
    let tree = ArchitectPlayApp::render(graph_window::ARCHITECT_BODY_GRAPH, &ArtifactView::new(&program, &history), &ConfigView { snapshot: &cfg, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("graph render");
    let semio_plugin::Component::Surface(props) = &tree.root.component else { panic!("graph surface") };
    let scene: semio_plugin::NodeGraphScene = semio_ui_scene::decode(props).expect("packed graph");
    assert_eq!(scene.nodes.len(), program.elements.len());
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("retire graph tree");
}

#[semio_framework_async_macros::async_test]
async fn set_adjacency_kind_cycles_required_to_preferred() {
    let program = sample_plugin();
    let adjacency = program.adjacencies.first().expect("adjacency");
    let emit = context::drive(&ArchitectCommand::SetAdjacencyKind(set_adjacency_kind::SetAdjacencyKind { element_a_id: adjacency.element_a_id.0.clone(), element_b_id: adjacency.element_b_id.0.clone(), kind: None, cycle: true }), &program);
    assert!(matches!(
        emit.artifact_mutations.first(),
        Some(ProgramMutation::ConnectAdjacency(payload)) if payload.adjacency.kind == AdjacencyKind::Preferred
    ));
}

#[semio_framework_async_macros::async_test]
async fn run_validation_populates_last_result_json() {
    let program = sample_plugin();
    let initial = ArchitectPlayApp::initial_config();
    let emit = context::drive_with_config(&ArchitectCommand::RunValidation(run_validation::RunValidation {}), &program, &initial);
    assert!(!context::config_after(&emit, &initial).last_result_json.is_empty());
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: search no longer auto-selects
/// its hits (selection is framework-owned `InteractionState` now, only ever mutated by the
/// framework's own injected `interactionSelect` handling, never by an app command's `Emit` —
/// mirrors `note`'s `add-block` precedent) — it still records the hits in `last_result_json` and
/// the query in `search_history_json`.
#[semio_framework_async_macros::async_test]
async fn search_finds_sample_elements() {
    let program = sample_plugin();
    let initial = ArchitectPlayApp::initial_config();
    let emit = context::drive_with_config(&ArchitectCommand::Search(query::Search { query: "Reception".into() }), &program, &initial);
    let config = context::config_after(&emit, &initial);
    assert!(!config.last_result_json.is_empty());
    assert!(!config.search_history_json.is_empty());
}

#[semio_framework_async_macros::async_test]
async fn select_register_does_not_mutate_the_application_cache() {
    let program = sample_plugin();
    let initial = ArchitectPlayApp::initial_config();
    let emit = context::drive_with_config(&ArchitectCommand::SelectRegister(select_register::SelectRegister { register_id: "stakeholders".into() }), &program, &initial);
    assert!(emit.config_mutations.is_empty());
    assert_eq!(context::config_after(&emit, &initial), initial);
}

#[semio_framework_async_macros::async_test]
async fn patch_register_item_updates_element_name() {
    let program = sample_plugin();
    let element_id = program.elements[0].header.id.clone();
    let emit = context::drive(&ArchitectCommand::PatchRegisterItem(patch_register_item::PatchRegisterItem { register_id: "elements".into(), entity_id: element_id.0, patch_json: json!({ "name": "Updated Reception" }).to_string() }), &program);
    assert!(matches!(
        emit.artifact_mutations.first(),
        Some(ProgramMutation::ReplaceRegisterRow(payload)) if payload.row.key() == RegisterKey::ProgramElement && payload.row.header().name == "Updated Reception"
    ));
}

#[semio_framework_async_macros::async_test]
async fn register_window_verbs_act_on_the_shown_register() {
    let program = sample_plugin();
    let element_id = program.elements[0].header.id.clone();
    let renamed = context::drive(&ArchitectCommand::RenameStep(rename_step::RenameStep { step_id: element_id.0.clone(), title: "Lobby".into() }), &program);
    assert!(matches!(
        renamed.artifact_mutations.first(),
        Some(ProgramMutation::RenameRegisterRow(payload)) if payload.register == RegisterKey::ProgramElement && payload.id == element_id && payload.new_name == "Lobby"
    ));
    let removed = context::drive(&ArchitectCommand::RemoveStep(remove_step::RemoveStep { step_id: element_id.0.clone() }), &program);
    assert!(matches!(removed.artifact_mutations.first(), Some(ProgramMutation::DeleteRegisterRow(payload)) if payload.id == element_id));
    let adjacencies = program.adjacencies.iter().filter(|row| row.element_a_id == element_id || row.element_b_id == element_id).count();
    assert_eq!(removed.artifact_mutations.len(), 1 + adjacencies);
    let added = context::drive(&ArchitectCommand::AddStep(add_step::AddStep {}), &program);
    assert!(matches!(
        added.artifact_mutations.first(),
        Some(ProgramMutation::CreateRegisterRow(payload)) if payload.row.key() == RegisterKey::ProgramElement && payload.row.header().name == "New entry"
    ));
}

#[test]
fn panel_verbs_address_the_attached_window_of_their_kind() {
    let instance = |id: &str, kind: &str| semio_plugin::ViewWindowInstance { id: id.into(), window_kind_id: kind.into() };
    let mut view = semio_plugin::ViewModel {
        window_id: Some("graph".into()),
        window_instances: vec![instance("graph", graph_window::ARCHITECT_WINDOW_GRAPH), instance("register", register_window::ARCHITECT_WINDOW_REGISTER)],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let select = ArchitectCommand::SelectRegister(select_register::SelectRegister { register_id: "risks".into() });
    let target = ArchitectPlayApp::retained_typed_window_config_target("selectRegister", &select, Some(&view)).expect("target");
    assert_eq!(target, Some(("register", register_window::ARCHITECT_WINDOW_REGISTER)));
    view.window_id = Some("register".into());
    assert_eq!(ArchitectPlayApp::retained_typed_window_config_target("selectRegister", &select, Some(&view)).expect("target"), None);
}

#[semio_framework_async_macros::async_test]
async fn formatted_report_renders_section_headings() {
    let mut program = sample_plugin();
    let initial = ArchitectPlayApp::initial_config();
    let emit = context::drive_with_config(&ArchitectCommand::RunReport(run_report::RunReport { report_kind: "executiveSummary".into() }), &program, &initial);
    let Some(ProgramMutation::CreateRegisterRow(create_register_row::CreateRegisterRow { row: RegisterRow::ReportRecord(record), .. })) = emit.artifact_mutations.first() else { panic!("authored report record") };
    let selected_report_id = record.header.id.clone();
    program.reports.push(record.clone());
    let config = report_window::config::ArchitectReportWindowConfig { selected_report_id: Some(selected_report_id) };
    let json = context::project_render(report_window::render(&program, &config, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native), &semio_plugin::TreeWindows::unhosted()));
    assert!(json.contains("Overview"));
    assert!(json.contains("architect-report.section"));
}

#[semio_framework_async_macros::async_test]
async fn analysis_kind_picker_maps_all_variants() {
    let options = analysis_kind_picker_options();
    assert_eq!(options.len(), 20);
    for option in &options {
        assert!(analysis_kind_from_str(&option.value).is_some(), "missing mapping for {}", option.value);
    }
    assert_eq!(analysis_kind_from_str("relationshipAnalysis"), Some(AnalysisKind::RelationshipAnalysis));
    assert_eq!(analysis_kind_from_str("unknown"), None);
}

#[semio_framework_async_macros::async_test]
async fn importing_a_register_sheet_is_one_edit_and_never_a_document_reload() {
    let program = sample_plugin();
    let payload = format!("register,id,name\nelements,{},Renamed\n", program.elements[0].header.id);
    let emit = context::drive(&ArchitectCommand::ImportProgram(import_program::ImportProgram { name: "rooms.csv".into(), payload }), &program);
    assert_eq!(emit.artifact_mutations.len(), 1);
    assert!(!emit.effects.iter().any(|effect| matches!(effect, semio_plugin::Effect::LoadDocument { .. })));
}

#[semio_framework_async_macros::async_test]
async fn the_import_request_opens_one_picker_for_every_format() {
    let program = sample_plugin();
    let emit = context::drive(&ArchitectCommand::ImportProgramRequest(import_program_request::ImportProgramRequest {}), &program);
    assert!(emit.artifact_mutations.is_empty(), "a file request edits nothing");
    let Some(semio_plugin::Effect::RequestFileOpen { accept, read_as, import_action, multiple, .. }) = emit.effects.first() else { panic!("importProgramRequest must request a file: {:?}", emit.effects) };
    assert_eq!((accept.as_str(), read_as.as_deref(), import_action.as_str(), *multiple), (".csv,.tsv,.xlsx,.json,.zip,.txt,.dsl", Some("dataUrl"), "importProgram", false));
}

#[semio_framework_async_macros::async_test]
async fn undo_redo_round_trips_through_the_wrapper() {
    let mut app = context::new_app().await;
    let before = app.snapshot().expect("projection").elements.len();
    context::dispatch(&mut app, ArchitectCommand::AddElement(add_element::AddElement { name: "Ward".into() })).await;
    assert_eq!(app.snapshot().expect("projection").elements.len(), before + 1);
    context::history_verb(&mut app, "undo").await;
    assert_eq!(app.snapshot().expect("projection").elements.len(), before);
    context::history_verb(&mut app, "redo").await;
    assert_eq!(app.snapshot().expect("projection").elements.len(), before + 1);
}

/// 🧬️ Kind-discipline wrapper: the real registry enforces View actions never emit document
/// operations. Exercising it here (rather than only the plain `new_app()`) is the reason
/// `context::app_with_registry` exists.
///
/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `setSelection` (the old
/// app-declared View action this test used to dispatch) is deleted — selection is the
/// framework's own injected `interactionSelect` verb now, never an app command. `selectRegister`
/// is the remaining view action closest in shape (config-only, no document mutation).
#[semio_framework_async_macros::async_test]
async fn view_actions_never_emit_artifact_mutations_under_the_real_registry() {
    let mut app = context::app_with_registry().await;
    let view = semio_plugin::ViewModel {
        window_id: Some("architect-register-test".into()),
        window_instances: vec![semio_plugin::ViewWindowInstance { id: "architect-register-test".into(), window_kind_id: register_window::ARCHITECT_WINDOW_REGISTER.into() }],
        ..semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let meta = semio_plugin::ActionMeta { view_state: Some(view), ..semio_plugin::artifact_app_laws::meta("local") };
    let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &ArchitectCommand::SelectRegister(select_register::SelectRegister { register_id: "risks".into() }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("select exact Register window");
    let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, semio_plugin::artifact_app_laws::meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("view publication settles");
    assert!(result.mutations.is_empty(), "selectRegister is a view action and must never reach document operations under kind discipline");
    assert!(!settled.lanes.contains(&semio_plugin::app::TypedOperationResultLane::Artifact), "a view row never publishes the document lane: {:?}", settled.lanes);
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: end-to-end proof the "program"
/// domain's real pick surface (the document panel's element rows) actually drives the framework's
/// injected `interactionSelect` — dispatches it directly (the only way a downstream crate can
/// populate a genuine `InteractionView`, see `context::drive`'s own doc comment), then confirms the
/// framework marked the SAME element row.
///
/// 👥️ The mark no longer lives in the rendered row. `stamp_and_cache_interaction_ui`'s
/// presence-stamping half was replaced by the render-plane presence OUTBOX
/// (`PluginApp::take_pending_presence` → `PresenceUpdate { node_key, own.selected }`), so a rendered
/// tree carries only the one tree-level DOMAIN binding and never a `"selected":true` row flag. Both
/// halves are asserted here: the binding that makes the rows pickable, and the outbox entry that
/// says the pick landed on THIS element's row key (`element_row` keys rows by the raw `EntityId`).
#[semio_framework_async_macros::async_test]
async fn interaction_select_stamps_the_picked_element_as_selected_in_the_document_panel() {
    let mut app = context::app_with_registry().await;
    let element_id = app.snapshot().expect("snapshot").elements[0].header.id.to_string();
    let targets = serde_json::to_string(&[serde_json::json!({ "granularity": ARCHITECT_INTERACTION_GRANULARITY_ENTITY, "id": element_id })]).expect("targets json");
    context::framework_verb(&mut app, "interactionSelect", &semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::json!({ "domainId": ARCHITECT_INTERACTION_PROGRAM, "targets": targets, "merge": "replace" }))).await;
    let rendered = context::render(&mut app, document_panel::ARCHITECT_BODY_ARTIFACT).await;
    assert!(rendered.contains(&element_id), "the rendered tree must still list the picked element");
    assert!(rendered.contains(&format!("\"interactionDomain\":\"{ARCHITECT_INTERACTION_PROGRAM}\"")), "the rendered tree must carry the one tree-level pick binding that makes its rows pickable: {rendered}");
    let presence = PluginApp::take_pending_presence(&mut *app).await;
    let selected = presence.iter().filter(|update| update.own.selected).map(|update| update.node_key.clone()).collect::<Vec<_>>();
    assert_eq!(selected, vec![element_id], "the framework wrapper must mark exactly the picked element's row key; outbox = {:?}", presence.iter().map(|update| (&update.node_key, update.own.selected)).collect::<Vec<_>>());
}
//#endregion 🔖️Behavior

//#region 🔖️ExampleArchiveLoad
/// 🚪️ The browser host answers the boot `setActiveExample`'s `Effect::LoadDocument` by handing the
/// pack/spr pair back through the document archive door with an empty member roster (`ShellHost`
/// `loadDocumentPair`); every composed `#[child]` slot must then be derived through
/// `genesis_child_pack`, or the closure completes `Incomplete` and the load is refused
/// (`document-archive-replacement.closure-rejected`).
#[semio_framework_async_macros::async_test]
async fn demo_example_load_settles_through_the_host_document_archive_door() {
    use semio_plugin::{artifact_app_laws, PluginApp};
    let mut app = context::app_with_registry().await;
    let instance = 7;
    app.bind_instance_id(instance).await;
    let meta = semio_plugin::ActionMeta { instance_id: instance, ..artifact_app_laws::meta("fixture") };
    semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &ArchitectCommand::SetActiveExample(crate::editor::architect::commands::example::set_active_example::SetActiveExample { example_id: "demo".into() }), &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("example dispatch");
    let mut loaded = None;
    for _ in 0..100_000 {
        app.0.maintenance_step(app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).unwrap();
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap();
        if let Some(page) = app.take_typed_operation_result_page(instance) {
            assert!(app.acknowledge_typed_operation_result(page.token).unwrap());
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
    PluginApp::begin_document_archive_load(&mut app.0, 91, protocol::DocumentArchivePack { parent_pack, parent_spr, members: Vec::new() }).expect("archive admission");
    let mut status = None;
    for _ in 0..1_000_000 {
        let polled = PluginApp::poll_document_archive_load(&mut app.0, 91, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("archive status");
        if matches!(polled.state, protocol::DocumentArchiveLoadState::Ready | protocol::DocumentArchiveLoadState::Cancelled | protocol::DocumentArchiveLoadState::Fault) {
            status = Some(polled);
            break;
        }
        let _ = PluginApp::maintenance_step(&mut app.0, app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.maintenance).expect("archive maintenance step");
        std::thread::yield_now();
    }
    let status = status.expect("archive load reaches a terminal state");
    assert_eq!(status.state, protocol::DocumentArchiveLoadState::Ready, "{}", String::from_utf8_lossy(&status.fault));
    PluginApp::acknowledge_document_archive_load(&mut app.0, 91).expect("archive acknowledgement");
    let snapshot = app.snapshot().expect("loaded snapshot");
    for (slot, child_id) in [("knowledge", snapshot.knowledge.child_id.clone()), ("benchmarks", snapshot.benchmarks.child_id.clone())] {
        assert!(app.child_store(slot, &child_id).await.is_some(), "the genesis-derived {slot} member is live after the load");
    }
    assert!(!snapshot.knowledge_payload.is_empty(), "the demo example must survive the archive door with its knowledge rows, not an empty table");
    assert!(!snapshot.benchmarks_payload.is_empty(), "the demo example must survive the archive door with its benchmark rows, not an empty table");
    for (slot, child_id, rows) in [
        ("knowledge", snapshot.knowledge.child_id.clone(), snapshot.knowledge_payload.len()),
        ("benchmarks", snapshot.benchmarks.child_id.clone(), snapshot.benchmarks_payload.len()),
    ] {
        let derived = crate::standards::v1::subsets::any::schema::snapshot::genesis_program_child_pack(&snapshot, slot, &child_id).unwrap_or_else(|| panic!("the loaded snapshot still derives its own {slot} member"));
        let table = <semio_s_artifact_stdio_semio_table_model::schema::snapshot::SemioTableSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&derived).unwrap_or_else(|error| panic!("the derived {slot} member decodes: {error}"));
        assert_eq!(table.rows.len(), rows, "the genesis-derived {slot} member must carry one row per loaded record");
    }
    artifact_app_laws::close_registered_fixture_app(&mut app.0, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, app.1.cx()).expect("original caller paid app close");
}
//#endregion 🔖️ExampleArchiveLoad

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<ArchitectPlayApp>>(create_architect_app).await;
}
