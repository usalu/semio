//! 🧲️ DIN V 18599 play app — the `ArtifactApp` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `🎮️commands/*`, the two surfaces
//! in `🪟️windows/*`, panel trees in `📌️panels/*`, compliance compute in
//! the sibling command/panel/window nodes moved here too, and everything the fifteen norm apps share verbatim (config,
//! media ports, render primitives, manifest constructors) in `crate::document::app` / `crate::document::config`.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use semio_s_plugin_norm_compliance::NormHost;
use crate::commands::{apply_remedy, insert_item, remove_item, selected_check, set_field, set_fields, preview_remedy, clear_preview, cancel_evaluation, evaluate_units, viewport_act, copy_entities, duplicate_entities, paste_entities, move_entity, delete_entities, export_inputs, export_report, request_import, import_file};
use crate::windows::standard::{standard, ChecksWindowConfigOwner};
use crate::windows::{diagrams, viewport};
use semio_s_plugin_norm_app_surface::{StandardWindow, StandardWindows};
use crate::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use semio_s_artifact_norm_din18599_mutations::Din18599Mutation;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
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
use semio_plugin::app::Dialect;
use semio_framework_2d_compute::EngineHandles;

//#region 🔖️Constants
/// 🏷️ This standard's display name — the app label, its artifact-kind name and the catalogue headline.
pub const LABEL: &str = "DIN V 18599";
/// 🆔️ The playground/registry variant key — every body key, window id and schema is derived from it.
pub const VARIANT: &str = "din18599";
/// 🆔️ Retained-command / UI action controller id.
pub const CONTROLLER_ID: &str = "s.norm-energy.din18599@1/*#editor";
pub const DOCUMENT_SCHEMA: &str = "semio.norm.din18599/v1";
/// 🏷️ The scene entity kinds DIN V 18599 projects: one interaction granularity each.
pub const ENTITY_KIND_SCENE_KINDS: &[semio_s_plugin_norm_structural_scene::EntityKind] = &[semio_s_plugin_norm_structural_scene::EntityKind::Solid];
//#endregion 🔖️Constants

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `Din18599PlayApp::Command` — the SOLE dispatch surface for this app's own behavior, covering every
    /// action `create_din18599_app` declares. Row order IS the binary variant ordinal (appending is safe,
    /// reordering is a wire-format break) and each row's two literals are the camelCase manifest action
    /// id and the kebab `#[dsl(key)]` wire keyword respectively — both written out explicitly,
    /// never derived from one another.
    pub enum Din18599Command for Din18599Snapshot, Din18599Mutation, NoConfig, NoConfigMutation {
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
        "exportInputs" as "export-inputs" => export_inputs::ExportInputs,
        "exportReport" as "export-report" => export_report::ExportReport,
        "requestImport" as "request-import" => request_import::RequestImport,
        "importFile" as "import-file" => import_file::ImportFile,
    }
}
//#endregion 🔖️Commands

//#region 🔖️Din18599PlayApp
#[derive(Default)]
pub struct Din18599PlayApp;

