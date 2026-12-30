//! 🧱️ EN 1992 play app â the `ArtifactApp` impl (dispatch-only), the aggregated command enum and
//! the manifest stitch.
//!
//! Everything substantive lives in a taxonomy node: command bodies in `ð®ï¸commands/*`, the two surfaces
//! in `ð­ï¸modes/âï¸edit/ðªï¸windows/*`, panel trees in `ðï¸panels/*`, compliance compute in
//! the sibling command/panel/window nodes moved here too, and everything the fifteen norm apps share verbatim (config,
//! media ports, render primitives, manifest constructors) in `crate::document::app` / `crate::document::config`.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use crate::commands::{apply_remedy, insert_item, remove_item, selected_check, set_field, set_fields, preview_remedy, clear_preview, cancel_evaluation, evaluate_units, viewport_act, copy_entities, duplicate_entities, paste_entities, move_entity, delete_entities, export_inputs, export_report, request_import, import_file};
use crate::modes::edit::windows::standard::{standard, ChecksWindowConfigOwner};
use crate::modes::edit::windows::{crack, diagrams, interaction, section, strain, viewport};
use crate::panels::{catalogue as catalogue_panel, document as document_panel, inspection as inspection_panel};
use semio_s_artifact_norm_en1992_mutations::En1992Mutation;
use semio_s_plugin_norm_app_surface::{StandardWindow, StandardWindows};
use semio_s_artifact_norm_en1992_model::En1992Snapshot;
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

//#region ðï¸Constants
pub use semio_s_artifact_norm_en1992_editor_family::{LABEL, VARIANT, CONTROLLER_ID, DOCUMENT_SCHEMA, ENTITY_KIND_SCENE_KINDS, En1992Family, Host};
//#endregion ðï¸Constants

