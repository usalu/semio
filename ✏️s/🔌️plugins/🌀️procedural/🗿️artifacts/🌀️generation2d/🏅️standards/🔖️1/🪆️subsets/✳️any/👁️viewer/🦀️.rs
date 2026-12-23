//! 👁️ Generation2d viewer — the read-only counterpart of the editor surface for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `Generation2dViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<Generation2dViewer>` (framework
//! SDK) is the sole runtime adapter, so this file can never structurally emit an artifact or draft
//! mutation. MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use crate::modes::view;
use crate::modes::view::windows::preview;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_model::GENERATION2D_DIALECT;
use semio_s_artifact_procedural_2d_model::GENERATION_2D_SCHEMA;
use semio_s_artifact_procedural_2d_preview_eval as preview_eval;
use preview_eval::PreviewEvalInstanceOwner;
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::{Label, LocalizedLabel};
use semio_framework_value::DslValue;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

#[path = "🌐️flow-eval/🦀️.rs"]
mod flow_eval;
pub use flow_eval::Generation2dViewCommand;

fn take_text(args: &mut DslValue, key: &str) -> Option<String> {
    let DslValue::Object(fields) = args else { return None };
    let (_, value) = fields.iter_mut().find(|(name, _)| name == key)?;
    if matches!(value, DslValue::String(_)) {
        let DslValue::String(text) = std::mem::replace(value, DslValue::Null) else { unreachable!() };
        Some(text)
    } else {
        None
    }
}

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct Generation2dViewer;

impl ArtifactViewer for Generation2dViewer {
    /// 📣️ The localized notices of the viewer's refusal codes (design §20.12): the document-level ones.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&'static str, semio_ui_locale::LocalizedLabel)>> = std::sync::LazyLock::new(|| semio_s_artifact_procedural_2d_preview_eval::preview_eval_fault_notices().iter().chain(semio_s_artifact_procedural_2d_model::generation2d_document_fault_notices()).cloned().collect());
        NOTICES.as_slice()
    }

    /// 🧩️ The loaded-parent child projection every archive load and maintenance swap asks for before a
    /// decoded document may replace the store. `Generation2dSnapshot` declares no child slot, so the
    /// projection is honestly empty; without it every replacement faulted with `viewer did not declare
    /// a loaded-parent child projection`.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(semio_s_artifact_procedural_2d_model::GENERATION2D_CHILD_PROJECTION), error.to_string()))
    }

    type Snapshot = Generation2dSnapshot;
    type Mutation = semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = Generation2dViewCommand;

    const DIALECT: Dialect = GENERATION2D_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = GENERATION_2D_SCHEMA;

    fn reference_birth()->Option<fn()->Result<Generation2dSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_procedural_2d_io_text::snapshot::default_snapshot())
    })}

    fn command_from_action(action: &str, args: &mut Option<DslValue>, fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        let args = args.get_or_insert(DslValue::Null);
        if action == "flowEvalResolve" {
            return Ok(Self::Command::FlowEvalResolve(preview_eval::FlowEvalResolve::from_original_reply(args, fault)));
        }
        if let Some(fault) = fault.take() {
            return Err(fault);
        }
        match action {
            "flowEvalTick" => {
                if args.get("windowKindId").and_then(DslValue::as_str) != Some(preview::WINDOW_KIND_ID)
                    || !args.get("windowId").and_then(DslValue::as_str).is_some_and(|id| !id.is_empty())
                {
                    return Err(Fault::from("generation2d-viewer.preview-address-required"));
                }
                Ok(Self::Command::FlowEvalTick(preview_eval::FlowEvalTick {
                    window_id: take_text(args, "windowId").unwrap_or_default(),
                    window_kind_id: take_text(args, "windowKindId").unwrap_or_default(),
                }))
            }
            "setContributions" => {
                let page = args.get("page").and_then(DslValue::as_u64).unwrap_or_default();
                let page_count = args.get("pageCount").and_then(DslValue::as_u64).unwrap_or(1);
                let json = take_text(args, "json").ok_or_else(|| Fault::from("generation2d-viewer.contributions-page-required"))?;
                Ok(Self::Command::SetContributions(flow_eval::contribution_impl::SetContributions { json, page, page_count }))
            }
            _ => Err(Fault::from("generation2d-viewer.command-unsupported")),
        }
    }

    fn handle(
        command: &Self::Command,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        command.dispatch(doc, cfg)
    }

    fn build_instance_operation_owner() -> Box<dyn semio_plugin::ArtifactInstanceOperationOwner> {
        Box::new(PreviewEvalInstanceOwner::new())
    }

    fn pending_effects(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        doc: &semio_plugin::ArtifactPendingView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        view: Option<&semio_plugin::ViewModel>,
    ) -> Vec<semio_plugin::Effect> {
        flow_eval::pending_effects(owner, doc, view)
    }

    fn build_tool_run_job(request: semio_plugin::ToolRunJobRequest<'_, semio_plugin::ViewerApp<Self>>) -> Result<Option<semio_plugin::ToolRunJob>, Fault> {
        flow_eval::build_tool_run_job(request)
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(flow_eval::factory::ViewerFlowJobFactory::new(&controller))?;
        registry.register(flow_eval::factory::ViewerContributionJobFactory::new(&controller))
    }

    fn build_tool_job(
        request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::ViewerApp<Self>>>,
        output: &mut Option<semio_plugin::ErasedToolJob>,
        _construction: &mut semio_plugin::__job::OriginalConstructionAdmission,
        cx: &mut semio_plugin::StepContext<'_>,
    ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        flow_eval::factory::build_tool_job(request, output, cx)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        flow_eval::factory::bounded_first_step_tool_proofs()
    }

    fn render(body_key: &str, _doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let node = match body_key {
            preview::BODY_KEY => preview::render_evaluation(None, view_state.locale),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.unknown-body", "fixed UI unknown-body admission failed")),
        }?;
        Ok(semio_plugin::built_to_component_tree(node))
    }

    fn render_with_request_context(
        owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Self::Snapshot>,
        cfg: &ConfigView<'_, Self::Config>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, Self::Transient>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        if body_key != preview::BODY_KEY {
            return Self::render(body_key, doc, cfg, view_state).map(Some).map_err(Into::into);
        }
        let rendered = owner.inspect_original::<PreviewEvalInstanceOwner, _>(|held| {
            preview::render_evaluation(held.document_evaluation(), view_state.locale).map(semio_plugin::built_to_component_tree)
        }).map_err(|error| semio_plugin::PluginAssemblyError::new("generation2d-viewer.preview-owner", error.message))?;
        rendered.transpose().map_err(Into::into)
    }
}
//#endregion 🔖️Viewer