impl ArtifactEditor for Din18599PlayApp {
    /// 📢️ Localized notices of the refusal and warning codes this norm app raises.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        semio_s_plugin_norm_app_surface::norm_fault_notices()
    }
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_norm_din18599_examples::demo::source(), semio_s_artifact_norm_din18599_examples::compliant_detached::source(), semio_s_artifact_norm_din18599_examples::noncompliant_detached::source(), semio_s_artifact_norm_din18599_examples::compliant_two_zone::source(), semio_s_artifact_norm_din18599_examples::cooled_office::source()]
    }
    type Members = semio_s_artifact_norm_din18599_model::Din18599Members;
    type Snapshot = Din18599Snapshot;
    type Mutation = Din18599Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::lanes::NormLanePresence;
    type PresenceMutation = crate::lanes::NormLanePresenceMutation;
    type Transient = crate::lanes::NormLaneTransient;
    type TransientMutation = crate::lanes::NormLaneTransientMutation;

    type Command = Din18599Command;


    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_norm_din18599_model::din18599_child_restore_projection(snapshot)
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>, semio_framework_value::ValueError> {
        Ok(semio_s_artifact_norm_din18599_model::genesis_din18599_child_pack(snapshot, slot, child_id))
    }

    fn interaction_topology(doc: &ArtifactView<'_, Din18599Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        semio_s_plugin_norm_app_surface::live_interaction_topology::<Self>(doc.snapshot, standard().interaction_domain())
    }

    const DIALECT: Dialect = semio_s_artifact_norm_din18599_model::DIN18599_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = "semio.norm.din18599/v1";

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        semio_s_plugin_norm_app_surface::norm_artifact_store_preparation::<Self>()
    }

    semio_s_plugin_norm_app_surface::norm_exact_store_ownership!(live);

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        Din18599BoundedCommandJobFactory::register(registry)
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_s_plugin_norm_app_surface::build_norm_tool_job::<Self>(request, output, cx)
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<Din18599PlayApp>,
        owner_file: "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.norm-energy.din18599@1/*#editor",
        artifact_schema: "semio.norm.din18599/v1",
        factory: "Din18599BoundedCommandJobFactory",
        factory_type: Din18599BoundedCommandJobFactory,
        contract: semio_s_plugin_norm_app_surface::norm_bounded_contract(),
        tools: ["setSelectedCheckId", "setField", "insertItem", "removeItem", "applyRemedy", "setFields", "previewRemedy", "clearPreview", "cancelEvaluation", "evaluateUnits", "viewportAct", "copyEntities", "duplicateEntities", "pasteEntities", "moveEntity", "deleteEntities", "exportInputs", "exportReport", "requestImport", "importFile"]
    }

    /// 📎️ Norm application config and presence facets are both empty; Results windows register their own config.
    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_plugin_norm_app_surface::app_schema_descriptor())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<ChecksWindowConfigOwner>()
    }

    fn reference_birth()->Option<fn()->Result<Din18599Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(Din18599Snapshot::default())
    })}

    fn io() -> Option<AppIo> {
        Some(semio_s_plugin_norm_app_surface::norm_io(VARIANT, DOCUMENT_SCHEMA))
    }

    fn ephemeral(
        command: &Din18599Command,
        doc: &ArtifactView<'_, Din18599Snapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        presence: &semio_plugin::PresenceView<'_, Self::Presence>,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
    ) -> (Vec<Self::PresenceMutation>, Vec<Self::TransientMutation>) {
        semio_s_plugin_norm_app_surface::live_ephemeral::<Self>(command, doc, presence, transient)
    }

    fn command_id(command: &Din18599Command) -> &'static str {
        command.command_id()
    }

    semio_s_plugin_norm_app_surface::norm_command_from_action!(Din18599Command, live, semio_s_artifact_norm_din18599_io::text::snapshot::decode_din18599_snapshot_json);
    semio_s_plugin_norm_app_surface::norm_context_menu!();

    fn handle(
        command: &Din18599Command,
        doc: &ArtifactView<'_, Din18599Snapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<Din18599Mutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        semio_s_plugin_norm_app_surface::dispatch_norm_command::<Self>(command, doc, cfg, view_state)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, Din18599Snapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::contained_body(render_body(body_key, doc, cfg, view_state, &[], &semio_s_plugin_norm_app_surface::LaneFrame::default()), view_state.locale)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, Din18599Snapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::contained_body(render_body(body_key, doc, cfg, view_state, &interaction.selection(&semio_s_plugin_norm_app_surface::interaction_domain_id(VARIANT)).ids, &semio_s_plugin_norm_app_surface::LaneFrame::of(transient.snapshot, interaction, &semio_s_plugin_norm_app_surface::interaction_domain_id(VARIANT))), view_state.locale).map(Some).map_err(Into::into)
    }

    /// 🎞️ `"report:out"`/`"artifact:out"` — see `crate::app_surface::export_media`, which all fifteen apps
    /// share (overriding this method shadows the SDK default entirely, so `"artifact:out"` is
    /// re-implemented there rather than left unreachable).
    fn export_media(port: &str, doc: &ArtifactView<'_, Din18599Snapshot>) -> Result<Media, MediaError> {
        semio_s_plugin_norm_app_surface::export_media::<DinV18599Family>(port, VARIANT, DOCUMENT_SCHEMA, doc.snapshot)
    }

    /// 🎞️ `"model:in"`/`"artifact:in"` — see `crate::app_surface::import_media`.
    fn import_media(port: &str, media: &Media, doc: &ArtifactView<'_, Din18599Snapshot>) -> Result<Emit<Din18599Mutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        let _base = doc.snapshot.clone();
        semio_s_plugin_norm_app_surface::import_media(port, media)
    }
}
//#endregion 🔖️Din18599PlayApp