//#region ðï¸Commands
semio_plugin::app_commands! {
    /// 🎯️ `En1992PlayApp::Command` â the SOLE dispatch surface for this app's own behavior, covering every
    /// action `create_en1992_app` declares. Row order IS the binary variant ordinal (appending is safe,
    /// reordering is a wire-format break) and each row's two literals are the camelCase manifest action
    /// id and the kebab `#[dsl(key)]` wire keyword respectively â both written out explicitly,
    /// never derived from one another.
    pub enum En1992Command for En1992Snapshot, En1992Mutation, NoConfig, NoConfigMutation {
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
//#endregion ðï¸Commands

//#region ðï¸En1992PlayApp
/// 📚️ The "full catalogue example" of the new-document palette: the document with one seeded design case for every catalogue entry, so every EN1992 id is reachable from the editor.
fn full_catalogue_example() -> semio_plugin::ExampleSource {
    semio_plugin::ExampleSource::new("full-catalogue", LocalizedLabel::native("Full catalogue example", "Vollständiges Katalogbeispiel"), semio_s_artifact_norm_en1992_io::text::snapshot::encode_en1992_dsl(&En1992Snapshot { cases: semio_s_artifact_norm_en1992_checks::catalogue_demo_cases(), ..En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De) }), "file")
}

/// 🎪️ The "full showcase example" of the new-document palette: the office-building document that populates every collection.
fn full_showcase_example() -> semio_plugin::ExampleSource {
    semio_plugin::ExampleSource::new("full-showcase", LocalizedLabel::native("Full showcase example", "Vollständiges Gesamtbeispiel"), semio_s_artifact_norm_en1992_io::text::snapshot::encode_en1992_dsl(&semio_s_artifact_norm_en1992_showcase::full_showcase()), "file")
}

/// 🎪️ The "reinforced concrete building showcase" example of the new-document palette: the committed showcase DSL asset, the reinforced-concrete building document of the showcase asset.
fn rc_building_showcase_example() -> semio_plugin::ExampleSource {
    semio_plugin::ExampleSource::new("rc-building-showcase", LocalizedLabel::native("Reinforced concrete building showcase", "Stahlbetonhochbau-Gesamtbeispiel"), include_str!("../🖼️assets/🏢️rc-building-showcase/🏢️rc-building-showcase/🗣️.dsl.semio"), "file")
}

/// 🔘️ The flat-slab example of the new-document palette: interior, edge and corner column with persisted stud rings; the interior and edge layouts pass, the corner layout fails with a remedy.
fn flat_slab_punching_example() -> semio_plugin::ExampleSource {
    semio_plugin::ExampleSource::new("flat-slab-punching", LocalizedLabel::native("Flat slab with punching reinforcement", "Flachdecke mit Durchstanzbewehrung"), semio_s_artifact_norm_en1992_io::text::snapshot::encode_en1992_dsl(&En1992Snapshot::flat_slab_punching()), "file")
}

#[derive(Default)]
pub struct En1992PlayApp;

impl ArtifactEditor for En1992PlayApp {
    /// 📢️ Localized notices of the refusal and warning codes this norm app raises.
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        semio_s_plugin_norm_app_surface::norm_fault_notices()
    }
    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![semio_s_artifact_norm_en1992_examples::compliant_office_frame::source(), semio_s_artifact_norm_en1992_examples::failing_under_reinforced::source(), semio_s_artifact_norm_en1992_examples::compliant_prestressed_beam::source(), semio_s_artifact_norm_en1992_examples::failing_prestressed_beam::source(), semio_s_artifact_norm_en1992_examples::liquid_retaining_fem_anchor::source()].into_iter().chain([flat_slab_punching_example(), full_catalogue_example(), full_showcase_example(), rc_building_showcase_example()]).collect()
    }
    type Snapshot = En1992Snapshot;
    type Mutation = En1992Mutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = crate::lanes::NormLanePresence;
    type PresenceMutation = crate::lanes::NormLanePresenceMutation;
    type Transient = crate::lanes::NormLaneTransient;
    type TransientMutation = crate::lanes::NormLaneTransientMutation;

    type Command = En1992Command;

    fn interaction_topology(doc: &ArtifactView<'_, En1992Snapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        semio_s_plugin_norm_app_surface::live_interaction_topology::<Self>(doc.snapshot, standard().interaction_domain())
    }

    const DIALECT: Dialect = semio_s_artifact_norm_en1992_model::EN1992_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = "semio.norm.en1992/v1";

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        semio_s_plugin_norm_app_surface::norm_artifact_store_preparation::<Self>()
    }

    semio_s_plugin_norm_app_surface::norm_exact_store_ownership!(live);

    fn register_tool_job_factories(registry: &mut semio_plugin::ArtifactToolFactoryRegistry<'_, semio_plugin::EditorApp<Self>>) -> Result<(), Fault> {
        En1992BoundedCommandJobFactory::register(registry)
    }

    fn build_tool_job(request: &mut Option<semio_plugin::ArtifactOwnedToolJobRequest<semio_plugin::EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_s_plugin_norm_app_surface::build_norm_tool_job::<Self>(request, output, cx)
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: semio_plugin::EditorApp<En1992PlayApp>,
        owner_file: "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.norm-eurocode-structural.en1992@1/*#editor",
        artifact_schema: "semio.norm.en1992/v1",
        factory: "En1992BoundedCommandJobFactory",
        factory_type: En1992BoundedCommandJobFactory,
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

    fn reference_birth()->Option<fn()->Result<En1992Snapshot,semio_plugin::Fault>>{Some(||{
        Ok(En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De))
    })}

    fn io() -> Option<AppIo> {
        Some(semio_s_plugin_norm_app_surface::norm_io(VARIANT, DOCUMENT_SCHEMA))
    }

    fn ephemeral(
        command: &En1992Command,
        doc: &ArtifactView<'_, En1992Snapshot>,
        _cfg: &ConfigView<'_, NoConfig>,
        presence: &semio_plugin::PresenceView<'_, Self::Presence>,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
    ) -> (Vec<Self::PresenceMutation>, Vec<Self::TransientMutation>) {
        semio_s_plugin_norm_app_surface::live_ephemeral::<Self>(command, doc, presence, transient)
    }

    fn command_id(command: &En1992Command) -> &'static str {
        command.command_id()
    }

    semio_s_plugin_norm_app_surface::norm_command_from_action!(En1992Command, live, semio_s_artifact_norm_en1992_io::text::snapshot::decode_en1992_snapshot_json);
    semio_s_plugin_norm_app_surface::norm_context_menu!();

    fn handle(
        command: &En1992Command,
        doc: &ArtifactView<'_, En1992Snapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<En1992Mutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        semio_s_plugin_norm_app_surface::dispatch_norm_command::<Self>(command, doc, cfg, view_state)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, En1992Snapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::contained_body(render_body(body_key, doc, cfg, view_state, &[], &semio_s_plugin_norm_app_surface::LaneFrame::default()), view_state.locale)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, En1992Snapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, Self::Transient>,
        interaction: &InteractionView<'_>,
        _cx: &mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        semio_s_plugin_norm_app_surface::contained_body(render_body(body_key, doc, cfg, view_state, &interaction.selection(&semio_s_plugin_norm_app_surface::interaction_domain_id(VARIANT)).ids, &semio_s_plugin_norm_app_surface::LaneFrame::of(transient.snapshot, interaction, &semio_s_plugin_norm_app_surface::interaction_domain_id(VARIANT))), view_state.locale).map(Some).map_err(Into::into)
    }

    /// 🎞️ `"report:out"`/`"artifact:out"` â see `crate::app_surface::export_media`, which all fifteen apps
    /// share (overriding this method shadows the SDK default entirely, so `"artifact:out"` is
    /// re-implemented there rather than left unreachable).
    fn export_media(port: &str, doc: &ArtifactView<'_, En1992Snapshot>) -> Result<Media, MediaError> {
        semio_s_plugin_norm_app_surface::export_media::<En1992Family>(port, VARIANT, DOCUMENT_SCHEMA, doc.snapshot)
    }

    /// 🎞️ `"model:in"`/`"artifact:in"` â see `crate::app_surface::import_media`.
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, En1992Snapshot>) -> Result<Emit<En1992Mutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
        semio_s_plugin_norm_app_surface::import_media(port, media)
    }
}
//#endregion ðï¸En1992PlayApp

