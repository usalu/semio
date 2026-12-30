//! 📇️ ISO 16757 play app — the `ArtifactApp` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the two surfaces
//! in `🪟️windows/*` and the handcrafted workspace of `../🖐️handcrafted`, panel trees in `📌️panels/*`, compliance compute in
//! the sibling command/panel/window nodes moved here too, and everything the fifteen norm apps share verbatim (config,
//! media ports, render primitives, manifest constructors) in `crate::document::app` / `crate::document::config`.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::NormHost;
use crate::commands::{export_ifc_catalogue, export_ifc_geometry, export_step_geometry, apply_remedy, insert_item, remove_item, selected_check, set_field, set_fields, preview_remedy, clear_preview, cancel_evaluation, evaluate_units, viewport_act, copy_entities, duplicate_entities, paste_entities, move_entity, delete_entities, export_inputs, export_report, request_import, import_file};
use crate::handcrafted::{Context as HandcraftedContext, Surface};
use crate::windows::standard::{standard, ChecksWindowConfigOwner};
use crate::windows::{diagrams, viewport};
use semio_s_plugin_norm_app_surface::StandardWindow;
use crate::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_plugin::app::InteractionView;
use semio_plugin::InteractiveJobClassification;
use semio_plugin::AppIo;
use semio_plugin::ArtifactEditor;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::DraftView;
use semio_plugin::Editor;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::Media;
use semio_plugin::MediaError;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::NoDraft;
use semio_plugin::NoDraftMutation;
// 🚧️ SDK GAP: `Dialect` is not in `semio_plugin`'s curated crate-root re-export list
// (only `ArtifactEditor`/`ArtifactViewer`/`Editor`/`Viewer`/`EditorApp`/`ViewerApp`/`ViewEmit` are,
// per ticket 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET W0-F gap 1) — only reachable through `app`.
use semio_plugin::app::Dialect;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
/// 🏷️ The scene entity kinds ISO 16757 projects: one interaction granularity each.
pub const ENTITY_KIND_SCENE_KINDS: &[semio_s_plugin_norm_structural_scene::EntityKind] = &[
    semio_s_plugin_norm_structural_scene::EntityKind::Group,
    semio_s_plugin_norm_structural_scene::EntityKind::Solid,
    semio_s_plugin_norm_structural_scene::EntityKind::Fastener,
];

/// 🏷️ This standard's display name — the app label, its artifact-kind name and the catalogue headline.
pub const LABEL: &str = "ISO 16757";
/// 🆔️ The playground/registry variant key — every body key, window id and schema is derived from it.
pub const VARIANT: &str = "iso16757";
/// 🆔️ Retained-command / UI action controller id.
pub const CONTROLLER_ID: &str = "s.norm-product-data.iso16757@1/*#editor";
pub const DOCUMENT_SCHEMA: &str = "semio.norm.iso16757/v1";
//#endregion 🔖️Constants

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `Iso16757PlayApp::Command` — the SOLE dispatch surface for this app's own behavior, covering every
    /// action `create_iso16757_app` declares. Row order IS the binary variant ordinal (appending is safe,
    /// reordering is a wire-format break) and each row's two literals are the camelCase manifest action
    /// id and the kebab `#[dsl(key)]` wire keyword respectively — both copied verbatim off the
    /// pre-migration enum, never derived from one another.
    pub enum Iso16757Command for Iso16757Snapshot, Iso16757Mutation, NoConfig, NoConfigMutation {
        "setSelectedCheckId" as "selected-check" => selected_check::SetSelectedCheckId,
        "setField" as "set-field" => set_field::SetField,
        "insertItem" as "insert-item" => insert_item::InsertItem,
        "removeItem" as "remove-item" => remove_item::RemoveItem,
        "applyRemedy" as "apply-remedy" => apply_remedy::ApplyRemedy,
        "setFields" as "set-fields" => set_fields::SetFields,
        "previewRemedy" as "preview-remedy" => preview_remedy::PreviewRemedy,
        "clearPreview" as "clear-preview" => clear_preview::ClearPreview,
        "cancelEvaluation" as "cancel-evaluation" => cancel_evaluation::CancelEvaluation,
        "evaluateUnits" as "evaluate-units" => evaluate_units::EvaluateUnits,
        "viewportAct" as "viewport-act" => viewport_act::ViewportAct,
        "copyEntities" as "copy-entities" => copy_entities::CopyEntities,
        "duplicateEntities" as "duplicate-entities" => duplicate_entities::DuplicateEntities,
        "pasteEntities" as "paste-entities" => paste_entities::PasteEntities,
        "moveEntity" as "move-entity" => move_entity::MoveEntity,
        "deleteEntities" as "delete-entities" => delete_entities::DeleteEntities,
        "exportIfcGeometry" as "export-ifc-geometry" => export_ifc_geometry::ExportIfcGeometry,
        "exportStepGeometry" as "export-step-geometry" => export_step_geometry::ExportStepGeometry,
        "exportIfcCatalogue" as "export-ifc-catalogue" => export_ifc_catalogue::ExportIfcCatalogue,
        "exportInputs" as "export-inputs" => export_inputs::ExportInputs,
        "exportReport" as "export-report" => export_report::ExportReport,
        "requestImport" as "request-import" => request_import::RequestImport,
        "importFile" as "import-file" => import_file::ImportFile,
    }
}
//#endregion 🔖️Commands