//#region 🪄️LiveRender
fn render_body(body_key: &str, doc: &ArtifactView<'_, Din18599Snapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, picked: &[String], frame: &semio_s_plugin_norm_app_surface::LaneFrame) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let live = semio_s_plugin_norm_app_surface::LiveView::<DinV18599Family>::with_lanes(doc.snapshot.clone(), semio_s_plugin_norm_results_config::current::<ChecksWindowConfigOwner>(cfg).selected_check_id.as_deref(), picked, &frame.transient, &semio_s_plugin_norm_compliance::LiveRequest::painting(view_state.window_id.as_deref()));
    let host = &live.host;
    let selection = &live.selection;
    let selected = live.inspected_check();
    let focus = live.focus.clone();
    let worst = live.worst.as_deref();
    if let Some(rendered) = handcrafted::render(true, body_key, &handcrafted::Ctx { document: host.document(), report: host.report(), locale: view_state.locale, editor: true, picked }, view_state) {
        return rendered.map(semio_plugin::built_to_component_tree);
    }
    match body_key {
        key if standard().window_of_body(key, false) == Some(StandardWindow::Outliner) => standard().render_outliner(host, selection, Some(crate::field_meta::din18599_field_meta), view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, key)),
        key if standard().window_of_body(key, false) == Some(StandardWindow::Properties) => {
            let properties = StandardWindows::render_properties::<DinV18599Family>(host, selection, Some(crate::field_meta::din18599_field_meta), view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, key));
            match semio_plugin::app::artifact_render_publication_revision(doc) {
                Ok(revision) => properties.and_then(|tree| {
                    let correction = bridge_draft::render(host.document().thermal_bridge_correction.as_ref(), view_state.locale, revision)?;
                    let air = air_treatment_draft::render(host.document().air_treatment_evidence.as_ref(), view_state.locale, revision)?;
                    let properties = semio_s_plugin_norm_app_surface::handcrafted_panels::stack(vec![tree, keyed("thermal-bridge-evidence", correction)?, keyed("air-treatment-evidence", air)?])?;
                    let properties = with_pv_evidence_draft(properties, &host.document().renewables.pv_monthly, view_state.locale, revision)?;
                    let wind = wind_production_draft::render(host.document().renewables.wind_production.as_ref(), view_state.locale, revision)?;
                    let cogeneration = cogeneration_draft::render(host.document().renewables.heat_led_cogeneration.as_ref(), view_state.locale, revision)?;
                    let mut panels = vec![keyed("building", properties)?, keyed("wind-production", wind)?, keyed("cogeneration", cogeneration)?];
                    let selected = semio_s_plugin_norm_app_surface::handcrafted_panels::picked_ids(picked);
                    for zone in host.document().zones.iter().filter(|zone| selected.contains(&zone.id)) {
                        panels.push(keyed(&format!("facade-daylight.{}", zone.id), facade_daylight_draft::render(zone, view_state.locale, revision)?)?);
                        panels.push(keyed(&format!("lighting-room-index.{}", zone.id), room_index_draft::render(zone, view_state.locale, revision)?)?);
                    }
                    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(panels).and_then(semio_s_plugin_norm_app_surface::fit_surface)
                }),
                Err(_) => properties,
            }
        },
        viewport::BODY_VIEWPORT => viewport::render(host.document(), host.report(), selection, frame, view_state),
        diagrams::BODY_DIAGRAMS => diagrams::render(host.document(), host.report(), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, diagrams::BODY_DIAGRAMS), view_state.locale),
        key if standard().window_of_body(key, false) == Some(StandardWindow::Checks) => live.render_checks(&semio_plugin::TreeWindows::for_body(view_state, key), view_state.locale, CONTROLLER_ID, standard().interaction_domain(), crate::field_meta::din18599_field_meta),
        document_panel::BODY_ARTIFACT => document_panel::render(host, selection, view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BODY_ARTIFACT)),
        catalogue_panel::BODY_CATALOGUE => catalogue_panel::render(Din18599PlayApp::examples(), view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, catalogue_panel::BODY_CATALOGUE), Some(semio_s_plugin_norm_app_surface::CatalogueAssessment { report: host.report(), settled: live.settled })),
        inspection_panel::BODY_INSPECTION => {
            let panel = inspection_panel::render(host, selected.as_deref(), view_state.locale, Some(CONTROLLER_ID));
            match semio_plugin::app::artifact_render_publication_revision(doc) {
                Ok(revision) => panel.and_then(|panel| inspection_panel::with_stated_zeros(panel, host, selected.as_deref(), view_state.locale, revision)),
                Err(_) => panel,
            }
        }
        _ => semio_s_plugin_norm_app_surface::render_unknown_body(body_key, view_state.locale),
    }
    .map(semio_plugin::built_to_component_tree)
}
/// 🔑️ A finished node under a key of its own: notes and drafts stacked in one column would otherwise share the positional fallback key.
pub(crate) fn keyed(key: &str, mut node: semio_plugin::BuiltNode) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    node.key = semio_s_plugin_norm_app_surface::ui_text(key)?;
    Ok(node)
}

