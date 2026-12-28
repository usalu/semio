//! 🧩️ Sourcing app: the `ArtifactEditor` implementation of `SourcingCurationApp` with its dispatch, render, media and composition bodies.

use super::*;
use semio_framework_2d_compute::EngineHandles;
use crate::editor::sourcing::editor_vocabulary::{SOURCING_CONTROLLER_ID, SOURCING_CURATION_CONFIG_CONTRIBUTIONS_BYTES, SOURCING_ROWS_DOMAIN, reset_document_effect, sourcing_curation_io};

/// 🪵️ Declares the owned sourcing module projection before payload production.
static SOURCING_ORIGINAL_HOST_CONTRIBUTIONS: semio_plugin::OriginalHostConfigurationDeclaration<SourcingCurationConfigMutation> = semio_plugin::OriginalHostConfigurationDeclaration {
    maximum_input_bytes: crate::standards::v1::subsets::any::schema::domain::SOURCING_JSON_MAX_BYTES,
    maximum_output_bytes: SOURCING_CURATION_CONFIG_CONTRIBUTIONS_BYTES,
    projection: semio_plugin::OriginalHostConfigurationProjection::Contributions(semio_plugin::OriginalContributionProjection {
        maximum_depth: crate::standards::v1::subsets::any::schema::domain::SOURCING_JSON_MAX_DEPTH,
        maximum_items: crate::standards::v1::subsets::any::schema::domain::SOURCING_JSON_MAX_ITEMS,
        maximum_string_bytes: crate::standards::v1::subsets::any::schema::domain::SOURCING_JSON_MAX_STRING_BYTES,
        topic: crate::standards::v1::subsets::any::schema::domain::SOURCING_MODULE_TOPIC,
        app_id: crate::standards::v1::subsets::any::schema::domain::SOURCING_CURATION_APP_ID,
        payload_fields: &["appId", "moduleId", "label", "typologyJson", "kindsJson"],
        excluded_module_ids: crate::standards::v1::subsets::any::schema::domain::SOURCING_AUTHORED_MODULE_IDS,
        require_complete_output: false,
        deduplicate_modules: true,
        maximum_modules: crate::standards::v1::subsets::any::schema::domain::SOURCING_MAXIMUM_MODULES,
    }),
    mutation: semio_plugin::OriginalHostConfigurationMutation::Text(|json| SourcingCurationConfigMutation::SetContributions(SetContributionsEdit { json })),
};

