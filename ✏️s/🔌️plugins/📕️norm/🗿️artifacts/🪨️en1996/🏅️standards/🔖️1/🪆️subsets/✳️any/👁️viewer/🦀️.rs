//! 👁️ EN 1996 viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `En1996Viewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<En1996Viewer>` (framework SDK) is
//! the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use crate::modes::view::windows::{diagrams, viewport};
use semio_s_plugin_norm_app_surface::{StandardWindow, StandardWindows};
use semio_s_artifact_norm_en1996_model::En1996Snapshot;
use semio_s_artifact_norm_en1996_model::{EN1996_DIALECT, EN1996_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactView, ArtifactViewer, ConfigView, Fault, NoConfig, NoConfigMutation, NoPresence, NoPresenceMutation, ViewEmit, Viewer};
use semio_plugin::app::{Dialect, InteractionView};
use semio_ui_locale::Label;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Command
semio_plugin::view_commands! {
    /// 👁️ `En1996Viewer::Command`: the sole dispatch surface of this read-only viewer, `viewportAct` (stepping, field, track, playback). `dispatch` returns `ViewEmit`, so no row can carry an artifact or draft mutation; the step itself only folds into the ephemeral local view lane (`ephemeral`).
    pub enum En1996ViewCommand for En1996Snapshot, NoConfig, NoConfigMutation {
        "viewportAct" as "viewport-act" => viewport_act::ViewportAct,
    }
}

semio_s_plugin_norm_app_surface::norm_viewer_commands!(semio_s_artifact_norm_en1996_model::En1996Snapshot);

semio_s_plugin_norm_app_surface::norm_owned_view_tool_job_factory!(En1996ViewBoundedCommandJobFactory, En1996Viewer);

/// 🏋️ The model with the floor span of the load case the selection names.
fn picked_scene(document: &En1996Snapshot, report: &semio_s_plugin_norm_app_surface::NormViewReport, _view: &semio_s_plugin_norm_structural_scene::projection::ViewOptions, selection: &semio_s_plugin_norm_app_surface::NormSelection) -> semio_s_plugin_norm_structural_scene::StructuralScene {
    let load_case = semio_s_artifact_norm_en1996_scene::chosen_load_case(document, &selection.entities).map(|(_, case)| case);
    semio_s_artifact_norm_en1996_scene::live_scene_showing(document, report, load_case)
}

semio_s_plugin_norm_app_surface::norm_viewer_surface!(En1996Viewer, En1996ViewCommand, owner = "norm-eurocode-materials", variant = "en1996", report = |d: &En1996Snapshot, request: &semio_s_plugin_norm_compliance::LiveRequest| semio_s_plugin_norm_app_surface::paint_report_of(semio_s_artifact_norm_en1996_inferences::live::responsive(d, semio_s_plugin_norm_app_surface::PAINT_BUDGET, request), || semio_s_artifact_norm_en1996_inferences::live::progress(request.owner())), scene = |d: &En1996Snapshot, r: &semio_s_plugin_norm_app_surface::NormViewReport, _| semio_s_artifact_norm_en1996_scene::live_scene_of(d, r), diagrams = |d: &En1996Snapshot, r: &semio_s_plugin_norm_app_surface::NormViewReport, focus: Option<&str>| semio_s_plugin_norm_structural_scene::projection::memo_diagrams("en1996", d, r, focus.unwrap_or("\u{0}"), || semio_s_artifact_norm_en1996_scene_diagrams::diagrams(d, r, focus)).to_vec(), signature = signature_window, picked_scene = picked_scene);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_viewer_selection_law!(En1996Viewer, cases = crate::handcrafted::selection_cases::cases);
//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct En1996Viewer;

impl En1996Viewer {
    /// 🔒️ The explicit read-only marker of the viewer: it emits no artifact, config or draft mutation and projects the persisted placements only.
    pub const READ_ONLY: bool = true;
}