//#region 🔖️Iso16757PlayApp
#[derive(Default)]
pub struct Iso16757PlayApp;

impl ArtifactEditor for Iso16757PlayApp {
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_norm_iso16757_examples::demo::source(), semio_s_artifact_norm_iso16757_examples::broken::source(), semio_s_artifact_norm_iso16757_examples::ifc_box::source()]
    }
    type Snapshot = Iso16757Snapshot;
    type Mutation = Iso16757Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::lanes::NormLanePresence;
    type PresenceMutation = crate::lanes::NormLanePresenceMutation;
    type Transient = crate::lanes::NormLaneTransient;
    type TransientMutation = crate::lanes::NormLaneTransientMutation;

    type Command = Iso16757Command;

    fn interaction_topology(doc: &ArtifactView<'_, Iso16757Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        semio_s_plugin_norm_app_surface::live_interaction_topology::<Self>(doc.snapshot, standard().interaction_domain()).map(|topology| crate::handcrafted::projection::with_rows(topology, standard().interaction_domain(), doc.snapshot))
    }

    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        export_faults::notices()
    }

    const DIALECT: Dialect = semio_s_artifact_norm_iso16757_model::ISO16757_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = "semio.norm.iso16757/v1";

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        semio_s_plugin_norm_app_surface::norm_artifact_store_preparation::<Self>()
    }

    semio_s_plugin_norm_app_surface::norm_exact_store_ownership!(live);

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        Iso16757BoundedCommandJobFactory::register(registry)?;
        let controller = registry.controller_id().to_string();
        registry.register(ifc_geometry_route::IsoGeometryExportFactory::new(&controller))?;
        registry.register(step_work::StepGeometryExportFactory::new(&controller))?;
        registry.register(catalogue_download::CatalogueExportFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        if let Some(original) = request.as_ref() {
            if original.tool_id == step_work::TOOL_ID {
                return step_work::StepGeometryExportFactory::admit(request, output, cx);
            }
            if original.tool_id == catalogue_download::TOOL_ID {
                return catalogue_download::CatalogueExportFactory::admit(request, output, cx);
            }
            if original.tool_id == ifc_geometry_route::TOOL_ID {
                return ifc_geometry_route::IsoGeometryExportFactory::admit(request, output, cx);
            }
        }
        semio_s_plugin_norm_app_surface::build_norm_tool_job::<Self>(request, output, cx)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        type Owner = semio_plugin::EditorApp<Iso16757PlayApp>;
        let file = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        let mut proofs: Vec<_> = semio_s_plugin_norm_app_surface::NORM_EDITOR_TOOL_IDS.iter().map(|&id|
            semio_plugin::ArtifactBoundedFirstStepProof::new::<Owner>(file, CONTROLLER_ID, "Iso16757BoundedCommandJobFactory", id, DOCUMENT_SCHEMA, semio_s_plugin_norm_app_surface::norm_bounded_contract()).with_factory_type::<Owner, Iso16757BoundedCommandJobFactory>()
        ).collect();
        proofs.push(semio_plugin::ArtifactBoundedFirstStepProof::new::<Owner>(file, CONTROLLER_ID, "IsoGeometryExportFactory", ifc_geometry_route::TOOL_ID, DOCUMENT_SCHEMA, ifc_geometry_route::contract()).with_factory_type::<Owner, ifc_geometry_route::IsoGeometryExportFactory>());
        proofs.push(semio_plugin::ArtifactBoundedFirstStepProof::new::<Owner>(file, CONTROLLER_ID, "StepGeometryExportFactory", step_work::TOOL_ID, DOCUMENT_SCHEMA, step_work::contract()).with_factory_type::<Owner, step_work::StepGeometryExportFactory>());
        proofs.push(semio_plugin::ArtifactBoundedFirstStepProof::new::<Owner>(file, CONTROLLER_ID, "CatalogueExportFactory", catalogue_download::TOOL_ID, DOCUMENT_SCHEMA, catalogue_download::contract()).with_factory_type::<Owner, catalogue_download::CatalogueExportFactory>());
        proofs
    }

    /// 📎️ Norm application config and presence facets are both empty; Results windows register their own config.
    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_plugin_norm_app_surface::app_schema_descriptor())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<ChecksWindowConfigOwner>()
    }

    fn reference_birth()->Option<fn()->Result<Iso16757Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(Iso16757Snapshot::default())
    })}

    fn io() -> Option<AppIo> {
        Some(semio_s_plugin_norm_app_surface::norm_io(VARIANT, DOCUMENT_SCHEMA))
    }

    fn ephemeral(
        command: &Iso16757Command,
        doc: &ArtifactView<'_, Iso16757Snapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        presence: &semio_plugin::PresenceView<'_, Self::Presence>,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
    ) -> (Vec<Self::PresenceMutation>, Vec<Self::TransientMutation>) {
        semio_s_plugin_norm_app_surface::live_ephemeral::<Self>(command, doc, presence, transient)
    }

    fn command_id(command: &Iso16757Command) -> &'static str {
        command.command_id()
    }

    semio_s_plugin_norm_app_surface::norm_command_from_action!(Iso16757Command, live, semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_snapshot_json, action = "exportIfcGeometry" => geometry_export_action, action = "exportStepGeometry" => step_geometry_export_action, action = "exportIfcCatalogue" => catalogue_export_action);

    semio_s_plugin_norm_app_surface::norm_context_menu!();

    fn handle(
        command: &Iso16757Command,
        doc: &ArtifactView<'_, Iso16757Snapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Iso16757Mutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        semio_s_plugin_norm_app_surface::dispatch_norm_command::<Self>(command, doc, cfg, view_state)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Iso16757Snapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::contained_body(render_body(body_key, doc, cfg, view_state, &[], &semio_s_plugin_norm_app_surface::LaneFrame::default()), view_state.locale)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Iso16757Snapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::contained_body(render_body(body_key, doc, cfg, view_state, &interaction.selection(&semio_s_plugin_norm_app_surface::interaction_domain_id(VARIANT)).ids, &semio_s_plugin_norm_app_surface::LaneFrame::of(transient.snapshot, interaction, &semio_s_plugin_norm_app_surface::interaction_domain_id(VARIANT))), view_state.locale).map(Some).map_err(Into::into)
    }

    //#region 🔖️MediaPorts
    /// 🎞️ `"report:out"`/`"artifact:out"` — see `crate::app_surface::export_media`, which all fifteen apps
    /// share (overriding this method shadows the SDK default entirely, so `"artifact:out"` is
    /// re-implemented there rather than left unreachable).
    fn export_media(port: &str, doc: &ArtifactView<'_, Iso16757Snapshot>) -> Result<Media, MediaError> {
        semio_s_plugin_norm_app_surface::export_media::<Iso16757Family>(port, VARIANT, DOCUMENT_SCHEMA, doc.snapshot)
    }

    /// 🎞️ `"model:in"`/`"artifact:in"` — see `crate::app_surface::import_media`.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, Iso16757Snapshot>) -> Result<Emit<Iso16757Mutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        let _base = doc.snapshot.clone();
        semio_s_plugin_norm_app_surface::import_media(port, media)
    }
    //#endregion 🔖️MediaPorts
}
//#endregion 🔖️Iso16757PlayApp