impl ArtifactEditor for SourcingCurationApp {
    /// 🧩️ Composes `s.stdio.semio@v1/*` children, so every bundle of this surface opens them through the same roster.
    type Members = semio_s_artifact_stdio_semio::SemioMembers;
    type Snapshot = CurationSnapshot;
    type Mutation = SourcingMutation;
    type Config = SourcingCurationConfig;
    type ConfigMutation = SourcingCurationConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = SourcingCurationPresence;
    type PresenceMutation = SourcingCurationPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = SourcingCurationCommand;

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(sourcing_curation_artifact_preparation_factory())
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        sourcing_curation_store_owners_source_demands()
    }

    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(admit_sourcing_curation_store_owners(grant))
    }

    fn config_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        sourcing_curation_config_store_owners_source_demands()
    }

    fn build_config_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Config, Self::ConfigMutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Config, Self::ConfigMutation>>> {
        Some(admit_sourcing_curation_config_store_owners(grant))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(SourcingCurationConfigPreparationFactory))
    }

    const DIALECT: Dialect = crate::SOURCING_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = SOURCING_CURATION_SCHEMA;

    /// 🏷️ A history-edit reference chip names a stock kind by its catalogue name in both languages ([`crate::schema::catalog_kind_name`]).
    fn entity_label(snapshot: &Self::Snapshot, _kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        let kind = crate::stock_of(snapshot).into_iter().find(|kind| kind.id == id)?;
        Some(LocalizedLabel::native(&crate::schema::catalog_kind_name(&kind, semio_plugin::Locale::En), &crate::schema::catalog_kind_name(&kind, semio_plugin::Locale::De)))
    }

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_framework_composition_admission::ChildRestoreProjection<'_>, Fault> {
        crate::curation_child_restore_projection(snapshot)
    }

    fn genesis_child_pack(snapshot: &Self::Snapshot, slot: &str, child_id: &str) -> Result<Option<Vec<u8>>,semio_framework_value::ValueError> {
 Ok((||{
        crate::genesis_catalog_pack(snapshot, slot, child_id)
    
})())
}

    fn fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<[(&str, LocalizedLabel); 2]> = std::sync::LazyLock::new(|| {
            use crate::editor::sourcing::commands::files::{FILE_UNREADABLE, FILE_UNSUPPORTED};
            [
                (FILE_UNREADABLE, LocalizedLabel::native("The file cannot be read. Check that it is a curation CSV, TSV, XLSX, JSON, TXT or ZIP file of at most 2 MiB.", "Die Datei kann nicht gelesen werden. Prüfen Sie, ob sie eine Kuratierung als CSV, TSV, XLSX, JSON, TXT oder ZIP mit höchstens 2 MiB ist.")),
                (FILE_UNSUPPORTED, LocalizedLabel::native("The curation cannot be exported in this format. Choose one of the offered formats.", "Die Kuratierung kann nicht in diesem Format exportiert werden. Wählen Sie eines der angebotenen Formate.")),
            ]
        });
        NOTICES.as_slice()
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        const OWNER_FILE: &str = "✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs";
        const CONTROLLER: &str = "s.sourcing.curation@1/*#editor";
        let bounded = SOURCING_CURATION_BOUNDED_TOOL_IDS.iter().map(|tool| {
            semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "SourcingCurationBoundedCommandJobFactory", tool, SOURCING_CURATION_SCHEMA, sourcing_curation_bounded_contract())
                .with_factory_type::<EditorApp<Self>, SourcingCurationBoundedCommandJobFactory>()
        });
        let resumable = SOURCING_CURATION_STOCK_TOOL_IDS.iter().map(|tool| {
            semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "SourcingCurationStockJobFactory", tool, SOURCING_CURATION_SCHEMA, SOURCING_CURATION_STOCK_CONTRACT)
                .with_factory_type::<EditorApp<Self>, SourcingCurationStockJobFactory>()
        });
        let files = SOURCING_CURATION_FILE_TOOL_IDS.iter().map(|tool| {
            semio_plugin::ArtifactBoundedFirstStepProof::new::<EditorApp<Self>>(OWNER_FILE, CONTROLLER, "SourcingCurationFileJobFactory", tool, SOURCING_CURATION_SCHEMA, sourcing_curation_file_contract())
                .with_factory_type::<EditorApp<Self>, SourcingCurationFileJobFactory>()
        });
        bounded.chain(resumable).chain(files).collect()
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        grid_config::register(registry)
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(SourcingCurationBoundedCommandJobFactory::new(&controller))?;
        registry.register(SourcingCurationFileJobFactory::new(&controller))?;
        registry.register(SourcingCurationStockJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        if SOURCING_CURATION_STOCK_TOOL_IDS.contains(&original.tool_id.as_str()) {
            return sourcing_curation_stock_build_job(request, output, cx);
        }
        let bounded = SOURCING_CURATION_BOUNDED_TOOL_IDS.contains(&original.tool_id.as_str()) || SOURCING_CURATION_FILE_TOOL_IDS.contains(&original.tool_id.as_str());
        if !bounded {
            return Ok(false);
        }
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "sourcing-curation-command-tool-mismatch").into());
        }
        let tool_id = original.command.command_id();
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, SourcingCurationCommand::command_id, if SOURCING_CURATION_FILE_TOOL_IDS.contains(&tool_id) { sourcing_curation_file_raw_bytes(tool_id) } else { sourcing_curation_retained_raw_bytes(tool_id) }, SOURCING_CURATION_RETAINED_WORK_ITEMS, false, |request| BoundedArtifactCommandWork::new(tool_id, sourcing_curation_retained_reduce, sourcing_curation_bounded_extent))
    }

    /// ⏳️ Live operation controls appear in every sourcing window that started an operation.
    fn operation_progress_scope() -> semio_plugin::plugin_app_close_prelude::UiDirtyScope {
        semio_plugin::plugin_app_close_prelude::UiDirtyScope::Partial { window_bodies: vec![pool::SOURCING_CURATION_BODY_POOL.into(), curated::SOURCING_CURATION_BODY_CURATED.into(), preview::SOURCING_CURATION_BODY_PREVIEW.into(), grid::SOURCING_CURATION_BODY_GRID.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }

    /// 🐁️ A hover fires on every pointer move and only the Grid draws it, so it repaints that one body; every other verb keeps the scope the framework derives from the declared windows.
    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_plugin::plugin_app_close_prelude::UiDirtyScope> {
        (verb == semio_plugin::InteractionVerb::Hover && domains.iter().all(|domain| *domain == SOURCING_ROWS_DOMAIN)).then(|| semio_plugin::plugin_app_close_prelude::UiDirtyScope::Partial { window_bodies: vec![grid::SOURCING_CURATION_BODY_GRID.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false })
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(crate::editor::sourcing::config::schema::app_schema_descriptor())
    }

    fn natural_file_codec() -> Option<semio_plugin::NaturalFileCodec> {
        Some(semio_plugin::NaturalFileCodec { format_kind: "s.stdio.json@rfc8259", extension: ".json", media_type: "application/json", binary: false })
    }

    fn encode_natural_file(snapshot: &Self::Snapshot) -> Result<Vec<u8>, semio_plugin::MediaError> {
        crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::serialize_bytes(snapshot).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    fn decode_natural_file(bytes: &[u8]) -> Result<Self::Snapshot, semio_plugin::MediaError> {
        crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(bytes).map_err(|error| semio_plugin::MediaError::Payload("artifact:native".into(), error.to_string()))
    }

    /// 🧺️ The curation JSON parser needs its whole input, so the controlled decoder charges the bytes as bounded slices before its one-shot decode.
    fn build_natural_file_decode_owner(bytes: Vec<u8>, contract: semio_plugin::ToolExecutionContract) -> Result<semio_plugin::NaturalFileDecodeOwner<CurationSnapshot>, semio_plugin::MediaError> {
        Ok(semio_plugin::build_buffered_natural_decode(bytes, contract, <Self as ArtifactEditor>::decode_natural_file))
    }

    fn admit_natural_file_decode_owner(
        bytes: &mut Option<Vec<u8>>, contract: semio_plugin::ToolExecutionContract,
        receiving: &mut Option<semio_plugin::NaturalFileDecodeOwner<CurationSnapshot>>, cx: &mut semio_plugin::StepContext<'_>,
    ) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        semio_plugin::admit_buffered_natural_decode(bytes, contract, <Self as ArtifactEditor>::decode_natural_file, receiving, cx)
    }

    fn reference_birth()->Option<fn()->Result<CurationSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(crate::standards::v1::subsets::any::io::text::snapshot::default_document())
    })}

    fn interaction_topology(doc: &ArtifactView<'_, CurationSnapshot>, _cfg: &ConfigView<'_, SourcingCurationConfig>) -> Result<semio_framework::InteractionTopology, semio_framework_value::ValueError> {
        Ok(super::selection::rows_topology(doc.snapshot))
    }

    fn clipboard_media_type() -> Option<MediaType> {
        Some(super::clipboard::media_type())
    }

    fn copy_fragment(doc: &ArtifactView<'_, CurationSnapshot>, _cfg: &ConfigView<'_, SourcingCurationConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        super::clipboard::copy(doc.snapshot, &interaction.selection(SOURCING_ROWS_DOMAIN).ids)
    }

    fn cut_operations(doc: &ArtifactView<'_, CurationSnapshot>, _cfg: &ConfigView<'_, SourcingCurationConfig>, interaction: &InteractionView<'_>) -> Vec<SourcingMutation> {
        super::clipboard::cut(doc.snapshot, &interaction.selection(SOURCING_ROWS_DOMAIN).ids)
    }

    fn paste_operations(doc: &ArtifactView<'_, CurationSnapshot>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Vec<SourcingMutation>, semio_plugin::kernel::ClipboardError> {
        super::clipboard::paste(doc.snapshot, fragment, placement)
    }

    fn io() -> Option<semio_plugin::AppIo> {
        Some(sourcing_curation_io())
    }

    /// 🎞️ `catalog:out` (see `crate::schema::inferences::sourcing_catalog_fragment`)
    /// plus the inherited `document:out` default (the pack of `doc.snapshot`, replicated inline —
    /// overriding `export_media` shadows the trait's provided body for every port on this app, not just
    /// the new one).
    fn export_media(port: &str, doc: &ArtifactView<'_, CurationSnapshot>) -> Result<Media, MediaError> {
        match port {
            "catalog:out" => Ok(Media {
                media_type: MediaType { class: MediaClass::Kit, form: MediaForm::Type },
                payload: MediaPayload::Structured { schema: "kit.catalog".into(), json: semio_framework_pack_json::to_json_string(&crate::schema::inferences::sourcing_catalog_fragment(doc.snapshot)) },
            }),
            "artifact:out" => {
                let media_type = Self::io().map_or(MediaType { class: MediaClass::Data, form: MediaForm::Value }, |io| io.artifact_media_type);
                let bytes = doc.snapshot.encode_pack();
                Ok(Media { media_type, payload: MediaPayload::Structured { schema: Self::DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🧬️ Whole-document replace has no mutation: `import_media` builds a `Effect::LoadDocument` via `reset_document_effect`,
    /// outside undo history.
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, CurationSnapshot>) -> Result<Emit<SourcingMutation, SourcingCurationConfigMutation, Self::DraftMutation>, MediaError> {
        if port != "artifact:in" {
            return Err(MediaError::NotImplemented);
        }
        let MediaPayload::Structured { json, .. } = &media.payload else {
            return Err(MediaError::Payload(port.to_string(), "document:in importer only accepts a Structured (base64 pack) payload".into()));
        };
        let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        let snapshot = <CurationSnapshot as ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.to_string(), error.to_string()))?;
        Ok(Emit { effects: vec![reset_document_effect(&snapshot)], ..Default::default() })
    }

    /// 🏷️ The manifest action id each command was declared under — supplied wholesale by
    /// not a user-facing action).
    fn command_id(command: &SourcingCurationCommand) -> &'static str {
        command.command_id()
    }

    /// 🎯️ Production action bridge — see `sourcing_curation_command_from_action`. Overriding this is
    /// mandatory for any app that declares its own actions: the trait default only admits the
    /// framework-reserved ids and rejects everything else.
    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<SourcingCurationCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        sourcing_curation_command_from_action(action, args)
    }

    fn original_host_configuration(action: &str) -> Option<&'static semio_plugin::OriginalHostConfigurationDeclaration<Self::ConfigMutation>> {
        (action == "setContributions").then_some(&SOURCING_ORIGINAL_HOST_CONTRIBUTIONS)
    }


    fn handle(
        command: &SourcingCurationCommand,
        doc: &ArtifactView<'_, CurationSnapshot>,
        cfg: &ConfigView<'_, SourcingCurationConfig>,
        _interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<SourcingMutation, SourcingCurationConfigMutation, Self::DraftMutation>, Fault> {
        let emit = sourcing_curation_dispatch(command, doc, cfg, view_state.map(|view| view.locale))?;
        sourcing_curation_finish_emit(command, emit, cfg.window, view_state)
    }

    fn window_measures(_doc: &ArtifactView<'_, CurationSnapshot>, cfg: &ConfigView<'_, SourcingCurationConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let grid_cfg = grid_config::current(cfg);
        HashMap::from([(grid::SOURCING_CURATION_WINDOW_GRID.into(), grid::window_measures(&grid_cfg, sourcing_curation_labels(view_state)))])
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, CurationSnapshot>, cfg: &ConfigView<'_, SourcingCurationConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        render_body(body_key, doc, cfg, view_state, &[], None, &[])
    }

    /// 🕹️ Every window follows the framework-owned `rows` selection a table row, a grid pick or a menu action makes: the tables paint the selected rows, the grid highlights the selected kinds and the Preview shows them.
    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, CurationSnapshot>,
        cfg: &ConfigView<'_, SourcingCurationConfig>,
        view_state: &semio_plugin::ViewModel,
        _transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        _cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let selected_ids = interaction.selection(SOURCING_ROWS_DOMAIN).ids.clone();
        let hovered = interaction.hover(SOURCING_ROWS_DOMAIN, "pointer").ids.first().cloned();
        let rendered = render_body(body_key, doc, cfg, view_state, &selected_ids, hovered.as_deref(), doc.operations());
        rendered.map(Some).map_err(Into::into)
        }
}