impl ArtifactViewer for En1996Viewer {
    /// 📢️ Localized notices of the refusal and warning codes this norm app raises.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        semio_s_plugin_norm_app_surface::norm_fault_notices()
    }
    type Snapshot = En1996Snapshot;
    type Mutation = semio_s_artifact_norm_en1996_mutations::En1996Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = crate::lanes::NormLaneTransient;
    type TransientMutation = crate::lanes::NormLaneTransientMutation;
    type Command = En1996ViewCommand;

    const DIALECT: Dialect = EN1996_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = EN1996_DOCUMENT_SCHEMA;

    semio_s_plugin_norm_app_surface::norm_exact_viewer_store_ownership!(lanes);

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::ViewerApp<Self>>) -> Result<(), Fault> {
        En1996ViewBoundedCommandJobFactory::register(registry)
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_s_plugin_norm_app_surface::build_norm_view_tool_job::<Self>(request, output, cx)
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::ViewerApp<En1996Viewer>,
        owner_file: "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🦀️.rs",
        controller: "s.norm-eurocode-materials.en1996@1/*#viewer",
        artifact_schema: "semio.norm.en1996/v1",
        factory: "En1996ViewBoundedCommandJobFactory",
        factory_type: En1996ViewBoundedCommandJobFactory,
        contract: semio_s_plugin_norm_app_surface::norm_bounded_contract(),
        tools: ["viewportAct"]
    }

    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        Ok(semio_s_plugin_norm_app_surface::viewer_interaction_topology::<Self>(doc.snapshot))
    }

    fn command_id(command: &Self::Command) -> &'static str {
        command.command_id()
    }

    semio_s_plugin_norm_app_surface::norm_view_command_from_action!(En1996ViewCommand);

    /// 🫧️ The ephemeral local view lane: stepping checks and combinations folds into this client's transient, never into the document.
    fn ephemeral(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _presence: &semio_plugin::PresenceView<'_, Self::Presence>,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
    ) -> (Vec<Self::PresenceMutation>, Vec<Self::TransientMutation>) {
        semio_s_plugin_norm_app_surface::viewer_ephemeral::<Self>(command, doc, transient)
    }

    fn reference_birth()->Option<fn()->Result<En1996Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(En1996Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De))
    })}

    /// 👁️ Structurally read-only: `ViewEmit` cannot carry an artifact or draft mutation, and the one row (`viewportAct`) emits nothing at all; its effect is the ephemeral view lane.
    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        _interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::render_norm_viewer::<Self>(body_key, doc, cfg, view_state, transient, interaction)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let request = semio_s_plugin_norm_compliance::LiveRequest::painting(view_state.window_id.as_deref());
        match body_key {
            viewport::BODY_VIEWPORT => viewport::render(doc.snapshot, &request, view_state.locale).map(semio_plugin::built_to_component_tree),
            diagrams::BODY_DIAGRAMS => diagrams::render(doc.snapshot, &request, &semio_plugin::TreeWindows::for_body(view_state, diagrams::BODY_DIAGRAMS), view_state.locale).map(semio_plugin::built_to_component_tree),
            key if StandardWindows::viewer("en1996").window_of_body(key, true) == Some(StandardWindow::Checks) => StandardWindows::render_viewer_checks(&semio_s_plugin_norm_app_surface::paint_report_of(semio_s_artifact_norm_en1996_inferences::live::responsive(doc.snapshot, semio_s_plugin_norm_app_surface::PAINT_BUDGET, &request), || semio_s_artifact_norm_en1996_inferences::live::progress(request.owner())), None, &semio_plugin::TreeWindows::for_body(view_state, key), view_state.locale, Some(crate::field_meta::en1996_field_meta)).map(semio_plugin::built_to_component_tree),
            _ => semio_s_plugin_norm_app_surface::render_unselected_signature::<Self>(body_key, doc.snapshot, view_state).unwrap_or_else(|| semio_plugin::built_text_to_component_tree(Label::data(format!("Unknown body: {body_key}")))),
        }
    }
}