//#region 🪄️LiveRender
pub(crate) use semio_s_artifact_norm_iso16757_draft_editor::keyed;

fn render_body(body_key: &str, doc: &ArtifactView<'_, Iso16757Snapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, picked: &[String], frame: &semio_s_plugin_norm_app_surface::LaneFrame) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let live = semio_s_plugin_norm_app_surface::LiveView::<Iso16757Family>::with_mounted_lanes(doc, view_state, semio_s_plugin_norm_results_config::current::<ChecksWindowConfigOwner>(cfg).selected_check_id.as_deref(), picked, &frame.transient);
    let host = &live.host;
    let selection = &live.selection;
    let selected = live.inspected_check();
    let focus = live.focus.clone();
    let worst = live.worst.as_deref();
    match body_key {
        viewport::BODY_VIEWPORT => viewport::render(host.document(), host.report(), selection, frame, view_state),
        diagrams::BODY_DIAGRAMS => diagrams::render(host.document(), host.report(), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, diagrams::BODY_DIAGRAMS), view_state.locale),
        key if Surface::Play.role_of(key).is_some() => {
            let role = Surface::Play.role_of(key).unwrap_or_default();
            let document = host.document();
            let tree = crate::handcrafted::render(role, &HandcraftedContext { surface: Surface::Play, document, report: host.report(), picked, locale: view_state.locale, windows: &semio_plugin::TreeWindows::for_body(view_state, key) })?;
            match role {
                crate::handcrafted::GEOMETRY => {
                    let tree = symbolic_draft::render(tree, document, picked, view_state.locale, semio_plugin::app::artifact_render_publication_revision(doc)?)?;
                    geometry_downloads::render(tree, document, picked, &semio_plugin::TreeWindows::for_body(view_state, key), view_state.locale)
                },
                crate::handcrafted::CLASSES => catalogue_download::render(tree, &semio_plugin::TreeWindows::for_body(view_state, key), view_state.locale),
                crate::handcrafted::SHEET => {
                    let tree = type5_evidence::render(tree, document, picked, view_state.locale, semio_plugin::app::artifact_render_publication_revision(doc)?)?;
                    selection_draft::render(tree, view_state.locale, semio_plugin::app::artifact_render_publication_revision(doc)?)
                },
                _ => Ok(tree),
            }
        },
        key if standard().window_of_body(key, false) == Some(StandardWindow::Checks) => live.render_checks(&semio_plugin::TreeWindows::for_body(view_state, key), view_state.locale, CONTROLLER_ID, standard().interaction_domain(), crate::field_meta::iso16757_field_meta),
        document_panel::BODY_ARTIFACT => document_panel::render(host, selection, view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BODY_ARTIFACT)),
        catalogue_panel::BODY_CATALOGUE => catalogue_panel::render(Iso16757PlayApp::examples(), view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, catalogue_panel::BODY_CATALOGUE), Some(semio_s_plugin_norm_app_surface::CatalogueAssessment { report: host.report(), settled: live.settled })),
        inspection_panel::BODY_INSPECTION => inspection_panel::render(host, selected.as_deref(), view_state.locale, Some(CONTROLLER_ID)),
        _ => semio_s_plugin_norm_app_surface::render_unknown_body(body_key, view_state.locale),
    }
    .map(semio_plugin::built_to_component_tree)
}
//#endregion 🪄️LiveRender

