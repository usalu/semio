//! 🕹️ Layout play app: the editor app record, its default and constructor and the `ArtifactEditor` implementation with the dispatch, render, media and history hooks. See [`super`].

use semio_s_artifact_layout_layout_engine::scene::cards;
use super::*;


//#region 🔖️LayoutPlayApp
type LayoutDocumentPreparation = store::os_store::ColdMutationApplyFactory<LayoutSnapshot, LayoutMutation>;

/// 🧪️ Stateless app shell; exact window owners hold persisted view preferences and ephemeral input.
pub struct LayoutPlayApp;

impl Default for LayoutPlayApp {
    /// 📥️ Opening an app instance is where the host's package assets are readable: the built-in text fonts the host preloaded
    /// on `Event::InstanceOpen` are installed into the layout engine here, before any story is shaped. A host that delivered
    /// none leaves the engine on its own native door or on the layout font alone.
    fn default() -> Self {
        use semio_s_artifact_layout_layout_engine::scene::text_fonts::{TextFontsInstallError, install_package_text_fonts};
        match install_package_text_fonts(semio_plugin::reactor::package_asset) {
            Ok(()) | Err(TextFontsInstallError::AlreadyInstalled | TextFontsInstallError::PackageAssetMissing { .. }) => {}
            Err(error) => eprintln!("[ERROR] layout: the host's built-in text fonts were refused: {error}"),
        }
        Self
    }
}

/// 🛠️ The app-wide active tool of this session; `select` until the user picks another.
fn active_tool(view_state: &semio_plugin::ViewModel) -> &str {
    view_state.active_tool_id.as_deref().filter(|tool| !tool.is_empty()).unwrap_or(semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::select::TOOL_ID)
}

/// 🤚️ What the canvas host is told is active in this window: its pan utility while that utility is active, otherwise the app tool.
fn canvas_mode(view_state: &semio_plugin::ViewModel) -> &str {
    match view_state.active_utility_id.as_deref() {
        Some(utility) if utility == semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::pan::UTILITY_ID => utility,
        _ => active_tool(view_state),
    }
}

impl LayoutPlayApp {
    fn render_body(
        body_key: &str,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, LayoutConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &LayoutWindowTransient,
        interaction: &LayoutInteractionSnapshot,
    ) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let document = doc.snapshot;
        let config = blueprint::config::current(cfg);
        let app = cfg.snapshot;
        let labels = layout_labels(view_state);
        match body_key {
            LAYOUT_PLAY_BODY_BLUEPRINT => blueprint::render(document, app, &config, transient, interaction, canvas_mode(view_state), view_state.locale),
            LAYOUT_PLAY_BODY_PREVIEW => preview::render(document, app, &preview::config::current(cfg), interaction, canvas_mode(view_state), view_state.locale),
            LAYOUT_PLAY_BODY_ARTIFACT => document_panel::render(document, &config, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_ARTIFACT)),
            LAYOUT_PLAY_BODY_CATALOGUE => catalogue_panel::render(&document.links, doc.parent_document_id(), &config.active_page_id, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_CATALOGUE)),
            LAYOUT_PLAY_BODY_INSPECTION => inspection_panel::render(document, &config, interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_INSPECTION)),
            LAYOUT_PLAY_BODY_FIND => find_panel::render(document, app, labels),
            LAYOUT_PLAY_BODY_ACTIVITY => activity_panel::render(doc.operations(), LAYOUT_PLAY_APP_ID, view_state.locale),
            LAYOUT_PLAY_BODY_PREFLIGHT => preflight_panel::render(document, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_PREFLIGHT), super::ui_values_and_context_menus::layout_page_target_window(view_state)),
            _ => semio_plugin::built_text_node(Label::data(format!("Unknown body: {body_key}"))).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "layout error text admission failed")),
        }
        .map(semio_plugin::built_to_component_tree)
    }
}

#[cfg(test)]
#[path="🧪️host-event/🦀️.rs"]
mod host_event_birth_tests;