/// ☀️ Adds an editable monthly PV evidence record to the building properties.
fn with_pv_evidence_draft(properties: semio_plugin::BuiltNode, evidence: &Option<semio_s_artifact_norm_din18599_model::PvMonthlyEvidence>, locale: semio_ui_locale::Locale, revision: semio_plugin::UiPublicationRevision) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_plugin::app::{TextDraftView, TextWindowKit};
    use semio_s_plugin_norm_app_surface::{action_args_map, ui_value_text};
    let (apply, discard, conflict, applying, cancel, failed, syntax, validation, path, line, column) = match locale {
        semio_ui_locale::Locale::En => ("Save PV evidence", "Discard", "The document changed. Copy or discard the draft before saving.", "Saving…", "Cancel", "Saving failed. The draft is retained.", "Invalid evidence.", "Enter twelve monthly values or a Potsdam plane, plus peak power and performance factor.", "Path", "Line", "Column"),
        semio_ui_locale::Locale::De => ("PV-Nachweis speichern", "Verwerfen", "Das Dokument wurde geändert. Entwurf vor dem Speichern kopieren oder verwerfen.", "Speichern läuft …", "Abbrechen", "Speichern fehlgeschlagen. Der Entwurf bleibt erhalten.", "Ungültiger Nachweis.", "Zwölf Monatswerte oder eine Potsdamer Modulebene sowie Peakleistung und Leistungsfaktor eingeben.", "Pfad", "Zeile", "Spalte"),
    };
    let args = action_args_map(vec![("path", ui_value_text("renewables.pvMonthlyDraft")?)])?;
    let editor = TextWindowKit::render_draft_named(&TextDraftView {
        surface_id: "din18599-pv-evidence".into(), text: set_field::pv_draft(evidence, locale), language: None, action_id: "setField".into(), argument: "valueJson".into(), arguments: Some(args), publication_revision: revision,
        apply_label: apply.into(), discard_label: discard.into(), conflict_label: conflict.into(), applying_label: applying.into(), cancel_label: cancel.into(), failed_label: failed.into(), syntax_error_label: syntax.into(), validation_error_label: validation.into(), path_label: path.into(), line_label: line.into(), column_label: column.into(),
    }, locale, "Monthly PV evidence", "Monatlicher PV-Nachweis")?;
    let instructions = match locale {
        semio_ui_locale::Locale::En => [
            "Enter values after each equals sign. For mean peak power enter kW or mono/year/area or poly/year/area with area in m² (Annex B.2).",
            "Enter a performance factor or technology/mounting (Annex B.1). Technologies: crystalline, CIS, CdTe, amorphous triple, HIT, organic. Mountings: unventilated, moderately ventilated, strongly ventilated, freestanding. With a mono/poly power preset use crystalline or a numeric factor.",
            "Enter the 12 monthly values or use the Potsdam reference. Enter azimuth clockwise from north and tilt in degrees, for example 180/30, with all monthly lines blank.",
            "The draft saves the resulting numbers. To clear the evidence, replace the draft with remove and save.",
        ],
        semio_ui_locale::Locale::De => [
            "Werte nach den Gleichheitszeichen eingeben. Mittlere Peakleistung in kW oder mono/Jahr/Fläche bzw. poly/Jahr/Fläche in m² eingeben (Anhang B.2).",
            "Systemleistungsfaktor oder Technologie/Montage eingeben (Anhang B.1). Technologien: kristallin, CIS, CdTe, amorph dreifach, HIT, organisch. Montage: unbelüftet, mäßig belüftet, stark belüftet, freistehend. Bei mono/poly kristallin oder einen Zahlenwert verwenden.",
            "Zwölf Monatswerte eingeben oder das Potsdamer Referenzklima nutzen. Azimut im Uhrzeigersinn ab Nord und Neigung in Grad angeben, z. B. 180/30, und Monatsfelder leer lassen.",
            "Gespeichert werden die berechneten Zahlenwerte. Zum Löschen den Entwurf durch entfernen ersetzen und speichern.",
        ],
    };
    let mut children = Vec::with_capacity(instructions.len() + 2);
    children.push(keyed("records", properties)?);
    for (index, line) in instructions.into_iter().enumerate() {
        children.push(keyed(&format!("pv-evidence.note-{index}"), semio_s_plugin_norm_app_surface::render_text(line)?)?);
    }
    children.push(editor);
    semio_s_plugin_norm_app_surface::handcrafted_panels::stack(children)
}