/// ⏳️ The operations a window shows controls for: the ones it started, and the ones no window started in the Pool.
pub fn operations_for_window<'a>(operations: &'a [semio_plugin::ArtifactOperationProgress], window_id: Option<&str>, body_key: &str) -> Vec<semio_plugin::ArtifactOperationProgress> {
    operations.iter().filter(|operation| match operation.window_id.as_deref() { Some(owner) => Some(owner) == window_id, None => body_key == pool::SOURCING_CURATION_BODY_POOL }).cloned().collect()
}

/// 🧭️ The one body-key router: the stock windows render against the `rows` selection they are handed, above the Cancel controls of the operations the window started.
fn render_body(body_key: &str, doc: &ArtifactView<'_, CurationSnapshot>, cfg: &ConfigView<'_, SourcingCurationConfig>, view_state: &semio_plugin::ViewModel, selected_ids: &[String], hovered_id: Option<&str>, operations: &[semio_plugin::ArtifactOperationProgress]) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let snapshot = doc.snapshot;
    let config = cfg.snapshot;
    let labels = sourcing_curation_labels(view_state);
    let grid_window = grid_config::current(cfg);
    let node = match body_key {
        artifact_panel::SOURCING_CURATION_BODY_ARTIFACT => artifact_panel::render(snapshot, labels, view_state.locale, &semio_plugin::TreeWindows::for_body(view_state, artifact_panel::SOURCING_CURATION_BODY_ARTIFACT)),
        pool::SOURCING_CURATION_BODY_POOL => pool::render(snapshot, config, labels, selected_ids, view_state.locale),
        curated::SOURCING_CURATION_BODY_CURATED => curated::render(snapshot, config, labels, selected_ids, view_state.locale),
        preview::SOURCING_CURATION_BODY_PREVIEW => preview::render(snapshot, selected_ids, labels, view_state.locale),
        grid::SOURCING_CURATION_BODY_GRID => grid::render(snapshot, config, &grid_window, selected_ids, hovered_id, view_state.locale),
        _ => return semio_plugin::built_text_to_component_tree(Label::data("")),
    }?;
    let running = operations_for_window(operations, view_state.window_id.as_deref(), body_key);
    if running.is_empty() {
        return Ok(semio_plugin::built_to_component_tree(node));
    }
    use semio_plugin::{Buildable, HasBase, HasChildren};
    let progress = semio_plugin::app::operation_progress::operation_progress_controls(&running, SOURCING_CONTROLLER_ID, view_state.locale)?;
    fn refused<E>(_: E) -> semio_plugin::PluginAssemblyError {
        semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "sourcing progress container admission failed")
    }
    semio_plugin::plugin_app_close_prelude::column().try_id(format!("{body_key}.with-progress")).map_err(refused)?.try_children([progress, node]).map_err(refused)?.try_build().map(semio_plugin::built_to_component_tree).map_err(refused)
}