//#region 🔖️Manifest
/// 🪪️ Declares host-only commands that must go through the migrated retained route.
fn evaluation_command(id: &str, label: LocalizedLabel, lane: &str, args: &[&str]) -> semio_plugin::CommandDefinition {
    let mut definition = semio_plugin::CommandDefinition::bounded_catalog(id, label, lane, semio_plugin::ActionKind::View)
        .with_args(args.iter().map(|name| semio_plugin::ActionArgDef::text(*name, LocalizedLabel::native(*name, *name))).collect::<Vec<_>>());
    definition.in_palette = false;
    definition.semantics.execution.interactive_job = semio_plugin::InteractiveJobClassification::Migrated;
    definition
}

pub fn create_generation2d_viewer() -> semio_plugin::AppDefinition {
    Viewer::builder(GENERATION2D_DIALECT)
        .document(["semio", "procedural", "2d"])
        .icon_id("generation2d")
        .mode_def(view::definition())
        .default_mode_id(view::GENERATION2D_VIEW_MODE_VIEW)
        .window_kind_def(preview::definition())
        .default_layout(view::layout())
        .tool(preview_eval::preview_eval_tool_definition())
        .command(evaluation_command("setContributions", LocalizedLabel::native("Set Contributions", "Beiträge festlegen"), "host", &["json", "page", "pageCount"]))
        .command(evaluation_command("flowEvalTick", LocalizedLabel::native("Evaluate Flow Tick", "Flow-Auswertungsschritt"), "runtime", &["windowId", "windowKindId"]))
        .command(evaluation_command("flowEvalResolve", LocalizedLabel::native("Resolve Flow Evaluation", "Flow-Auswertung auflösen"), "runtime", &["windowId", "windowKindId", "nodeHash", "output"]))
        .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "."]
    pub mod view {
        #[path = "🎭️modes/👁️view/🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "."]
        pub mod windows {
            #[path = "🎭️modes/👁️view/🪟️windows/👁️preview/🦀️.rs"]
            pub mod preview;
        }
    }
}
