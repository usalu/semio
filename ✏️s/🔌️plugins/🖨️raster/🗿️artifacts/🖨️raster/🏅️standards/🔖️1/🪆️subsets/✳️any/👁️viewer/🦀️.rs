//! 👁️ Raster viewer — the read-only counterpart of `✏️editor` for this subset (ticket
//! 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §2.2). `RasterViewer` implements
//! `ArtifactViewer`, never `ArtifactEditor`/`ArtifactApp` — `ViewerApp<RasterViewer>` (framework SDK) is
//! the sole runtime adapter, so this file can never structurally emit an artifact or draft mutation.
//! MUST NOT import anything from the sibling editor module (`policyViewerPurityBreaches`).

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use crate::modes::view;
use crate::modes::view::windows::{composite, navigator};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{RASTER_DIALECT, RASTER_DOCUMENT_SCHEMA};
use semio_plugin::ArtifactView;
use semio_plugin::ArtifactViewer;
use semio_plugin::ConfigView;
use {semio_framework_artifact_reference::Dialect};
use semio_plugin::Fault;
use semio_ui_locale::Label;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoPresence;
use semio_plugin::NoPresenceMutation;
use semio_plugin::NoTransient;
use semio_plugin::NoTransientMutation;
use semio_plugin::ViewEmit;
use semio_plugin::Viewer;
use semio_framework_2d_compute::EngineHandles;

//#endregion 🔖️Command

//#region 🔖️Viewer
#[derive(Default, Clone, Copy)]
pub struct RasterViewer;

impl ArtifactViewer for RasterViewer {
    type Snapshot = RasterSnapshot;
    type Mutation = semio_s_artifact_raster_raster_mutations::RasterMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Presence = NoPresence;
    type PresenceMutation = NoPresenceMutation;
    type Transient = NoTransient;
    type TransientMutation = NoTransientMutation;
    type Command = RasterViewCommand;

    const DIALECT: Dialect = RASTER_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = RASTER_DOCUMENT_SCHEMA;