//#endregion 🪄️LiveRender

//#region 🫧️LiveEditor
fn live_entities(document: &Din18599Snapshot, request: &semio_s_plugin_norm_compliance::LiveRequest) -> Vec<semio_s_plugin_norm_structural_scene::EntityRef> {
    viewport::scene_of(document, &semio_s_plugin_norm_app_surface::paint_report::<DinV18599Family>(document, request)).entities.into_iter().map(|entity| entity.entity).collect()
}

fn live_handles(document: &Din18599Snapshot, selection: &[semio_s_plugin_norm_structural_scene::EntityRef], _request: &semio_s_plugin_norm_compliance::LiveRequest) -> Vec<semio_s_plugin_norm_structural_scene::Handle> {
    viewport::handles_of(document, selection)
}

#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_exchange_acceptance!(Din18599PlayApp, decode = semio_s_artifact_norm_din18599_io::text::snapshot::decode_din18599_dsl);
semio_s_plugin_norm_app_surface::norm_live_editor!(Din18599PlayApp, Din18599Command, handles = live_handles, entities = live_entities, palette = viewport::insert_specs, resolve = semio_s_artifact_norm_din18599_mutations::resolve_edit, scene = |d, r, _| viewport::scene_of(d, r), diagrams = |d, r| diagrams::all(d, r));
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_live_acceptance!(Din18599PlayApp, entities = live_entities, layout = derived, picker_documents = [semio_s_artifact_norm_din18599_model::subjects::cooled_office_building()]);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_field_reach_law!(Din18599PlayApp, meta = field_meta::din18599_field_meta);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_editor_selection_law!(Din18599PlayApp, variant = crate::handcrafted::VARIANT, render = render_body, cases = crate::handcrafted::selection_cases::cases);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_latency_bench!(Din18599PlayApp, variant = "din18599", seed = semio_s_artifact_norm_din18599_model::Din18599Snapshot::default(), scene = viewport::scene_of, full = viewport::full_scene_of, release_only);
//#endregion 🫧️LiveEditor

//#region 🧵️RetainedCommands
semio_s_plugin_norm_app_surface::norm_owned_tool_job_factory!(Din18599BoundedCommandJobFactory, Din18599PlayApp);

impl semio_s_plugin_norm_app_surface::NormRetainedEditor for Din18599PlayApp {
    const INPUT_SCHEMA: &'static str = include_str!("../🧬️schema/📸️snapshot/🔣️.json");

    fn inspector_rules() -> &'static semio_s_plugin_norm_app_surface::NormEditRules { &semio_s_artifact_norm_din18599_mutations::EDIT_RULES }