//#region 🫧️LiveEditor
fn live_entities(document: &Iso16757Snapshot, request: &semio_s_plugin_norm_compliance::LiveRequest) -> Vec<semio_s_plugin_norm_structural_scene::EntityRef> {
    viewport::scene_of(document, &<Iso16757Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(document, request)).entities.into_iter().map(|entity| entity.entity).collect()
}

fn live_handles(document: &Iso16757Snapshot, selection: &[semio_s_plugin_norm_structural_scene::EntityRef], _request: &semio_s_plugin_norm_compliance::LiveRequest) -> Vec<semio_s_plugin_norm_structural_scene::Handle> {
    viewport::handles_of(document, selection)
}

#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_exchange_acceptance!(Iso16757PlayApp, decode = semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_dsl);
semio_s_plugin_norm_app_surface::norm_live_editor!(Iso16757PlayApp, Iso16757Command, handles = live_handles, entities = live_entities, palette = viewport::insert_specs, resolve = semio_s_artifact_norm_iso16757_mutations::resolve_edit, scene = |d, r, _| viewport::scene_of(d, r), diagrams = |d, r| diagrams::all(d, r));
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_live_acceptance!(Iso16757PlayApp, entities = live_entities, layout = derived);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_editor_selection_law!(Iso16757PlayApp, variant = crate::handcrafted::VARIANT, render = render_body, cases = crate::selection_law_cases::selection_cases::cases);
//#endregion 🫧️LiveEditor

#[path = "📤️ifc-geometry-route/🦀️.rs"]
mod ifc_geometry_route;

/// 🎯️ Requires the schema-authored explicit geometry identifier.
fn geometry_export_id(args: Option<&semio_framework_value::DslValue>) -> Result<&str, Fault> {
    match args {
        Some(semio_framework_value::DslValue::Object(entries)) if entries.len() == 1 => args.and_then(|value| value.get("geometryId")).and_then(semio_framework_value::DslValue::as_str),
        _ => None,
    }.filter(|id| !id.is_empty() && id.chars().count() <= 256).ok_or_else(|| export_faults::ExportFault::GeometryId.fault())
}

fn geometry_export_action(args: Option<&semio_framework_value::DslValue>) -> Result<Iso16757Command, Fault> {
    Ok(Iso16757Command::ExportIfcGeometry(export_ifc_geometry::ExportIfcGeometry { geometry_id: geometry_export_id(args)?.to_owned() }))
}

fn step_geometry_export_action(args: Option<&semio_framework_value::DslValue>) -> Result<Iso16757Command, Fault> {
    Ok(Iso16757Command::ExportStepGeometry(export_step_geometry::ExportStepGeometry { geometry_id: geometry_export_id(args)?.to_owned() }))
}

fn catalogue_export_action(_: Option<&semio_framework_value::DslValue>) -> Result<Iso16757Command, Fault> {
    Ok(Iso16757Command::ExportIfcCatalogue(export_ifc_catalogue::ExportIfcCatalogue {}))
}

//#region 🧵️RetainedCommands
semio_s_plugin_norm_app_surface::norm_owned_tool_job_factory!(Iso16757BoundedCommandJobFactory, Iso16757PlayApp);

impl semio_s_plugin_norm_app_surface::NormRetainedEditor for Iso16757PlayApp {
    const INPUT_SCHEMA: &'static str = include_str!("../🧬️schema/📸️snapshot/🔣️.json");

    fn inspector_rules() -> &'static semio_s_plugin_norm_app_surface::NormEditRules { &semio_s_artifact_norm_iso16757_mutations::EDIT_RULES }

    fn inspector_field_meta() -> semio_s_plugin_norm_app_surface::NormFieldMetaFn { crate::field_meta::iso16757_field_meta }

    fn inspector_resolve(document: &Self::Snapshot, edit: &semio_s_plugin_norm_app_surface::NormEdit) -> Result<Vec<Self::Mutation>, String> {
        semio_s_artifact_norm_iso16757_mutations::resolve_edit(document, edit)
    }

    type Family = Iso16757Family;

    type ResultsWindowConfigOwner = ChecksWindowConfigOwner;