    /// 📢️ The localized notices of the raster refusals (design §20.12).
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        semio_s_artifact_raster_raster_fault_notices::raster_refusal_fault_notices()
    }

    /// 🧬️ The loaded-parent child projection, read off the snapshot's own derived composition fields.
    /// Without it every live envelope load faults with `viewer did not declare a loaded-parent child
    /// projection` before the decoded document can replace the store. `assets` declares no child slot
    /// (see `🧬️schema/📸️snapshot`), so the projection is honestly empty.
    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_framework_composition_admission::ChildRestoreProjection::from_snapshot(snapshot).map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("raster.child-projection"), error.to_string()))
    }

    /// 🔐️ The artifact's own document-store owner catalogue, identical to the sibling editor's: a viewer holds the same
    /// snapshot and must retire its owned values the same way, never through the framework's generic bounded owners.
    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_s_artifact_raster_raster_host::raster_document_store_owners_source_demands()
    }

    fn build_document_store_owners(
        grant: semio_framework_value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_s_artifact_raster_raster_host::raster_document_store_owners_admission(grant))
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        navigation::jobs::proofs()
    }

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::ViewerApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(navigation::jobs::Factory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::ViewerApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction: &mut semio_plugin::__job::OriginalConstructionAdmission, cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "viewer navigation request is absent"))?;
        if !navigation::jobs::IDS.contains(&original.tool_id.as_str()) { return Ok(false); }
        if original.command.command_id() != original.tool_id { return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "viewer navigation command does not match its tool").into()); }
        let tool = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, RasterViewCommand::command_id, navigation::jobs::RAW_BYTES, navigation::jobs::WORK_ITEMS, false, |_| semio_plugin::retained_command::BoundedArtifactCommandWork::new(tool, navigation::jobs::reduce, navigation::jobs::extent))
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        navigation::register(registry)
    }

    /// 📄️ Boots on the constant empty shell `empty_raster_snapshot()`, like the editor: the store's
    /// construction derive-`Clone`s and `encode_pack`s the initial snapshot, and raster admits only
    /// the empty shell to both — see `RasterPlayApp::initial_snapshot`. A viewer instance receives its
    /// document through the archive/pack load path (raster's own paged clone authority).
    fn reference_birth()->Option<fn()->Result<RasterSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot())
    })}

    fn command_id(command: &Self::Command) -> &'static str { command.command_id() }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<Self::Command>> {
        static PROVIDER: semio_plugin::OriginalActionCommandBridge<RasterViewCommand> = semio_plugin::OriginalActionCommandBridge(<RasterViewer as ArtifactViewer>::command_from_action, |_| semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM);
        Some(&PROVIDER)
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        use semio_framework_value::FromValue;
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let mut value = args.take().unwrap_or_else(|| semio_framework_value::DslValue::Object(Vec::new()));
        if let semio_framework_value::DslValue::Object(entries) = &mut value {
            entries.retain(|(key, _)| key != "windowId" && key != "surfaceId");
            if action == "setCameraZoom" {
                for (key, value) in entries {
                    if key == "value" { *key = "zoom".into(); }
                    if key == "zoom" {
                        if let semio_framework_value::DslValue::String(text) = value {
                            let zoom = text.parse::<f64>().ok().filter(|zoom| zoom.is_finite()).ok_or_else(|| Fault::from("raster-view-zoom-invalid"))?;
                            *value = semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(zoom));
                        }
                    }
                }
            }
        }
        match action {
            "setCamera" => ViewerCamera::from_value(value).map(RasterViewCommand::Camera),
            "setCameraZoom" => ViewerZoom::from_value(value).map(RasterViewCommand::Zoom),
            "setCompositeViewport" => ViewerViewport::from_value(value).map(RasterViewCommand::Viewport),
            "recenterComposite" => ViewerRecenter::from_value(value).map(RasterViewCommand::Recenter),
            _ => return Err(Fault::from("raster-view-action-unknown")),
        }.map_err(|error| Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("raster-view-action-invalid"), error.to_string()))
    }

    fn retained_typed_window_config_target<'a>(_verb: &str, command: &'a Self::Command, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        if matches!(command, RasterViewCommand::Noop) { return Ok(None); }
        let view = view.ok_or_else(|| Fault::from("raster-view-window-required"))?;
        let origin = view.window_id.as_deref().and_then(|id| view.window_instances.iter().find(|window| window.id == id)).ok_or_else(|| Fault::from("raster-view-window-stale"))?;
        if let RasterViewCommand::Recenter(payload) = command {
            if origin.window_kind_id != navigator::RASTER_VIEW_WINDOW_NAVIGATOR { return Err(Fault::from("raster-view-navigator-required")); }
            if !view.window_instances.iter().any(|window| window.id == payload.target_window_id && window.window_kind_id == composite::RASTER_VIEW_WINDOW_COMPOSITE) { return Err(Fault::from("raster-view-window-stale")); }
            return Ok(Some((payload.target_window_id.as_str(), composite::RASTER_VIEW_WINDOW_COMPOSITE)));
        }
        let kind = match origin.window_kind_id.as_str() {
            composite::RASTER_VIEW_WINDOW_COMPOSITE => composite::RASTER_VIEW_WINDOW_COMPOSITE,
            navigator::RASTER_VIEW_WINDOW_NAVIGATOR if !matches!(command, RasterViewCommand::Viewport(_)) => navigator::RASTER_VIEW_WINDOW_NAVIGATOR,
            _ => return Err(Fault::from("raster-view-window-kind-required")),
        };
        Ok(Some((&origin.id, kind)))
    }

    fn window_measures(_doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view: &semio_plugin::ViewModel) -> std::collections::HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let Some(id) = view.window_id.as_ref() else { return Default::default() };
        let Some(window) = navigation::current(cfg) else { return Default::default() };
        if view.active_window_kind_id.as_deref() == Some(navigator::RASTER_VIEW_WINDOW_NAVIGATOR) && !window.camera_initialized { return Default::default(); }
        let measure = semio_plugin::WindowMeasure::Slider {
            id: "raster-view-window-zoom".into(), label: Some("Zoom".into()), value: window.viewport.zoom,
            min: 0.05, max: 32.0, step: Some(0.05), ready: None, loading: None, waiting: None, disabled: None,
            on_change: semio_plugin::ActionDescriptor { controller_id: "s.raster.raster@1/*#viewer".into(), action: "setCameraZoom".into(), args: None },
        };
        std::collections::HashMap::from([(id.clone(), vec![measure])])
    }

    fn linked_render_window<'a>(body_key: &str, view: &'a semio_plugin::ViewModel) -> Option<&'a str> {
        (body_key == navigator::RASTER_VIEW_BODY_NAVIGATOR).then(|| navigation::linked_image(view)).flatten()
    }

    /// 👁️ Navigation publishes only through retained window configuration jobs.
    fn handle(
        _command: &Self::Command,
        _doc: &ArtifactView<'_, Self::Snapshot>,
        _cfg: &ConfigView<'_, Self::Config>,
        _interaction: &semio_plugin::app::InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _engines: &EngineHandles,
    ) -> Result<ViewEmit<Self::ConfigMutation>, Fault> {
        Ok(ViewEmit::default())
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Self::Snapshot>, cfg: &ConfigView<'_, Self::Config>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let navigator = match body_key {
            composite::RASTER_VIEW_BODY_COMPOSITE => false,
            navigator::RASTER_VIEW_BODY_NAVIGATOR => true,
            _ => return semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map(semio_plugin::built_to_component_tree).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "raster viewer unknown-body label admission failed")),
        };
        let scene = navigation::scene(doc.snapshot, navigation::current(cfg), doc.linked_window_config(), navigator, view_state.active_utility_id.as_deref().unwrap_or(""));
        let name = if navigator { semio_plugin::surface_name(view_state.locale, "Raster navigator", "Rasternavigator") } else { semio_plugin::surface_name(view_state.locale, "Raster image", "Rasterbild") };
        let requests = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
        semio_s_artifact_raster_raster_io::publish_raster_scene(body_key, scene, doc.snapshot, name, semio_s_artifact_raster_raster_fault_notices::raster_surface_too_large(view_state.locale), requests.as_ref()).map(semio_plugin::built_to_component_tree)
    }
}
//#endregion 🔖️Viewer

//#endregion 🔖️Manifest

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

//#region 🪢️TaxonomyMounts
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod modes {
    #[path = "🎭️modes/👁️view/🦀️.rs"]
    pub mod view;
}
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
//#endregion 🪢️TaxonomyMounts

#[path = "🧱️command-and-manifest/🦀️.rs"]
mod command_and_manifest;
pub use command_and_manifest::*;

#[path = "🧭️navigation/🦀️.rs"]
mod navigation;