//#region 🪄️LiveRender
fn render_body(body_key: &str, doc: &ArtifactView<'_, En1992Snapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel, picked: &[String], frame: &semio_s_plugin_norm_app_surface::LaneFrame) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let live = semio_s_plugin_norm_app_surface::LiveView::<En1992Family>::with_mounted_lanes(doc, view_state, semio_s_plugin_norm_results_config::current::<ChecksWindowConfigOwner>(cfg).selected_check_id.as_deref(), picked, &frame.transient);
    let host = &live.host;
    let selection = &live.selection;
    let selected = live.inspected_check();
    let focus = live.focus.clone();
    let worst = live.worst.as_deref();
    let windows = semio_plugin::TreeWindows::for_body(view_state, body_key);
    match body_key {
        key if standard().window_of_body(key, false) == Some(StandardWindow::Outliner) => standard().render_outliner(host, selection, Some(crate::field_meta::en1992_field_meta), view_state.locale, CONTROLLER_ID, &windows),
        key if standard().window_of_body(key, false) == Some(StandardWindow::Properties) => StandardWindows::render_properties_with_cases::<En1992Family, semio_s_artifact_norm_en1992_checks::En1992Cases>(host, selection, Some(crate::field_meta::en1992_field_meta), view_state.locale, CONTROLLER_ID, &windows),
        viewport::BODY_VIEWPORT => viewport::render(host.document(), host.report(), selection, frame, view_state),
        diagrams::BODY_DIAGRAMS => diagrams::render(host.document(), &viewport::dragged_report(host.document(), host.report(), frame), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, diagrams::BODY_DIAGRAMS), view_state.locale),
        key if standard().window_of_body(key, false) == Some(StandardWindow::Checks) => live.render_checks(&windows, view_state.locale, CONTROLLER_ID, standard().interaction_domain(), crate::field_meta::en1992_field_meta),
        section::BODY_SECTION => section::render(host.document(), host.report(), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, section::BODY_SECTION), view_state.locale),
        strain::BODY_STRAIN => strain::render(host.document(), host.report(), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, strain::BODY_STRAIN), view_state.locale),
        interaction::BODY_INTERACTION => interaction::render(host.document(), host.report(), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, interaction::BODY_INTERACTION), view_state.locale),
        crack::BODY_CRACK => crack::render(host.document(), host.report(), focus.as_deref().or(worst), &semio_plugin::TreeWindows::for_body(view_state, crack::BODY_CRACK), view_state.locale),
        document_panel::BODY_ARTIFACT => document_panel::render(host, selection, view_state.locale, CONTROLLER_ID, &semio_plugin::TreeWindows::for_body(view_state, document_panel::BODY_ARTIFACT)),
        catalogue_panel::BODY_CATALOGUE => catalogue_panel::render(En1992PlayApp::examples(), view_state.locale, CONTROLLER_ID, &windows, &host.document().cases, Some(semio_s_plugin_norm_app_surface::CatalogueAssessment { report: host.report(), settled: live.settled })),
        inspection_panel::BODY_INSPECTION => inspection_panel::render(&host, selected.as_deref(), view_state.locale, Some(CONTROLLER_ID)),
        _ => semio_s_plugin_norm_app_surface::render_unknown_body(body_key, view_state.locale),
    }
    .map(semio_plugin::built_to_component_tree)
}
//#endregion 🪄️LiveRender