    const TOOL_IDS: &'static [&'static str] = semio_s_plugin_norm_app_surface::NORM_EDITOR_TOOL_IDS;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = semio_s_plugin_norm_app_surface::NORM_EDITOR_PUBLICATION_CONTRACTS;

    fn check_focus_effects(command: &Iso16757Command, document: &Iso16757Snapshot) -> Vec<semio_plugin::Effect> {
        match command {
            Iso16757Command::SetSelectedCheckId(payload) => semio_s_plugin_norm_app_surface::live_check_focus_effects::<Self>(document, payload.id.as_deref(), standard().interaction_domain()),
            _ => Vec::new(),
        }
    }

    fn view_focus_effects(command: &Self::Command, document: &Self::Snapshot, transient: &Self::Transient, interaction: &protocol::InteractionState) -> Vec<semio_plugin::Effect> {
        semio_s_plugin_norm_app_surface::live_view_focus_effects::<Self>(command, document, transient, interaction, standard().interaction_domain())
    }

    fn selected_check_window_mutation(command: &Iso16757Command) -> Option<semio_s_plugin_norm_results_config::NormResultsWindowConfigMutation> {
        match command {
            Iso16757Command::SetSelectedCheckId(payload) => Some(selected_check::window_mutation(payload)),
            _ => None,
        }
    }

    fn dispatch_retained(command: &Iso16757Command, doc: &ArtifactView<'_, Iso16757Snapshot>, cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Iso16757Mutation, NoConfigMutation, NoDraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }
}
//#endregion 🧵️RetainedCommands

//#region 🧩️ComplianceFamily
/// 🧩️ Headless `NormFamily` binding (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) —
/// relocated verbatim from the deleted `⚙️engine`. This is stateful/host-facing behaviour, so it
/// belongs to the app that edits the artifact, not the artifact's own `🧬️schema`.
pub struct Iso16757Family;

impl semio_s_plugin_norm_compliance::NormFamily for Iso16757Family {
    type Document = Iso16757Snapshot;
    type Mutation = Iso16757Mutation;

    fn family_id() -> semio_s_plugin_norm_compliance::NormFamilyId {
        semio_s_plugin_norm_compliance::NormFamilyId::Iso16757
    }

    fn evaluate(document: &Iso16757Snapshot) -> semio_s_plugin_norm_compliance::CheckReport {
        <Iso16757Family as semio_s_plugin_norm_compliance::IncrementalNormFamily>::evaluate_incrementally(document)
    }

    fn live_report(document: &Iso16757Snapshot, request: &semio_s_plugin_norm_compliance::LiveRequest) -> std::sync::Arc<semio_s_plugin_norm_compliance::CheckReport> {
        semio_s_artifact_norm_iso16757_inferences::live::report(document, request)
    }

    fn live_progress(owner: &str) -> semio_s_plugin_norm_compliance::incremental_evaluation::EvalProgress {
        semio_s_artifact_norm_iso16757_inferences::live::progress(owner)
    }

    fn live_responsive(document: &Iso16757Snapshot, budget: std::time::Duration, request: &semio_s_plugin_norm_compliance::LiveRequest) -> (std::sync::Arc<semio_s_plugin_norm_compliance::CheckReport>, bool) {
        semio_s_artifact_norm_iso16757_inferences::live::responsive(document, budget, request)
    }

    fn cancel_live(owner: &str) {
        semio_s_artifact_norm_iso16757_inferences::live::cancel(owner)
    }

    fn retire_live(owner: &str) {
        semio_s_artifact_norm_iso16757_inferences::live::retire(owner)
    }
}

semio_s_plugin_norm_compliance::norm_evaluation_family!(Iso16757Family, semio_s_artifact_norm_iso16757_inferences);

pub type Host = NormHost<Iso16757Family>;
//#endregion 🧩️ComplianceFamily