    fn inspector_field_meta() -> semio_s_plugin_norm_app_surface::NormFieldMetaFn { crate::field_meta::din18599_field_meta }

    fn inspector_resolve(document: &Self::Snapshot, edit: &semio_s_plugin_norm_app_surface::NormEdit) -> Result<Vec<Self::Mutation>, String> {
        semio_s_artifact_norm_din18599_mutations::resolve_edit(document, edit)
    }

    type Family = DinV18599Family;

    type ResultsWindowConfigOwner = ChecksWindowConfigOwner;

    const TOOL_IDS: &'static [&'static str] = semio_s_plugin_norm_app_surface::NORM_EDITOR_TOOL_IDS;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = semio_s_plugin_norm_app_surface::NORM_EDITOR_PUBLICATION_CONTRACTS;

    fn selected_check_window_mutation(command: &Din18599Command) -> Option<semio_s_plugin_norm_results_config::NormResultsWindowConfigMutation> {
        match command {
            Din18599Command::SetSelectedCheckId(payload) => Some(selected_check::window_mutation(payload)),
            _ => None,
        }
    }

    fn check_focus_effects(command: &Din18599Command, document: &Din18599Snapshot) -> Vec<semio_plugin::Effect> {
        match command {
            Din18599Command::SetSelectedCheckId(payload) => semio_s_plugin_norm_app_surface::live_check_focus_effects::<Self>(document, payload.id.as_deref(), standard().interaction_domain()),
            _ => Vec::new(),
        }
    }

    fn view_focus_effects(command: &Self::Command, document: &Self::Snapshot, transient: &Self::Transient, interaction: &protocol::InteractionState) -> Vec<semio_plugin::Effect> {
        semio_s_plugin_norm_app_surface::live_view_focus_effects::<Self>(command, document, transient, interaction, standard().interaction_domain())
    }

    fn dispatch_retained(command: &Din18599Command, doc: &ArtifactView<'_, Din18599Snapshot>, cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Din18599Mutation, NoConfigMutation, NoDraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }
}
//#endregion 🧵️RetainedCommands

//#region 🧩️ComplianceFamily
/// 🧩️ Headless `NormFamily` binding (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES) —
/// relocated verbatim from the deleted `⚙️engine`. This is stateful/host-facing behaviour, so it
/// belongs to the app that edits the artifact, not the artifact's own `🧬️schema`.
pub struct DinV18599Family;

impl semio_s_plugin_norm_compliance::NormFamily for DinV18599Family {
    type Document = Din18599Snapshot;
    type Mutation = Din18599Mutation;

    fn family_id() -> semio_s_plugin_norm_compliance::NormFamilyId {
        semio_s_plugin_norm_compliance::NormFamilyId::DinV18599
    }

    fn evaluate(document: &Din18599Snapshot) -> semio_s_plugin_norm_compliance::CheckReport {
        <DinV18599Family as semio_s_plugin_norm_compliance::IncrementalNormFamily>::evaluate_incrementally(document)
    }

    fn live_report(document: &Din18599Snapshot, request: &semio_s_plugin_norm_compliance::LiveRequest) -> std::sync::Arc<semio_s_plugin_norm_compliance::CheckReport> {
        semio_s_artifact_norm_din18599_inferences::live::report(document, request)
    }

    fn live_progress(owner: &str) -> semio_s_plugin_norm_compliance::incremental_evaluation::EvalProgress {
        semio_s_artifact_norm_din18599_inferences::live::progress(owner)
    }

    fn live_responsive(document: &Din18599Snapshot, budget: std::time::Duration, request: &semio_s_plugin_norm_compliance::LiveRequest) -> (std::sync::Arc<semio_s_plugin_norm_compliance::CheckReport>, bool) {
        semio_s_artifact_norm_din18599_inferences::live::responsive(document, budget, request)
    }

    fn cancel_live(owner: &str) {
        semio_s_artifact_norm_din18599_inferences::live::cancel(owner)
    }

    fn retire_live(owner: &str) {
        semio_s_artifact_norm_din18599_inferences::live::retire(owner)
    }
}