//#region 🫧️LiveEditor
fn live_entities(document: &En1992Snapshot, request: &semio_s_plugin_norm_compliance::LiveRequest) -> Vec<semio_s_plugin_norm_structural_scene::EntityRef> {
    viewport::scene_of(document, &<En1992Family as semio_s_plugin_norm_compliance::NormFamily>::live_report(document, request)).entities.into_iter().map(|entity| entity.entity).collect()
}

fn live_handles(document: &En1992Snapshot, selection: &[semio_s_plugin_norm_structural_scene::EntityRef], request: &semio_s_plugin_norm_compliance::LiveRequest) -> Vec<semio_s_plugin_norm_structural_scene::Handle> {
    viewport::handles_of(document, selection, &semio_s_plugin_norm_app_surface::paint_report::<En1992Family>(document, request))
}

#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_exchange_acceptance!(En1992PlayApp, decode = semio_s_artifact_norm_en1992_io::text::snapshot::decode_en1992_dsl);
semio_s_plugin_norm_app_surface::norm_live_editor!(En1992PlayApp, En1992Command, handles = live_handles, entities = live_entities, palette = viewport::insert_specs, resolve = semio_s_artifact_norm_en1992_mutations::resolve_edit, scene = |d, r, _| viewport::scene_of(d, r), diagrams = |d, r| diagrams::all(d, r));
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_live_acceptance!(En1992PlayApp, entities = live_entities);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_field_reach_law!(En1992PlayApp, meta = field_meta::en1992_field_meta, documents = [semio_framework_pack_json::from_json_str(include_str!("../🧪️tests/🧫️fixtures/🚦️check-outcome/entered-values-fail/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the slab with 23 nested rows")]);
#[cfg(test)]
semio_s_plugin_norm_app_surface::norm_latency_bench!(En1992PlayApp, variant = "en1992", seed = semio_s_artifact_norm_en1992_model::En1992Snapshot::example(semio_s_plugin_norm_compliance::AnnexChoice::De), scene = viewport::scene_of, full = viewport::full_scene_of, release_only);

#[cfg(test)]
mod remedy_latency {
    use semio_s_artifact_norm_en1992_checks::{evaluate_member, preview_member_report};
    use semio_s_artifact_norm_en1992_model::En1992Snapshot;
    use semio_s_plugin_norm_compliance::CheckReport;

    fn percentiles(mut samples: Vec<f64>) -> (f64, f64) {
        assert!(!samples.is_empty(), "a percentile needs a sample");
        samples.sort_by(f64::total_cmp);
        let at = |fraction: f64| samples[((samples.len() as f64 * fraction).ceil() as usize).clamp(1, samples.len()) - 1];
        (at(0.5), at(0.95))
    }

    fn report(scenario: &str, samples: Vec<f64>, budget_ms: f64) -> f64 {
        let (p50, p95) = percentiles(samples);
        eprintln!("[latency] en1992-member-checks/{scenario} p50_ms={p50:.3} p95_ms={p95:.3} budget_ms={budget_ms:.1}");
        p95
    }

    /// ⏱️ The failing members keep the commit budget (400 ms) with the bounded remedy search for a different real edit every round, the first evaluation keeps its own cold budget (1000 ms), and the single-member drag preview keeps the 12 ms drag budget with a different reinforcement every tick; asserted in release builds only, like the shared gates.
    #[test]
    #[cfg_attr(debug_assertions, ignore = "latency gate: the workload (150 evaluations with the remedy search) only fits the budget in a release build")]
    fn the_bounded_remedy_search_and_the_member_drag_preview_hold_the_live_budget() {
        let doc = En1992Snapshot::failing_under_reinforced();
        let time = |run: &mut dyn FnMut()| {
            let start = std::time::Instant::now();
            run();
            start.elapsed().as_secs_f64() * 1.0e3
        };
        let cold = report("cold", vec![time(&mut || doc.members.iter().for_each(|m| assert!(!evaluate_member(&doc, m).is_empty())))], 1000.0);
        let commit = report(
            "commit",
            (0..30)
                .map(|round| {
                    let mut edited = doc.clone();
                    edited.members[0].longitudinal[0].count = 3 + round % 7;
                    time(&mut || edited.members.iter().for_each(|m| assert!(!evaluate_member(&edited, m).is_empty())))
                })
                .collect(),
            400.0,
        );
        let mut base = CheckReport::default();
        doc.members.iter().for_each(|m| base.extend(evaluate_member(&doc, m)));
        let member = doc.members[0].id.clone();
        let mut dragged = doc.clone();
        let drag = report(
            "drag",
            (0..120)
                .map(|tick| {
                    dragged.members[0].longitudinal[0].count = 3 + tick % 4;
                    time(&mut || assert!(!preview_member_report(&dragged, &base, &member).checks.is_empty()))
                })
                .collect(),
            12.0,
        );
        if !cfg!(debug_assertions) {
            assert!(cold < 1000.0, "cold failing-member evaluation {cold:.1} ms");
            assert!(commit < 400.0, "failing-member evaluation with remedies p95 {commit:.1} ms");
            assert!(drag < 12.0, "member drag preview p95 {drag:.1} ms");
        }
    }
}
//#endregion 🫧️LiveEditor

//#region 🧵️RetainedCommands
semio_s_plugin_norm_app_surface::norm_owned_tool_job_factory!(En1992BoundedCommandJobFactory, En1992PlayApp);

impl semio_s_plugin_norm_app_surface::NormRetainedEditor for En1992PlayApp {
    const INPUT_SCHEMA: &'static str = include_str!("../🧬️schema/📸️snapshot/🔣️.json");

    fn inspector_rules() -> &'static semio_s_plugin_norm_app_surface::NormEditRules { &semio_s_artifact_norm_en1992_mutations::EDIT_RULES }

    fn inspector_field_meta() -> semio_s_plugin_norm_app_surface::NormFieldMetaFn { crate::field_meta::en1992_field_meta }

    fn inspector_resolve(document: &Self::Snapshot, edit: &semio_s_plugin_norm_app_surface::NormEdit) -> Result<Vec<Self::Mutation>, String> {
        semio_s_artifact_norm_en1992_mutations::resolve_edit(document, edit)
    }

    type Family = En1992Family;

    type ResultsWindowConfigOwner = ChecksWindowConfigOwner;

    const TOOL_IDS: &'static [&'static str] = semio_s_plugin_norm_app_surface::NORM_EDITOR_TOOL_IDS;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = semio_s_plugin_norm_app_surface::NORM_EDITOR_PUBLICATION_CONTRACTS;

    fn selected_check_window_mutation(command: &En1992Command) -> Option<semio_s_plugin_norm_results_config::NormResultsWindowConfigMutation> {
        match command {
            En1992Command::SetSelectedCheckId(payload) => Some(selected_check::window_mutation(payload)),
            _ => None,
        }
    }

    fn check_focus_effects(command: &En1992Command, document: &En1992Snapshot) -> Vec<semio_plugin::Effect> {
        match command {
            En1992Command::SetSelectedCheckId(payload) => semio_s_plugin_norm_app_surface::live_check_focus_effects::<Self>(document, payload.id.as_deref(), standard().interaction_domain()),
            _ => Vec::new(),
        }
    }

    fn view_focus_effects(command: &Self::Command, document: &Self::Snapshot, transient: &Self::Transient, interaction: &protocol::InteractionState) -> Vec<semio_plugin::Effect> {
        semio_s_plugin_norm_app_surface::live_view_focus_effects::<Self>(command, document, transient, interaction, standard().interaction_domain())
    }

    fn dispatch_retained(command: &En1992Command, doc: &ArtifactView<'_, En1992Snapshot>, cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<En1992Mutation, NoConfigMutation, NoDraftMutation>, Fault> {
        command.dispatch(doc, cfg)
    }
}
//#endregion 🧵️RetainedCommands