//#region 🔖️Manifest
pub fn create_iso16757_app() -> semio_plugin::AppDefinition {
    let workspace = crate::handcrafted::workspace();
    workspace.register(false);
    let builder = Editor::builder(semio_s_artifact_norm_iso16757_model::ISO16757_DIALECT);
    let builder = workspace.mode_definitions().into_iter().fold(builder, |builder, mode| builder.mode_def(mode));
    let builder = crate::handcrafted::window_definitions(Surface::Play).into_iter().fold(builder, |builder, window| builder.window_kind_def(window));
    let builder = workspace.named_layouts().into_iter().fold(builder, |builder, layout| builder.named_layout(layout));
    let builder = semio_s_plugin_norm_app_surface::norm_exchange_actions!(builder, Iso16757PlayApp);
    builder
            .document(["semio", "norm", VARIANT])
            .artifact_kind(semio_s_artifact_norm_iso16757_model::artifact_kind())
            .io(semio_s_plugin_norm_app_surface::norm_io(VARIANT, DOCUMENT_SCHEMA))
            .default_mode_id(workspace.default_mode_id())
            .interaction(semio_s_plugin_norm_app_surface::viewport_interaction_definition(VARIANT, LocalizedLabel::native("ISO 16757 model", "ISO-16757-Modell"), ENTITY_KIND_SCENE_KINDS))
            .utility(semio_s_plugin_norm_app_surface::transform_utility_definition())
            .window_kind_def(viewport::definition())
            .window_kind_def(diagrams::definition())
            .window_kind_def(standard().definition(StandardWindow::Checks, false))
            .default_layout(workspace.default_layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .command(semio_plugin::CommandDefinition::new_catalog("exportIfcGeometry", LocalizedLabel::native("Download IFC geometry", "IFC-Geometrie herunterladen"), "document", semio_plugin::ActionKind::View).with_args(vec![semio_plugin::ActionArgDef::text("geometryId", LocalizedLabel::native("Geometry", "Geometrie")).required()]))
            .action_interactive_job("exportIfcGeometry", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::new_catalog(step_work::TOOL_ID, LocalizedLabel::native("Download STEP geometry", "STEP-Geometrie herunterladen"), "document", semio_plugin::ActionKind::View).with_args(vec![semio_plugin::ActionArgDef::text("geometryId", LocalizedLabel::native("Geometry", "Geometrie")).required()]))
            .action_interactive_job(step_work::TOOL_ID, InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::new_catalog(catalogue_download::TOOL_ID, LocalizedLabel::native(catalogue_download::TITLE.0, catalogue_download::TITLE.1), "document", semio_plugin::ActionKind::View))
            .action_interactive_job(catalogue_download::TOOL_ID, InteractiveJobClassification::Migrated)
            .view_action("setSelectedCheckId", LocalizedLabel::native("Set Selected Check", "Ausgewählte Prüfung setzen"))
            .action_interactive_job("setSelectedCheckId", InteractiveJobClassification::Migrated)
            
            .command(
                semio_plugin::CommandDefinition::new_catalog("setField", LocalizedLabel::native("Set Field", "Feld setzen"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("path", LocalizedLabel::native("Path", "Pfad")).required(),
                        semio_plugin::ActionArgDef::any("value", LocalizedLabel::native("Value", "Wert")).required(),
                    ]),
            )
            .action_interactive_job("setField", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("insertItem", LocalizedLabel::native("Insert Item", "Eintrag einfügen"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("path", LocalizedLabel::native("Path", "Pfad")).required(),
                        semio_plugin::ActionArgDef::index("index", LocalizedLabel::native("Index", "Index")).required(),
                        semio_plugin::ActionArgDef::any("value", LocalizedLabel::native("Value", "Wert")),
                    ]),
            )
            .action_interactive_job("insertItem", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("removeItem", LocalizedLabel::native("Remove Item", "Eintrag entfernen"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("path", LocalizedLabel::native("Path", "Pfad")).required(),
                        semio_plugin::ActionArgDef::index("index", LocalizedLabel::native("Index", "Index")).required(),
                    ]),
            )
            .action_interactive_job("removeItem", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("applyRemedy", LocalizedLabel::native("Apply Remedy", "Abhilfe anwenden"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("checkId", LocalizedLabel::native("Check", "Nachweis")).required(),
                        semio_plugin::ActionArgDef::index("remedyIndex", LocalizedLabel::native("Remedy", "Abhilfe")).required(),
                    ]),
            )
            .action_interactive_job("applyRemedy", InteractiveJobClassification::Migrated)
            .action_with(
                semio_plugin::ActionDefinition::new_catalog("setFields", LocalizedLabel::native("Set Fields", "Felder setzen"), semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::any("writes", LocalizedLabel::native("Writes", "Schreibvorgänge")).required(),
                        semio_plugin::ActionArgDef::any("gesture", LocalizedLabel::native("Gesture", "Geste")),
                    ]),
            )
            .action_interactive_job("setFields", InteractiveJobClassification::Migrated)
            .action_with(
                semio_plugin::ActionDefinition::new_catalog("previewRemedy", LocalizedLabel::native("Preview Remedy", "Abhilfe vorschauen"), semio_plugin::ActionKind::View)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("checkId", LocalizedLabel::native("Check", "Nachweis")),
                        semio_plugin::ActionArgDef::index("remedyIndex", LocalizedLabel::native("Remedy", "Abhilfe")),
                        semio_plugin::ActionArgDef::index("optionIndex", LocalizedLabel::native("Option", "Variante")),
                        semio_plugin::ActionArgDef::any("insert", LocalizedLabel::native("Insert ghost", "Einfügevorschau")),
                    ]),
            )
            .action_interactive_job("previewRemedy", InteractiveJobClassification::Migrated)
            .action_with(semio_plugin::ActionDefinition::new("clearPreview", LocalizedLabel::native("Clear Preview", "Vorschau verwerfen"), semio_plugin::ActionKind::View, "close"))
            .action_interactive_job("clearPreview", InteractiveJobClassification::Migrated)
            .command(semio_plugin::CommandDefinition::new("cancelEvaluation", LocalizedLabel::native("Cancel Evaluation", "Auswertung abbrechen"), "document", "close", semio_plugin::ActionKind::View))
            .action_interactive_job("cancelEvaluation", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("evaluateUnits", LocalizedLabel::native("Evaluate Units", "Einheiten auswerten"), "document", semio_plugin::ActionKind::View)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text_list("units", LocalizedLabel::native("Units", "Einheiten")),
                        semio_plugin::ActionArgDef::text("reason", LocalizedLabel::native("Reason", "Anlass")),
                    ]),
            )
            .action_interactive_job("evaluateUnits", InteractiveJobClassification::Migrated)
            .action_with(
                semio_plugin::ActionDefinition::new_catalog("viewportAct", LocalizedLabel::native("Viewport Action", "Viewport-Aktion"), semio_plugin::ActionKind::View)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("action", LocalizedLabel::native("Action", "Aktion")),
                        semio_plugin::ActionArgDef::text("text", LocalizedLabel::native("Text", "Text")),
                        semio_plugin::ActionArgDef::any("number", LocalizedLabel::native("Number", "Zahl")),
                    ]),
            )
            .action_interactive_job("viewportAct", InteractiveJobClassification::Migrated)
            .action_with(
                semio_plugin::ActionDefinition::new_catalog("copyEntities", LocalizedLabel::native("Copy Entities", "Bauteile kopieren"), semio_plugin::ActionKind::View)
                    .with_args(vec![semio_plugin::ActionArgDef::text("collection", LocalizedLabel::native("Collection", "Sammlung")), semio_plugin::ActionArgDef::any("ids", LocalizedLabel::native("Ids", "Kennungen"))]),
            )
            .action_interactive_job("copyEntities", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("duplicateEntities", LocalizedLabel::native("Duplicate Entities", "Bauteile duplizieren"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![semio_plugin::ActionArgDef::text("collection", LocalizedLabel::native("Collection", "Sammlung")), semio_plugin::ActionArgDef::any("ids", LocalizedLabel::native("Ids", "Kennungen"))]),
            )
            .action_interactive_job("duplicateEntities", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("pasteEntities", LocalizedLabel::native("Paste Entities", "Bauteile einfügen"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![semio_plugin::ActionArgDef::any("clip", LocalizedLabel::native("Clip", "Zwischenablage")), semio_plugin::ActionArgDef::any("at", LocalizedLabel::native("Position", "Position"))]),
            )
            .action_interactive_job("pasteEntities", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("moveEntity", LocalizedLabel::native("Move Entity", "Bauteil verschieben"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("path", LocalizedLabel::native("Collection", "Sammlung")),
                        semio_plugin::ActionArgDef::text("id", LocalizedLabel::native("Id", "Kennung")),
                        semio_plugin::ActionArgDef::any("to", LocalizedLabel::native("Position", "Position")),
                        semio_plugin::ActionArgDef::text("over", LocalizedLabel::native("Dropped on", "Abgelegt auf")),
                        semio_plugin::ActionArgDef::any("step", LocalizedLabel::native("Step", "Schritt")),
                    ]),
            )
            .action_interactive_job("moveEntity", InteractiveJobClassification::Migrated)
            .command(
                semio_plugin::CommandDefinition::new_catalog("deleteEntities", LocalizedLabel::native("Delete Entities", "Bauteile löschen"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![semio_plugin::ActionArgDef::text("collection", LocalizedLabel::native("Collection", "Sammlung")), semio_plugin::ActionArgDef::any("ids", LocalizedLabel::native("Ids", "Kennungen"))]),
            )
            .action_interactive_job("deleteEntities", InteractiveJobClassification::Migrated)
            .action_describe("copyEntities", LocalizedLabel::native("Names the rows of the selection as a clip for the clipboard; the document is not changed.", "Benennt die Zeilen der Auswahl als Ausschnitt für die Zwischenablage; das Dokument ändert sich nicht."))
            .action_describe("duplicateEntities", LocalizedLabel::native("Duplicates the selected rows with fresh ids as one undoable edit.", "Dupliziert die ausgewählten Zeilen mit neuen Kennungen als eine rückgängig machbare Änderung."))
            .action_describe("pasteEntities", LocalizedLabel::native("Pastes a clip with fresh ids as one undoable edit.", "Fügt einen Ausschnitt mit neuen Kennungen als eine rückgängig machbare Änderung ein."))
            .action_describe("moveEntity", LocalizedLabel::native("Moves a row to a position, onto another row or one step up or down as one undoable edit.", "Verschiebt eine Zeile an eine Position, auf eine andere Zeile oder um einen Schritt nach oben oder unten als eine rückgängig machbare Änderung."))
            .action_describe("deleteEntities", LocalizedLabel::native("Deletes the selected rows as one undoable edit; nothing is deleted when one of them no longer exists.", "Löscht die ausgewählten Zeilen als eine rückgängig machbare Änderung; existiert eine davon nicht mehr, wird nichts gelöscht."))
                        .keybinding("mod+z", "undo")
            .keybinding("mod+shift+z", "redo")
            .keybinding("escape", "clearPreview")
            .action_describe("setSelectedCheckId", LocalizedLabel::native("Points the inspection panel at one computed check by its stable check id; only the view changes.", "Richtet das Inspektionspanel anhand seiner stabilen Nachweis-Kennung auf einen berechneten Nachweis aus; nur die Ansicht ändert sich."))
            .action_describe("setFields", LocalizedLabel::native("Writes several document fields as one undoable edit; a handle gesture only edits the document on release or Enter.", "Schreibt mehrere Dokumentfelder als eine rückgängig machbare Änderung; eine Griffgeste ändert das Dokument erst beim Loslassen oder mit Enter."))
            .action_describe("previewRemedy", LocalizedLabel::native("Shows what a remedy, or an inserted element at the cursor, would change as a ghost; the document is not changed.", "Zeigt als Vorschau, was eine Abhilfe oder ein am Cursor eingefügtes Element ändern würde; das Dokument ändert sich nicht."))
            .action_describe("clearPreview", LocalizedLabel::native("Discards the drag and ghost previews without a trace.", "Verwirft die Zieh- und Geistervorschau spurlos."))
            .action_describe("cancelEvaluation", LocalizedLabel::native("Cancels the evaluation in flight; the latest edit is evaluated next.", "Bricht die laufende Auswertung ab; als Nächstes wird die letzte Änderung ausgewertet."))
            .action_describe("evaluateUnits", LocalizedLabel::native("Re-runs the given check units, or all of them, now.", "Wertet die angegebenen Nachweiseinheiten oder alle sofort neu aus."))
            .action_describe("viewportAct", LocalizedLabel::native("Changes the viewport view only: colour field, parameter track, value, play or pause and speed; the document is not changed.", "Ändert nur die Viewport-Ansicht: Farbfeld, Parameterverlauf, Wert, Abspielen oder Anhalten und Geschwindigkeit; das Dokument ändert sich nicht."))
            .build_definition()
}
//#endregion 🔖️Manifest

//#region 🧪️UnitTests
//#endregion 🧪️UnitTests

//#region 🪢️TaxonomyMounts
#[path = "📚️examples/🎬️demo-session/🦀️.rs"]
pub mod demo_session;
#[cfg(test)]
#[path = "📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
mod example;
//#endregion 🪢️TaxonomyMounts

//#region 🪢️Mounts
pub use semio_s_artifact_norm_iso16757_field_meta as field_meta;
use semio_s_artifact_norm_iso16757_draft_editor::{selection_draft, symbolic_draft, type5_evidence};
#[path = "🧮️incremental/🦀️.rs"]
pub mod incremental;
#[path = "📐️static-box/🦀️.rs"]
mod static_box;
#[path = "📤️export-faults/🦀️.rs"]
mod export_faults;
#[path = "📤️catalogue-download/🦀️.rs"]
mod catalogue_download;
#[path = "📤️geometry-downloads/🦀️.rs"]
mod geometry_downloads;
pub use semio_s_artifact_norm_iso16757_ifc_transfer::{ifc_admission, ifc_output, ifc_source};
#[path = "📤️download-pages/🦀️.rs"]
mod download_pages;
#[path = "📤️step-session/🦀️.rs"]
mod step_session;
#[path = "📤️step-work/🦀️.rs"]
mod step_work;
#[path = "."]
pub mod commands {
    #[path = "🎮️commands/📤️export-ifc-geometry/🦀️.rs"]
    pub mod export_ifc_geometry;
    #[path = "🎮️commands/📤️export-ifc-catalogue/🦀️.rs"]
    pub mod export_ifc_catalogue;
    #[path = "🎮️commands/📤️export-step-geometry/🦀️.rs"]
    pub mod export_step_geometry;
    #[path = "🎮️commands/🩹apply-remedy/🦀️.rs"]
    pub mod apply_remedy;
    #[path = "🎮️commands/➕insert-item/🦀️.rs"]
    pub mod insert_item;
    #[path = "🎮️commands/➖remove-item/🦀️.rs"]
    pub mod remove_item;
    #[path = "🎮️commands/☑️selected-check/🦀️.rs"]
    pub mod selected_check;
    #[path = "🎮️commands/✏️set-field/🦀️.rs"]
    pub mod set_field;
    semio_s_plugin_norm_app_surface::norm_live_commands!(crate::Iso16757PlayApp);
}
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🧰️standard/🦀️.rs"]
    pub mod standard;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
}
pub use semio_s_artifact_norm_iso16757_handcrafted as handcrafted;
#[cfg(test)]
#[path = "."]
mod selection_law_cases {
    use crate::handcrafted::CLASSES;
    #[path = "../🖐️handcrafted/🧪️tests/🖱️selection-cases/🦀️.rs"]
    pub mod selection_cases;
}
#[path = "."]
pub mod panels {
    #[path = "📌️panels/📚️catalogue/🦀️.rs"]
    pub mod catalogue;
    #[path = "📌️panels/🗿️artifact/🦀️.rs"]
    pub mod document;
    #[path = "📌️panels/🔍️inspection/🦀️.rs"]
    pub mod inspection;
}
#[path = "."]
pub mod lanes {
    semio_s_plugin_norm_app_surface::norm_lane_stores!(presence_extension = "norm.iso16757.live.presence", transient_extension = "norm.iso16757.live.transient", owner = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️lanes");
}
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
//#endregion 🪢️Mounts

#[cfg(test)]
#[path = "🧪️tests/🔑️sibling-keys/🦀️.rs"]
mod sibling_keys;

#[cfg(test)]
#[path = "🧪️tests/🧩️nested/🦀️.rs"]
mod nested_business_tests;

#[cfg(test)]
#[path = "📤️ifc-geometry-route/🧪️tests/🦀️.rs"]
mod ifc_geometry_route_tests;