impl ArtifactEditor for LayoutPlayApp {
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        use semio_s_artifact_layout_layout_engine_export::PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE;
        use semio_ui_locale::LocalizedLabel;
        static NOTICES: std::sync::OnceLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::OnceLock::new();
        NOTICES.get_or_init(|| [(
            PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE,
            LocalizedLabel::native(
                "A linked original asset is unavailable for packaging.",
                "Eine verknüpfte Originaldatei ist für die Paketerstellung nicht verfügbar.",
            ),
        ), (
            semio_s_artifact_layout_layout_editor_commands::set_transform_handle::TRANSFORM_HANDLE_INVALID_FAULT,
            LocalizedLabel::native(
                "This transform handle does not exist.",
                "Dieser Transformationsgriff existiert nicht.",
            ),
        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_PAGES_INVALID,
            LocalizedLabel::native(
                "“{pages}” names no pages of this document. Write all, active, or a range such as 1-3, 5 within 1 to {count}.",
                "„{pages}“ nennt keine Seiten dieses Dokuments. Schreibe alle, aktiv oder einen Bereich wie 1-3, 5 zwischen 1 und {count}.",
            ),
        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_RESOLUTION_INVALID,
            LocalizedLabel::native(
                "Choose 72, 150, 300 or 600 dpi, or a scale above 0 and at most 16, not both.",
                "Wähle 72, 150, 300 oder 600 dpi oder einen Maßstab über 0 und höchstens 16, nicht beides.",
            ),
        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_RASTER_TOO_LARGE,
            LocalizedLabel::native(
                "This PNG is too large to download. The largest possible resolution for these pages is about {dpi} dpi (scale {scale}).",
                "Dieses PNG ist zu groß zum Herunterladen. Die größte mögliche Auflösung für diese Seiten ist etwa {dpi} dpi (Maßstab {scale}).",
            ),
        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_OUTPUT_LIMIT,
            LocalizedLabel::native(
                "The file grew past what one download holds at page {page}. Export fewer pages at a time.",
                "Die Datei wurde bei Seite {page} größer, als ein Download fasst. Exportiere weniger Seiten auf einmal.",
            ),
        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_FILE_TOO_LARGE,
            LocalizedLabel::native(
                "This file is larger than one download holds. Export a PDF, PNG or SVG of fewer pages instead.",
                "Diese Datei ist größer, als ein Download fasst. Exportiere stattdessen ein PDF, PNG oder SVG mit weniger Seiten.",
            ),
        )].into_iter().chain(semio_s_artifact_layout_layout_editor_commands::faults::NOTICES.iter().map(|notice| (notice.code, LocalizedLabel::native(notice.en, notice.de)))).collect())
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![
            semio_s_artifact_layout_layout_examples::demo::source(),
            semio_s_artifact_layout_layout_examples::linked_asset::source(),
            semio_s_artifact_layout_layout_examples::brochure::source(),
            semio_s_artifact_layout_layout_examples::poster::source(),
            semio_s_artifact_layout_layout_examples::performance::source(),
        ]
    }
    type Members = semio_s_artifact_layout_layout_host::LayoutDrawingMembers;
    type Snapshot = LayoutSnapshot;
    type Mutation = LayoutMutation;
    type Config = LayoutConfig;
    type ConfigMutation = LayoutConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_s_artifact_layout_layout_editor_commands::presence::LayoutPresence;
    type PresenceMutation = semio_s_artifact_layout_layout_editor_commands::presence::LayoutPresenceMutation;
    type Transient = semio_plugin::NoTransient;
    type TransientMutation = semio_plugin::NoTransientMutation;

    type Command = LayoutCommand;

    const DIALECT: Dialect = semio_s_artifact_layout_layout_model::LAYOUT_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA;


    fn interaction_topology(doc: &ArtifactView<'_, Self::Snapshot>, _cfg: &ConfigView<'_, Self::Config>) -> Result<protocol::InteractionTopology, semio_framework_value::ValueError> {
        use protocol::{DomainTopology, TopologyNode};
        use semio_s_artifact_layout_layout_editor_commands::LAYOUT_GRANULARITY_ELEMENT;

        let ordered = doc.snapshot.pages.iter().flat_map(|page| page.frames.iter()).map(|frame| TopologyNode {
            id: frame.id().to_owned(),
            granularity: LAYOUT_GRANULARITY_ELEMENT.into(),
            parent: None,
        }).collect();

        Ok(protocol::InteractionTopology { domains: [(LAYOUT_INTERACTION_ELEMENTS.into(), DomainTopology { ordered })].into() })
    }

    fn build_envelope_decode_owner_bundle() -> Option<store::os_store::owned_schema_decode::ArtifactEnvelopeDecodeOwnerBundle<Self::Snapshot, Self::Mutation>> {
        Some(semio_s_artifact_layout_layout_host::layout_envelope_decode_owner_bundle())
    }

    fn child_restore_projection(snapshot: &Self::Snapshot) -> Result<semio_s_artifact_layout_layout_host::ChildRestoreProjection<'_>, Fault> {
        semio_s_artifact_layout_layout_host::restore_drawing_children(snapshot)
            .map_err(|error| Fault::from(format!("layout child projection failed: {error}")))
    }

    fn reference_birth()->Option<fn()->Result<LayoutSnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(semio_s_artifact_layout_layout_engine::layout_io())
    }

    fn clipboard_media_type() -> Option<MediaType> { Some(clipboard::media_type()) }

    fn copy_fragment(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        clipboard::copy(doc.snapshot, &page.id, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids)
    }

    fn cut_fragment(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        let ids = clipboard::editable_selection(doc.snapshot, &page.id, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids)?;
        clipboard::copy(doc.snapshot, &page.id, &ids)
    }

    fn cut_operations(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, interaction: &InteractionView<'_>) -> Vec<LayoutMutation> {
        let Ok(page) = clipboard::window_page(doc.snapshot, cfg.window) else { return Vec::new() };
        let Ok(ids) = clipboard::editable_selection(doc.snapshot, &page.id, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids) else { return Vec::new() };
        delete_selection::apply_frame_ids(doc, &ids).map(|emit| emit.artifact_mutations).unwrap_or_default()
    }

    fn paste_emit(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Emit<LayoutMutation, LayoutConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        if let Some(svg) = clipboard::external_svg(fragment) {
            let at = placement.position.map(|[x, y, _]| (x, y));
            let data_url = format!("data:image/svg+xml;base64,{}", semio_framework_io_base64::base64_standard_encode(svg));
            return canvas_drop::place_file("drawing.svg", &data_url, None, at, doc, cfg).map_err(semio_plugin::kernel::ClipboardError::Refused);
        }
        let operation = doc.operation().map_err(semio_plugin::kernel::ClipboardError::Refused)?;
        clipboard::paste(doc.snapshot, &page.id, fragment, placement, operation, None).map(Emit::mutations)
    }

    fn paste_emit_into(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, interaction: &InteractionView<'_>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Emit<LayoutMutation, LayoutConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        let selection = interaction.selection(LAYOUT_INTERACTION_ELEMENTS);
        match semio_s_artifact_layout_layout_editor_commands::selection_scope::entered_group(page, &selection.ids) {
            Some(entered) if clipboard::external_svg(fragment).is_none() => {
                let operation = doc.operation().map_err(semio_plugin::kernel::ClipboardError::Refused)?;
                clipboard::paste(doc.snapshot, &page.id, fragment, placement, operation, Some(entered)).map(Emit::mutations)
            }
            _ => Self::paste_emit(doc, cfg, fragment, placement),
        }
    }

    /// ⌨️ Every typed input carries its whole edit of the committed document, so it replaces the run's leaves.
    fn original_typing_fold() -> semio_plugin::plugin_app_close_prelude::OriginalTypingFoldPolicy<Self::Mutation> {
        semio_plugin::plugin_app_close_prelude::OriginalTypingFoldPolicy::ReplaceIncoming
    }

    /// 🏷️ Supplied wholesale by `app_commands!`'s generated `command_id()`.
    fn command_id(command: &LayoutCommand) -> &'static str {
        command.command_id()
    }

    /// 📏️ A dropped or pasted file is staged up to exactly what `importFile` accepts.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == LAYOUT_FILE_TOOL || action == LAYOUT_DOCUMENT_FILE_TOOL { import_file::MAX_PAYLOAD_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<LayoutCommand>> {
        static PROVIDER: semio_plugin::OriginalActionCommandBridge<LayoutCommand> = semio_plugin::OriginalActionCommandBridge(
            <LayoutPlayApp as ArtifactEditor>::command_from_action,
            |command| match command {
                LayoutCommand::ImportFile(_) | LayoutCommand::ImportDocument(_) => LAYOUT_FILE_RAW_BYTES,
                _ => semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM,
            },
        );
        Some(&PROVIDER)
    }

    /// 🎯️ Host-action bridge into the closed `LayoutCommand` enum (ticket
    /// 26/09/16/LAYOUT-PLUGIN-END-TO-END). The React/wgpu shells still speak `{action, args}` with
    /// camelCase argument keys; every `🎮️commands/*` payload derives `FromValue` over its own
    /// snake_case field names, so this boundary folds the keys and decodes — the default trait impl
    /// refuses every app action outright, which left every panel/canvas verb dead in the shell.
    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    /// 📨️ Every host event ends the window's open transform-tool gesture with zero trace under the reason the tool
    /// records: a blur `blur`, a lost pointer capture `captureLost`, a utility switch or a closing window `retired`, an
    /// opened history edit `frozen` and a remote edit `baseMoved` — the window's typed `translateSelection{phase: "abort"}`.
    fn host_event_demands(event: &semio_plugin::HostEvent) -> Option<semio_framework_value::RetirementDemand> {
        let bytes=match event{semio_plugin::HostEvent::WindowBlurred{..}=>9,semio_plugin::HostEvent::PointerCaptureLost{..}=>16,semio_plugin::HostEvent::UtilityChanged{..}|semio_plugin::HostEvent::ToolChanged{..}|semio_plugin::HostEvent::Retiring{..}=>12,semio_plugin::HostEvent::TimeTravelFrozen{..}=>11,semio_plugin::HostEvent::BaseMoved{..}=>14};
        let header=std::mem::size_of::<Self::Command>();Some(semio_framework_value::RetirementDemand{copy_bytes:header.saturating_mul(2).saturating_add(bytes),capacity_bytes:header.saturating_add(bytes),depth:1,..Default::default()})
    }

    fn host_event(event: &semio_plugin::HostEvent) -> Option<Self::Command> {
        use semio_plugin::HostEvent;
        use semio_framework_tool_machine::ToolAbortReason;
        let reason = match event {
            HostEvent::WindowBlurred { .. } => ToolAbortReason::Blur,
            HostEvent::PointerCaptureLost { .. } => ToolAbortReason::CaptureLost,
            HostEvent::UtilityChanged { .. } | HostEvent::ToolChanged { .. } | HostEvent::Retiring { .. } => ToolAbortReason::Retired,
            HostEvent::TimeTravelFrozen { .. } => ToolAbortReason::Frozen,
            HostEvent::BaseMoved { .. } => ToolAbortReason::BaseMoved,
        };
        Some(LayoutCommand::AbortTransform(gumball::TranslateSelection { ids: Vec::new(), dx: 0.0, dy: 0.0, phase: Some("abort".into()), reason: Some(reason.as_str().into()), free: false }))
    }

    /// 🪧️ A history-edit reference chip names a frame by its kind, content and page ([`layout_entity_label`]).
    fn entity_label(snapshot: &LayoutSnapshot, kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        layout_entity_label(snapshot, kinds, id)
    }

    /// 👥️ Grants retained one-item preparation to the presence the page turns, canvas gestures and transforms share.
    fn build_presence_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Presence, Self::PresenceMutation>>> {
        Some(semio_plugin::cold_transient_preparation_factory::<Self::Presence, Self::PresenceMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    /// 🪆️ A command that gives a page its own Drawing publishes the parent mutation and the child in one group.
    fn owned_mutation_batch_birth_bytes() -> Option<usize> {
        Some(store::MemberStoreOwnedBatch::scaffold_byte_demand::<LayoutMutation>())
    }

    fn admit_owned_mutation_batch(values: &mut Option<Vec<LayoutMutation>>, grant: semio_plugin::__value::retained_clone::RetainedCloneGrant) -> Result<Option<(store::MemberStoreOwnedBatch, semio_plugin::__value::RetainedCloneProgress)>, semio_plugin::__value::ValueError> {
        store::MemberStoreOwnedBatch::admit(values, grant)
    }

    /// 🧾️ Issues the Layout mutation and sparse diff under the host’s original document authority.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::cold_mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn document_store_owners_source_demands() -> Result<semio_plugin::__value::RetirementDemand, semio_plugin::__value::ValueError> {
        store::os_store::document_store_owners::bounded_artifact_store_owners_shared_semantic_source_demands::<Self::Snapshot, Self::Mutation, LayoutDocumentPreparation>(semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0)
    }

    /// 🧬️ Installs the one native semantic producer that publication and history replay share.
    fn build_document_store_owners(
        grant: semio_plugin::__value::retained_clone::RetainedCloneGrant,
    ) -> Option<Result<
        (store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_plugin::__value::retained_clone::RetainedCloneProgress),
        store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>,
    >> {
        Some(store::os_store::document_store_owners::bounded_artifact_store_owners_with_shared_semantic_preparation(grant, semio_plugin::__value::retained_clone::RetainedCloneBirthDemand { capacity_bytes: 0, depth: 0 }, 0, LayoutDocumentPreparation::default))
    }

    /// ⚙️ Grants retained one-item config preparation to the app config's `setTransformHandle` writes.
    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(store::snapshot_clone_preparation::config_apply_preparation_factory::<LayoutConfig, LayoutConfigMutation>())
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_artifact_layout_layout_editor_commands::config::schema::app_schema_descriptor())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        blueprint::config::register(registry)?;
        preview::config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        blueprint::transient::register(registry)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        layout_bounded_first_step_tool_proofs().into_iter().chain(image_picker::layout_image_picker_tool_proofs()).collect()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(LayoutRetainedCommandJobFactory::new(&controller))?;
        registry.register(LayoutFileJobFactory::new(&controller))?;
        registry.register(LayoutExportJobFactory::new(&controller))?;
        registry.register(LayoutMediaExportJobFactory::new(&controller))?;
        registry.register(image_picker::LayoutImagePickerFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let tool_id = original.command.command_id();
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "layout retained command does not match its exact registered tool").into());
        }
        if tool_id == image_picker::TOOL {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(
                request, output, cx, LayoutCommand::command_id, 8192, 1, false,
                |_| image_picker::LayoutImagePickerWork::default(),
            );
        }
        if tool_id == LAYOUT_DOCUMENT_FILE_TOOL {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, LayoutCommand::command_id, LAYOUT_FILE_RAW_BYTES, LAYOUT_RETAINED_WORK_ITEMS, false, |_| LayoutWindowWork::new(LAYOUT_DOCUMENT_FILE_TOOL));
        }
        if tool_id == LAYOUT_FILE_TOOL {
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, LayoutCommand::command_id, LAYOUT_FILE_RAW_BYTES, LAYOUT_RETAINED_WORK_ITEMS, false, |_| LayoutWindowWork::new(LAYOUT_FILE_TOOL));
        }
        if !LAYOUT_RETAINED_TOOL_IDS.contains(&tool_id) {
            let kind = match tool_id {
                "exportPng" => LayoutExportKind::Png,
                "exportSvg" => LayoutExportKind::Svg,
                "exportPdf" => LayoutExportKind::Pdf,
                "exportPackage" => LayoutExportKind::Package,
                "exportStep" => LayoutExportKind::Step,
                "exportIdml" => LayoutExportKind::Idml,
                "exportDxf" => LayoutExportKind::Dxf,
                "exportDwg" => LayoutExportKind::Dwg,
                "exportJson" => LayoutExportKind::Json,
                _ => return Ok(false),
            };
            return semio_plugin::retained_command::producer::admit_retained_tool_producer(
                request, output, cx, LayoutCommand::command_id,
                MAX_LAYOUT_EXPORT_COMMAND_RAW_BYTES, MAX_LAYOUT_EXPORT_DECODED_ITEMS,
                false, |inputs| export_tool_job::LayoutOriginalExportWork::new(kind, inputs.operation),
            );
        }
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, LayoutCommand::command_id, LAYOUT_RETAINED_RAW_BYTES, LAYOUT_RETAINED_WORK_ITEMS, false, |request| LayoutWindowWork::new(tool_id))
    }

    /// 🎞️ `import-media` is the only reserved route layout owns: every inbound `fields:in` delivery is
    /// routed through this builder (`dispatch_import_media` → `build_artifact_reserved_media_job`);
    /// `copy`/`cut`/`paste` stay on the framework's own reserved factories.
    fn build_reserved_tool_job(source:&mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_framework_job::OriginalConstructionAdmission,cx:&mut StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        if let Some(admitted) = semio_plugin::app::admit_editor_clipboard::<Self>(source, body, construction, cx)? { return Ok(admitted); }
        if body.is_some(){return semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>,LayoutImportJob>(source,body,construction,cx)}
        let request=source.as_ref().ok_or_else(||Fault::from("layout import requires its original request"))?;
        if request.tool_id.as_str() != LAYOUT_IMPORT_TOOL_ID {
            return Ok(false);
        }
        if !request.raw_wire.is_empty() {
            return Err(Fault::from("layout import-media admits a decoded media value, never a wire payload").into());
        }
        let Some(ArtifactReservedToolInput::Media { .. }) = request.input.as_ref() else {
            return Err(Fault::from("layout import-media requires media input").into());
        };
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>,LayoutImportJob>(source,body,construction,cx)
    }

    fn build_original_picker_job(source: &mut Option<ArtifactReservedToolJobRequest<EditorApp<Self>>>, body: &mut Option<Box<dyn semio_plugin::ArtifactReservedJob + Send>>, construction: &mut semio_framework_job::OriginalConstructionAdmission, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        if body.is_none() && !source.as_ref().is_some_and(|request| request.tool_id == LAYOUT_IMPORT_TOOL_ID && request.raw_wire.is_empty() && matches!(request.input, Some(ArtifactReservedToolInput::OriginalPicker { .. }))) {
            return Err(Fault::from("layout image import requires the original picker input").into());
        }
        semio_plugin::plugin_app_close_prelude::admit_reserved_work::<EditorApp<Self>,LayoutImportJob>(source,body,construction,cx)
    }

    fn build_media_export_job(request:&mut Option<ArtifactMediaExportJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_s_artifact_layout_layout_engine_export::LAYOUT_MEDIA_EXPORT_TOOL_ID;
        if request.as_ref().is_some_and(|input|input.port!="layout:out"||input.tool_id!=LAYOUT_MEDIA_EXPORT_TOOL_ID){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout producer requires its exact registered output port").into())}
        LayoutMediaExportJob::admit_original(request,body,construction,cx)
    }

    fn handle(
        command: &LayoutCommand,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, LayoutConfig>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<LayoutMutation, LayoutConfigMutation, Self::DraftMutation>, Fault> {
        if retained_command_factories::window_refuses(command.command_id(), retained_command_factories::addressed_window_kind(_view_state)) {
            return Err(retained_command_factories::blueprint_required_fault());
        }
        let gumball_verb = match command {
            LayoutCommand::TranslateSelection(payload) => Some(gumball::command_verb(payload.verb())),
            LayoutCommand::RotateSelection(payload) => Some(gumball::command_verb(payload.verb())),
            LayoutCommand::ScaleSelection(payload) => Some(gumball::command_verb(payload.verb())),
            LayoutCommand::StreamTranslateSelection(payload) => Some(gumball::LayoutGumballVerb { phase: Some("stream"), ..payload.verb() }),
            LayoutCommand::StreamRotateSelection(payload) => Some(gumball::LayoutGumballVerb { phase: Some("stream"), ..payload.verb() }),
            LayoutCommand::StreamScaleSelection(payload) => Some(gumball::LayoutGumballVerb { phase: Some("stream"), ..payload.verb() }),
            LayoutCommand::AbortTransform(payload) => Some(gumball::LayoutGumballVerb { phase: Some("abort"), ..payload.verb() }),
            _ => None,
        };
        let mut emit = match (command, gumball_verb) {
            (_, Some(verb)) => gumball::transform(verb, doc, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids, None, None, _view_state.map(|view| layout_labels(view).frames_locked.as_str()))?.emit,
            (LayoutCommand::DeleteSelection(payload), None) => delete_selection::apply(payload, doc, cfg, interaction)?,
            (LayoutCommand::DuplicateSelection(_), None) => {
                let operation = doc.operation()?;
                duplicate_selection::apply(doc.snapshot, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids, None, |id| operation.entity_id("frame", &format!("duplicate-selection:{id}")))?.0.emit(_view_state.map(|view| layout_labels(view).frames_skipped.as_str()))
            }
            (LayoutCommand::GroupSelection(payload), None) => {
                use semio_s_artifact_layout_layout_editor_commands::group_selection;
                let operation = doc.operation()?;
                let selection = interaction.selection(LAYOUT_INTERACTION_ELEMENTS);
                group_selection::group(doc.snapshot, group_selection::targeted(&payload.ids, &selection.ids), |page| operation.entity_id("group", &format!("group-selection:{page}")))?.emit(None)
            }
            _ => match retained_command_factories::arrangement(command, doc.snapshot, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids, semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(cfg.window), _view_state) {
                Some(arranged) => arranged?,
                None => retained_command_factories::dispatch_from_window(command, doc, cfg)?,
            },
        };
        if let (LayoutCommand::FocusPreflightIssue(payload), Some(view)) = (command, _view_state) {
            emit.window_config_mutations.extend(focus_preflight_issue::frame_in_blueprint_windows(payload, doc.snapshot, view, semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::zoom::framing_revision(cfg.window.and_then(semio_s_artifact_layout_layout_editor_commands::canvas::window_framing_revision).unwrap_or_default(), doc.operation_optional(), payload.object_id.as_deref().unwrap_or("focusPreflightIssue"))));
        }
        Ok(emit)
    }

    //#region 🔖️Media
    /// 🎞️ `document:out` is the bounded document-pack batch recipe. Interactive `layout:out`
    /// is intercepted by the exact registered media-export factory before this reducer is reached;
    /// direct reducer reachability therefore fails closed instead of completing an export inline.
    fn export_media(port: &str, doc: &ArtifactView<'_, LayoutSnapshot>) -> Result<Media, MediaError> {
        match port {
            "artifact:out" => {
                let bytes = pack::snapshot::ArtifactPack::encode_pack(doc.snapshot);
                Ok(Media { media_type: MediaType { class: MediaClass::TwoD, form: MediaForm::Vector }, payload: MediaPayload::Structured { schema: semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA.into(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
            }
            "layout:out" => Err(MediaError::NotImplemented),
            _ => Err(MediaError::NotImplemented),
        }
    }

    /// 🎞️ WORKFLOWS-END-TO-END-TYPED-PORTS port recipe: `fields:in` binds the incoming `form.dictionary`
    /// values into `LayoutSnapshot::data_fields` — layout has no existing text-interpolation/
    /// field-binding concept for frames/stories yet, so this stores the dictionary verbatim as a new
    /// named data source (see `crate::LayoutSnapshot::data_fields`'s doc) rather
    /// than wiring it into rendering today.
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, LayoutSnapshot>) -> Result<Emit<LayoutMutation, LayoutConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "artifact:in" => {
                let document = match &media.payload {
                    MediaPayload::Structured { schema, json } if schema == semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA => {
                        let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?;
                        <LayoutSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?
                    },
                    MediaPayload::Intrinsic { schema, value } if schema == semio_s_artifact_layout_layout_model::LAYOUT_DOCUMENT_SCHEMA => {
                        <LayoutSnapshot as semio_framework_value::FromValue>::from_value(value.clone()).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?
                    },
                    _ => return Err(MediaError::Payload(port.into(), "artifact:in requires a composed native layout snapshot".into())),
                };
                Ok(Emit::mutations(vec![LayoutMutation::ReplaceDocument(semio_s_artifact_layout_layout_mutations_content::replace_document::ReplaceDocument { document })]))
            },
            "fields:in" => {
                let MediaPayload::Intrinsic {schema,value}= &media.payload else{return Err(MediaError::Payload(port.to_string(),"fields:in requires an intrinsic form dictionary".into()))};
                if schema!="form.dictionary"{return Err(MediaError::Payload(port.to_string(),"fields:in requires the declared form.dictionary schema".into()))}
                let mut callback=|_|true;let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(usize::MAX,&mut callback);
                let dictionary=semio_framework_value_dictionary::QuestionDictionary::from_intrinsic_controlled(value,&mut control).map_err(|error|MediaError::Payload(port.to_string(),error.into_message()))?;
                Ok(Emit::mutations(vec![LayoutMutation::ChangeDataFields(ChangeDataFields {new_fields:Some(dictionary)})]))
            }
            _ => Err(MediaError::NotImplemented),
        }
    }
    //#endregion 🔖️Media

    fn render(body_key: &str, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, cfg, view_state, &LayoutWindowTransient::default(), &LayoutInteractionSnapshot::default())
    }

    fn window_measures(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let kind = view_state.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str());
        if !matches!(kind, Some(LAYOUT_PLAY_WINDOW_BLUEPRINT | semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW)) {
            return HashMap::new();
        }
        let page_id = semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(cfg.window);
        let Some(selected) = semio_s_artifact_layout_layout_editor_commands::canvas::page_or_first(doc.snapshot, page_id) else { return HashMap::new() };
        let items = doc.snapshot.pages.iter().map(|page| semio_plugin::MeasureSelectItem {
            id: format!("layout-page-{}", page.id),
            value: page.id.clone(),
            label: page.name.clone(),
        }).collect();
        let mut measures = vec![semio_plugin::WindowMeasure::Select {
            id: "page".into(),
            label: Some(layout_labels(view_state).page.as_str().into()),
            value: selected.id.clone(),
            items,
            on_change: ActionDescriptor { controller_id: LAYOUT_PLAY_APP_ID.into(), action: "setActivePage".into(), args: None },
        }];
        if kind == Some(LAYOUT_PLAY_WINDOW_BLUEPRINT) {
            measures.extend(blueprint::options::measures(&blueprint::config::current(cfg), view_state.locale));
        }
        HashMap::from([(window_id.to_owned(), measures)])
    }

    fn tool_measures(_doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        use semio_s_artifact_layout_layout_editor_commands::modes::edit::tools::transform;
        HashMap::from([(transform::TOOL_ID.to_owned(), transform::measures(cfg.snapshot, view_state.locale))])
    }

    fn window_engagements(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, LayoutConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, WindowEngagement> {
        let labels = layout_labels(view_state);
        let Some(window_id) = view_state.window_id.clone() else { return HashMap::new() };
        let mut engagement = layout_window_engagement(doc.snapshot, semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(cfg.window), "window", labels);
        activity_panel::engage(&mut engagement, doc.operations(), LAYOUT_PLAY_APP_ID, view_state.locale);
        HashMap::from([(window_id, engagement)])
    }

    type RenderWork=semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork;
    fn operation_progress_scope() -> semio_plugin::kernel::UiDirtyScope { activity_panel::progress_scope() }

    fn uses_render_work(body_key:&str)->bool{matches!(body_key,LAYOUT_PLAY_BODY_BLUEPRINT|LAYOUT_PLAY_BODY_PREVIEW)}
    fn begin_render_work(_body_key:&str,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Self::RenderWork>,semio_framework_job::OriginalTurnFailure>{let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Self::RenderWork>(),depth:1,..Default::default()};if cx.should_yield()||cx.is_cancelled()||!cx.retained_work_can_enter(demand){return Ok(None);}let work=semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork::new();cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(Some(work))}
    fn mounted_job_prepare_snapshot_read(_operation: semio_plugin::AppRenderOperationContext, snapshot: &Self::Snapshot, _windows: &semio_plugin::WindowConfigOwnerRegistry, _view: Option<&semio_plugin::ViewModel>, _grant: semio_framework_value::RetainedCloneGrant) -> semio_plugin::MountedSnapshotReadPreparation {
        semio_plugin::MountedSnapshotReadPreparation { ready: snapshot.references_drawing(), ..Default::default() }
    }

    fn render_work_demand(work:&Self::RenderWork,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{work.demand(maximum_body_bytes)}
    fn render_with_work_context(work:&mut Self::RenderWork,_owner:&semio_plugin::ArtifactInstanceOperationOwnerHandle,body_key:&str,_source:&std::sync::Arc<LayoutSnapshot>,doc:&ArtifactView<'_,LayoutSnapshot>,cfg:&ConfigView<'_,LayoutConfig>,view_state:&semio_plugin::ViewModel,transient:&semio_plugin::TransientView<'_,semio_plugin::NoTransient>,interaction:&InteractionView<'_>,cx:&mut semio_framework_job::StepContext<'_>)->semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree>{
        if cx.should_yield()||cx.is_cancelled(){return Ok(None);}
        let blueprint=body_key==LAYOUT_PLAY_BODY_BLUEPRINT;
        if work.needs_inputs(){
            let prepared=if blueprint{
                let config=blueprint::config::current(cfg);
                let window_transient=blueprint::transient::current(transient);let notice=window_transient.export_report.as_deref().map(|report|report.lines(view_state.locale)).unwrap_or_default();
                semio_s_artifact_layout_layout_editor_commands::canvas::prepare_render_work(work,doc.snapshot,cfg.snapshot,&semio_s_artifact_layout_layout_editor_commands::canvas::CanvasWindow{notice:&notice,..config.canvas()},Some(&window_transient),&LayoutInteractionSnapshot::from_interaction(interaction).in_locale(view_state.locale),canvas_mode(view_state))
            }else{
                let config=preview::config::current(cfg);
                semio_s_artifact_layout_layout_editor_commands::canvas::prepare_render_work(work,doc.snapshot,cfg.snapshot,&config.canvas(),None,&LayoutInteractionSnapshot::from_interaction(interaction).in_locale(view_state.locale),canvas_mode(view_state))
            };
            prepared.map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"layout original render preparation failed"))?;
            cx.consume_fuel(1);
            return Ok(None);
        }
        if !work.advance(doc.snapshot,Some(doc),cx)?{return Ok(None);}
        let (surface,name)=if blueprint{(blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT,blueprint::canvas_name(view_state.locale))}else{(LAYOUT_PLAY_SURFACE_PREVIEW,preview::canvas_name(view_state.locale))};
        cards::assign_refresh(doc.render_operation().map_or(0,|operation|operation.app_instance_id));
        work.take_tree(surface,name).map(Some).map_err(Into::into)
    }

    fn mounted_ui_refresh_pending(instance_id:u32)->bool{cards::refresh_pending(instance_id)}
    fn take_mounted_ui_refresh(instance_id:u32)->bool{cards::take_refresh(instance_id)}


    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, LayoutConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        Self::render_body(body_key, doc, cfg, view_state, &blueprint::transient::current(transient), &LayoutInteractionSnapshot::from_interaction(interaction))

        })();
        cards::assign_refresh(doc.render_operation().map_or(0, |operation| operation.app_instance_id));
        rendered.map(Some).map_err(Into::into)
        }

    fn context_menu(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, LayoutConfig>,
        view_state: &semio_plugin::ViewModel,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        layout_context_menu_items(registry, doc.snapshot, layout_labels(view_state), view_state, semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(cfg.window), request.surface.as_ref(), &[])
    }

    fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, LayoutConfig>,
        view_state: &semio_plugin::ViewModel,
        interaction: &InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        let fallback = LayoutInteractionSnapshot::from_interaction(interaction).ids;
        layout_context_menu_items(registry, doc.snapshot, layout_labels(view_state), view_state, semio_s_artifact_layout_layout_editor_commands::canvas::window_page_id(cfg.window), request.surface.as_ref(), &fallback)
    }
}
//#endregion 🔖️LayoutPlayApp

#[cfg(test)]
#[path = "🧪️tests/🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