//#region 🧩️ComplianceFamily
//#endregion 🧩️ComplianceFamily

//#region ðï¸Manifest
pub fn create_en1992_app() -> semio_plugin::AppDefinition {
    let handcrafted = crate::handcrafted::workspace(false);
    handcrafted.register(false);
    let builder = Editor::builder(semio_s_artifact_norm_en1992_model::EN1992_DIALECT)
            .document(["semio", "norm", VARIANT])
            .artifact_kind(semio_s_artifact_norm_en1992_model::artifact_kind())
            .io(semio_s_plugin_norm_app_surface::norm_io(VARIANT, DOCUMENT_SCHEMA))
            .default_mode_id(handcrafted.default_mode_id())
            .interaction(semio_s_plugin_norm_app_surface::viewport_interaction_definition(VARIANT, LocalizedLabel::native("EN 1992 model", "EN-1992-Modell"), ENTITY_KIND_SCENE_KINDS))
            .utility(semio_s_plugin_norm_app_surface::transform_utility_definition())
            .window_kind_def(viewport::definition())
            .window_kind_def(diagrams::definition())
            .window_kind_def(section::definition())
            .window_kind_def(strain::definition())
            .window_kind_def(interaction::definition())
            .window_kind_def(crack::definition())
            .default_layout(handcrafted.default_layout());
    let builder = standard().editor_definitions().into_iter().fold(builder, |builder, window| builder.window_kind_def(window));
    let builder = handcrafted.mode_definitions().into_iter().fold(builder, |builder, mode| builder.mode_def(mode));
    let builder = semio_s_plugin_norm_app_surface::norm_exchange_actions!(builder, En1992PlayApp);
    handcrafted.named_layouts().into_iter().fold(builder, |builder, layout| builder.named_layout(layout))
            .panel_tab_def(document_panel::definition())
            .panel_tab_def(catalogue_panel::definition())
            .panel_tab_def(inspection_panel::definition())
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
//#endregion ðï¸Manifest

//#region ð§ªï¸UnitTests

#[cfg(test)]
#[path = "🧪️tests/🗂️case-edits/🦀️.rs"]
mod case_edit_tests;
//#endregion ð§ªï¸UnitTests

//#region 🪢️TaxonomyMounts
#[path = "📚️examples/🎬️demo-session/🦀️.rs"]
pub mod demo_session;
#[cfg(test)]
#[path = "📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
mod example;
//#endregion 🪢️TaxonomyMounts

//#region 🪢️Mounts
pub extern crate semio_s_artifact_norm_en1992_editor_field_meta as field_meta;
pub use semio_s_artifact_norm_en1992_editor_family::incremental;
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
    semio_s_plugin_norm_app_surface::norm_live_commands!(crate::En1992PlayApp);
}
#[path = "."]
pub mod config {
    #[path = "🎚️config/🧬️schema/🦀️.rs"]
    pub mod schema;
}
pub use semio_s_artifact_norm_en1992_editor_surfaces::{handcrafted, modes, panels};
#[path = "."]
pub mod presence {
    #[path = "👥️presence/🧬️schema/🦀️.rs"]
    pub mod schema;
}
#[path = "."]
pub mod lanes {
    semio_s_plugin_norm_app_surface::norm_lane_stores!(presence_extension = "norm.en1992.live.presence", transient_extension = "norm.en1992.live.transient", owner = "✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️lanes");
}
//#endregion 🪢️Mounts