/// 🖐️ A signature window of the viewer for the selected wall; `None` for any other body.
fn signature_window(body_key: &str, document: &En1996Snapshot, frame: &semio_s_plugin_norm_app_surface::NormViewerFrame, view_state: &semio_plugin::ViewModel) -> Option<semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode>> {
    let ctx = handcrafted::Ctx { document, report: &frame.report, selected: &frame.selection.entities, controller: None, meta_fn: Some(field_meta::en1996_field_meta), locale: view_state.locale, windows: &semio_plugin::TreeWindows::for_body(view_state, body_key) };
    handcrafted::render(handcrafted::role_of_body(true, body_key)?, body_key, &ctx)
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
pub fn create_en1996_viewer() -> semio_plugin::AppDefinition {
    let handcrafted_workspace = handcrafted::workspace(true);
    handcrafted_workspace.register(true);
    let builder = handcrafted_workspace.mode_definitions().into_iter().fold(Viewer::builder(EN1996_DIALECT), |builder, mode| builder.mode_def(mode));
    let builder = semio_s_plugin_norm_app_surface::blocks::window_definitions(handcrafted::VARIANT, true, &handcrafted::SIGNATURE).into_iter().fold(builder, |builder, window| builder.window_kind_def(window));
    let builder = handcrafted_workspace.named_layouts().into_iter().fold(builder, |builder, layout| builder.named_layout(layout));
    builder
        .document(["semio", "norm", "en1996"])
        .interaction(semio_s_plugin_norm_app_surface::viewer_interaction_definition("en1996"))
        .utility(semio_s_plugin_norm_app_surface::transform_utility_definition())
        .icon_id("check-circle")
        .default_mode_id(handcrafted_workspace.default_mode_id())
        .window_kind_def(viewport::definition())
        .window_kind_def(StandardWindows::viewer("en1996").definition(StandardWindow::Checks, true))
        .window_kind_def(diagrams::definition())
        .default_layout(handcrafted_workspace.default_layout())
        .action_with(
            semio_plugin::ActionDefinition::new_catalog("viewportAct", semio_ui_locale::LocalizedLabel::native("Viewport Action", "Viewport-Aktion"), semio_plugin::ActionKind::View).with_args(vec![
                semio_plugin::ActionArgDef::text("action", semio_ui_locale::LocalizedLabel::native("Action", "Aktion")),
                semio_plugin::ActionArgDef::text("text", semio_ui_locale::LocalizedLabel::native("Text", "Text")),
                semio_plugin::ActionArgDef::any("number", semio_ui_locale::LocalizedLabel::native("Number", "Zahl")),
            ]),
        )
        .action_interactive_job("viewportAct", semio_plugin::InteractiveJobClassification::Migrated)
        .action_describe("viewportAct", semio_ui_locale::LocalizedLabel::native("Changes only this client's model view; action picks: viewportStepCheck, viewportStepGoverning, viewportStepCombination or viewportStep (number 1 on, -1 back), viewportSeek, viewportZoom or viewportSetPlaybackSpeed (number), viewportSetActiveField, viewportSelectTrack, viewportSetCamera or viewportFrame (text), viewportTogglePlay, viewportResetView, viewportSetUnits (si, engineering). The document never changes.", "Ändert nur die Modellansicht dieses Clients; action wählt: viewportStepCheck, viewportStepGoverning, viewportStepCombination oder viewportStep (number 1 vor, -1 zurück), viewportSeek, viewportZoom oder viewportSetPlaybackSpeed (number), viewportSetActiveField, viewportSelectTrack, viewportSetCamera oder viewportFrame (text), viewportTogglePlay, viewportResetView, viewportSetUnits (si, engineering). Das Dokument bleibt unverändert."))
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🖐️handcrafted/🦀️.rs"]
mod handcrafted_tests;
//#endregion 🧪️Tests

//#region 🪢️Mounts
#[path = "../✏️editor/🏷️field-meta/🦀️.rs"]
pub mod field_meta;
#[path = "../🖐️handcrafted/🦀️.rs"]
pub mod handcrafted;
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "🎭️modes/🧱️walls/🦀️.rs"]
    pub mod walls;
    #[path = "🎭️modes/⬇️concentrated/🦀️.rs"]
    pub mod concentrated;
    #[path = "🎭️modes/🌬️lateral/🦀️.rs"]
    pub mod lateral;
    #[path = "🎭️modes/👁️view/🦀️.rs"]
    pub mod view;
}
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod lanes {
    semio_s_plugin_norm_app_surface::norm_viewer_lane_stores!(transient_extension = "norm.en1996.view.transient", owner = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🫧️lanes");
}
//#endregion 🪢️Mounts

#[cfg(test)]
mod declared_action_law {
    /// 🚧️ No declared action of this viewer leads nowhere.
    #[semio_framework_async_macros::async_test]
    async fn every_declared_action_has_a_handler() {
        semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::ViewerApp<super::En1996Viewer>>(super::create_en1996_viewer).await;
    }
}