pub type Host = NormHost<DinV18599Family>;
//#endregion 🧩️ComplianceFamily

//#region 🔖️Manifest
pub fn create_din18599_app() -> semio_plugin::AppDefinition {
    let workspace = handcrafted::workspace(true);
    workspace.register(false);
    let builder = Editor::builder(semio_s_artifact_norm_din18599_model::DIN18599_DIALECT)
            .document(["semio", "norm", VARIANT])
            .artifact_kind(semio_s_artifact_norm_din18599_model::artifact_kind())
            .io(semio_s_plugin_norm_app_surface::norm_io(VARIANT, DOCUMENT_SCHEMA));
    let builder = workspace.mode_definitions().into_iter().fold(builder, |builder, mode| builder.mode_def(mode));
    let builder = semio_s_plugin_norm_app_surface::blocks::window_definitions(VARIANT, false, &handcrafted::SIGNATURE).into_iter().fold(builder, |builder, window| builder.window_kind_def(window));
    let builder = standard().editor_definitions().into_iter().fold(builder, |builder, window| builder.window_kind_def(window));
    let builder = workspace.named_layouts().into_iter().fold(builder, |builder, layout| builder.named_layout(layout));
    let builder = semio_s_plugin_norm_app_surface::norm_exchange_actions!(builder, Din18599PlayApp);
    builder
            .default_mode_id(workspace.default_mode_id())
            .interaction(semio_s_plugin_norm_app_surface::viewport_interaction_definition(VARIANT, LocalizedLabel::native("DIN V 18599 model", "DIN-V-18599-Modell"), ENTITY_KIND_SCENE_KINDS))
            .utility(semio_s_plugin_norm_app_surface::transform_utility_definition())
            .window_kind_def(viewport::definition())
            .window_kind_def(diagrams::definition())
            .default_layout(workspace.default_layout())
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
            .view_action("setSelectedCheckId", LocalizedLabel::native("Set Selected Check", "Ausgewählte Prüfung setzen"))
            .action_interactive_job("setSelectedCheckId", InteractiveJobClassification::Migrated)
            
            .command(
                semio_plugin::CommandDefinition::new_catalog("setField", LocalizedLabel::native("Set Field", "Feld setzen"), "document", semio_plugin::ActionKind::Mutation)
                    .with_args(vec![
                        semio_plugin::ActionArgDef::text("path", LocalizedLabel::native("Path", "Pfad")).required(),
                        semio_plugin::ActionArgDef::any("value", LocalizedLabel::native("Value", "Wert")),
                        semio_plugin::ActionArgDef::text("valueJson", LocalizedLabel::native("Draft text", "Entwurfstext")),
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
                        semio_plugin::ActionArgDef::any("units", LocalizedLabel::native("Units", "Einheiten")),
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
#[path = "bridge-draft.rs"]
mod bridge_draft;
#[path = "wind-production-draft.rs"]
mod wind_production_draft;
#[path = "cogeneration-draft.rs"]
mod cogeneration_draft;
#[path = "facade-daylight-draft.rs"]
mod facade_daylight_draft;
#[path = "room-index-draft.rs"]
mod room_index_draft;
#[path = "air-treatment-draft.rs"]
mod air_treatment_draft;

#[path = "🏷️field-meta/🦀️.rs"]
pub mod field_meta;
#[path = "🧮️incremental/🦀️.rs"]
pub mod incremental;
#[path = "."]
pub mod commands {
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
    semio_s_plugin_norm_app_surface::norm_live_commands!(crate::Din18599PlayApp);
}
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "../🖐️handcrafted/🦀️.rs"]
pub mod handcrafted;
#[path = "."]
pub mod windows {
    #[path = "🪟️windows/📈️diagrams/🦀️.rs"]
    pub mod diagrams;
    #[path = "🪟️windows/🧰️standard/🦀️.rs"]
    pub mod standard;
    #[path = "🪟️windows/🧊️viewport/🦀️.rs"]
    pub mod viewport;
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
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod lanes {
    semio_s_plugin_norm_app_surface::norm_lane_stores!(presence_extension = "norm.din18599.live.presence", transient_extension = "norm.din18599.live.transient", owner = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️lanes");
}
//#endregion 🪢️Mounts
