//! 🕹️ Layout play app: the editor app record, its default and constructor and the `ArtifactEditor` implementation with the dispatch, render, media and history hooks. See [`super`].

use super::*;

/// 🧭️ Each render keeps its original preparation and child source owners until retirement.
#[derive(semio_framework_value::RetireOwned)]
pub enum LayoutPanelRenderWork {
    Canvas(semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork),
    Inspection(inspection_panel::drawing_work::LayoutInspectorWork),
}
impl LayoutPanelRenderWork {
    fn demand(&self, body: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        match self { Self::Canvas(work) => work.demand(body), Self::Inspection(work) => work.demand(body) }
    }
}


//#region 🔖️LayoutPlayApp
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

impl LayoutPlayApp {
    fn render_body(
        body_key: &str,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &LayoutWindowTransient,
        interaction: &LayoutInteractionSnapshot,
    ) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        let document = doc.snapshot;
        let mut config = blueprint::config::current(cfg);
        if body_key == LAYOUT_PLAY_BODY_BLUEPRINT {
            if let Some(utility) = view_state.active_utility_id.as_deref().filter(|utility| !utility.is_empty()) {
                config.active_utility = utility.to_string();
            }
        }
        let labels = layout_labels(view_state);
        match body_key {
            LAYOUT_PLAY_BODY_BLUEPRINT => blueprint::render(document, &config, transient, interaction, view_state.locale),
            LAYOUT_PLAY_BODY_PREVIEW => preview::render(document, &config, transient, interaction, view_state.locale),
            LAYOUT_PLAY_BODY_ARTIFACT => document_panel::render(document, &config, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_ARTIFACT)),
            LAYOUT_PLAY_BODY_CATALOGUE => catalogue_panel::render(&document.links, doc.parent_document_id(), &config.active_page_id, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_CATALOGUE)),
            LAYOUT_PLAY_BODY_INSPECTION => inspection_panel::render(document, &config, interaction, labels, &semio_plugin::TreeWindows::for_body(view_state, LAYOUT_PLAY_BODY_INSPECTION)),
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
        static NOTICES: std::sync::OnceLock<[(&'static str, LocalizedLabel); 1]> = std::sync::OnceLock::new();
        NOTICES.get_or_init(|| [(
            PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE,
            LocalizedLabel::native(
                "A linked original asset is unavailable for packaging.",
                "Eine verknüpfte Originaldatei ist für die Paketerstellung nicht verfügbar.",
            ),
        )])
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        vec![
            semio_s_artifact_layout_layout_examples::demo::source(),
            semio_s_artifact_layout_layout_examples::linked_asset::source(),
        ]
    }
    type Members = semio_s_artifact_layout_layout_host::LayoutDrawingMembers;
    type Snapshot = LayoutSnapshot;
    type Mutation = LayoutMutation;
    type Config = NoConfig;
    type ConfigMutation = NoConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_plugin::NoPresence;
    type PresenceMutation = semio_plugin::NoPresenceMutation;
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

    fn copy_fragment(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        clipboard::copy(doc.snapshot, &page.id, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids)
    }

    fn cut_fragment(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Result<semio_plugin::kernel::ClipboardFragment, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        let ids = clipboard::editable_selection(doc.snapshot, &page.id, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids)?;
        clipboard::copy(doc.snapshot, &page.id, &ids)
    }

    fn cut_operations(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, interaction: &InteractionView<'_>) -> Vec<LayoutMutation> {
        let Ok(page) = clipboard::window_page(doc.snapshot, cfg.window) else { return Vec::new() };
        let Ok(ids) = clipboard::editable_selection(doc.snapshot, &page.id, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids) else { return Vec::new() };
        delete_selection::apply_frame_ids(doc, &ids).map(|emit| emit.artifact_mutations).unwrap_or_default()
    }

    fn paste_emit(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, fragment: &semio_plugin::kernel::ClipboardFragment, placement: &semio_plugin::kernel::PastePlacement) -> Result<Emit<LayoutMutation, NoConfigMutation, Self::DraftMutation>, semio_plugin::kernel::ClipboardError> {
        let page = clipboard::window_page(doc.snapshot, cfg.window)?;
        let operation = doc.operation().map_err(semio_plugin::kernel::ClipboardError::Refused)?;
        clipboard::paste(doc.snapshot, &page.id, fragment, placement, operation).map(Emit::mutations)
    }

    /// 🏷️ Supplied wholesale by `app_commands!`'s generated `command_id()`.
    fn command_id(command: &LayoutCommand) -> &'static str {
        command.command_id()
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
        let bytes=match event{semio_plugin::HostEvent::WindowBlurred{..}=>9,semio_plugin::HostEvent::PointerCaptureLost{..}=>16,semio_plugin::HostEvent::UtilityChanged{..}|semio_plugin::HostEvent::Retiring{..}=>12,semio_plugin::HostEvent::TimeTravelFrozen{..}=>11,semio_plugin::HostEvent::BaseMoved{..}=>14};
        let header=std::mem::size_of::<Self::Command>();Some(semio_framework_value::RetirementDemand{copy_bytes:header.saturating_mul(2).saturating_add(bytes),capacity_bytes:header.saturating_add(bytes),depth:1,..Default::default()})
    }

    fn host_event(event: &semio_plugin::HostEvent) -> Option<Self::Command> {
        use semio_plugin::HostEvent;
        use semio_framework_tool_machine::ToolAbortReason;
        let reason = match event {
            HostEvent::WindowBlurred { .. } => ToolAbortReason::Blur,
            HostEvent::PointerCaptureLost { .. } => ToolAbortReason::CaptureLost,
            HostEvent::UtilityChanged { .. } | HostEvent::Retiring { .. } => ToolAbortReason::Retired,
            HostEvent::TimeTravelFrozen { .. } => ToolAbortReason::Frozen,
            HostEvent::BaseMoved { .. } => ToolAbortReason::BaseMoved,
        };
        Some(LayoutCommand::AbortTransform(gumball::TranslateSelection { ids: Vec::new(), dx: 0.0, dy: 0.0, phase: Some("abort".into()), reason: Some(reason.as_str().into()) }))
    }

    /// 🪧️ A history-edit reference chip names a frame by its kind, content and page ([`layout_entity_label`]).
    fn entity_label(snapshot: &LayoutSnapshot, kinds: &[String], id: &str) -> Option<LocalizedLabel> {
        layout_entity_label(snapshot, kinds, id)
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::no_transient_local_root_retirement_factory())
    }

    /// 🧾️ Issues the Layout mutation and sparse diff under the host’s original document authority.
    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(store::mutation_apply_preparation_factory::<Self::Snapshot, Self::Mutation>())
    }

    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        blueprint::config::register(registry)
    }

    fn register_window_transient_owners(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
        blueprint::transient::register(registry)
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        layout_bounded_first_step_tool_proofs()
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(LayoutRetainedCommandJobFactory::new(&controller))?;
        registry.register(LayoutExportJobFactory::new(&controller))?;
        registry.register(LayoutMediaExportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let tool_id = original.command.command_id();
        if tool_id != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "layout retained command does not match its exact registered tool").into());
        }
        if !LAYOUT_RETAINED_TOOL_IDS.contains(&tool_id) {
            let kind = match tool_id {
                "exportPng" => LayoutExportKind::Png,
                "exportSvg" => LayoutExportKind::Svg,
                "exportPdf" => LayoutExportKind::Pdf,
                "exportPackage" => LayoutExportKind::Package,
                "exportStep" => LayoutExportKind::Step,
                "exportIdml" => LayoutExportKind::Idml,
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

    fn build_media_export_job(request:&mut Option<ArtifactMediaExportJobRequest<EditorApp<Self>>>,body:&mut Option<Box<dyn semio_plugin::ArtifactReservedJob+Send>>,construction:&mut semio_plugin::MediaConstruction,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
        use semio_s_artifact_layout_layout_engine_export::LAYOUT_MEDIA_EXPORT_TOOL_ID;
        if request.as_ref().is_some_and(|input|input.port!="layout:out"||input.tool_id!=LAYOUT_MEDIA_EXPORT_TOOL_ID){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated,"layout producer requires its exact registered output port").into())}
        LayoutMediaExportJob::admit_original(request,body,construction,cx)
    }

    fn handle(
        command: &LayoutCommand,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        interaction: &InteractionView<'_>,
        _view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<LayoutMutation, NoConfigMutation, Self::DraftMutation>, Fault> {
        if retained_command_factories::requires_blueprint_canvas(command) && !blueprint::owns_addressed_window(_view_state) {
            return Ok(Emit::default());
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
            (_, Some(verb)) => gumball::transform(verb, doc, cfg, &interaction.selection(LAYOUT_INTERACTION_ELEMENTS).ids, None, _view_state.map(|view| layout_labels(view).frames_locked.as_str())).emit,
            (LayoutCommand::DeleteSelection(payload), None) => delete_selection::apply(payload, doc, cfg, interaction)?,
            _ => command.dispatch(doc, cfg)?,
        };
        if matches!(command, LayoutCommand::AddPage(_) | LayoutCommand::CanvasDrop(_)) {
            if let (Some(view), Some(page_id)) = (_view_state, add_page::created_page_id(&emit.artifact_mutations)) {
                let mut config = blueprint::config::current(cfg);
                config.active_page_id = page_id.to_owned();
                emit.window_config_mutations.push(blueprint::config::addressed(view, config)?);
            }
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
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, LayoutSnapshot>) -> Result<Emit<LayoutMutation, NoConfigMutation, Self::DraftMutation>, MediaError> {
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

    fn render(body_key: &str, doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        Self::render_body(body_key, doc, cfg, view_state, &LayoutWindowTransient::default(), &LayoutInteractionSnapshot::default())
    }

    fn window_measures(doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<semio_plugin::WindowMeasure>> {
        let Some(window_id) = view_state.window_id.as_deref() else { return HashMap::new() };
        let kind = view_state.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str());
        if !matches!(kind, Some(LAYOUT_PLAY_WINDOW_BLUEPRINT | semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::preview::LAYOUT_PLAY_WINDOW_PREVIEW)) {
            return HashMap::new();
        }
        let config = blueprint::config::current(cfg);
        let Some(selected) = doc.snapshot.pages.iter().find(|page| page.id == config.active_page_id).or_else(|| doc.snapshot.pages.first()) else { return HashMap::new() };
        let items = doc.snapshot.pages.iter().map(|page| semio_plugin::MeasureSelectItem {
            id: format!("layout-page-{}", page.id),
            value: page.id.clone(),
            label: page.name.clone(),
        }).collect();
        let measure = semio_plugin::WindowMeasure::Select {
            id: "page".into(),
            label: Some(layout_labels(view_state).page.as_str().into()),
            value: selected.id.clone(),
            items,
            on_change: ActionDescriptor { controller_id: LAYOUT_PLAY_APP_ID.into(), action: "setActivePage".into(), args: None },
        };
        HashMap::from([(window_id.to_owned(), vec![measure])])
    }

    fn window_engagements(_doc: &ArtifactView<'_, LayoutSnapshot>, cfg: &ConfigView<'_, NoConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, WindowEngagement> {
        let config = blueprint::config::current(cfg);
        let labels = layout_labels(view_state);
        let Some(window_id) = view_state.window_id.clone() else { return HashMap::new() };
        HashMap::from([(window_id, layout_window_engagement(&config, "window", labels))])
    }

    type RenderWork=LayoutPanelRenderWork;
    fn uses_render_work(body_key:&str)->bool{matches!(body_key,LAYOUT_PLAY_BODY_BLUEPRINT|LAYOUT_PLAY_BODY_PREVIEW|LAYOUT_PLAY_BODY_INSPECTION)}
    fn begin_render_work(body_key:&str,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<Self::RenderWork>,semio_framework_job::OriginalTurnFailure>{let demand=semio_framework_value::RetirementDemand{copy_bytes:std::mem::size_of::<Self::RenderWork>(),depth:1,..Default::default()};if cx.should_yield()||cx.is_cancelled()||!cx.retained_work_can_enter(demand){return Ok(None);}let work=if body_key==LAYOUT_PLAY_BODY_INSPECTION{LayoutPanelRenderWork::Inspection(inspection_panel::drawing_work::LayoutInspectorWork::new())}else{LayoutPanelRenderWork::Canvas(semio_s_artifact_layout_layout_engine::render_work::LayoutRenderWork::new())};cx.consume_retained(semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()})?;cx.consume_fuel(1);Ok(Some(work))}
    fn render_work_demand(work:&Self::RenderWork,maximum_body_bytes:usize)->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{work.demand(maximum_body_bytes)}
    fn render_with_work_context(work:&mut Self::RenderWork,_owner:&semio_plugin::ArtifactInstanceOperationOwnerHandle,body_key:&str,_source:&std::sync::Arc<LayoutSnapshot>,doc:&ArtifactView<'_,LayoutSnapshot>,cfg:&ConfigView<'_,NoConfig>,view_state:&semio_plugin::ViewModel,transient:&semio_plugin::TransientView<'_,semio_plugin::NoTransient>,interaction:&InteractionView<'_>,cx:&mut semio_framework_job::StepContext<'_>)->semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree>{
        match work {
            LayoutPanelRenderWork::Inspection(work) => {
                let config=blueprint::config::current(cfg);
                if !work.advance(doc,&config,cx)? { return Ok(None); }
                work.render(doc.snapshot,&config,&LayoutInteractionSnapshot::from_interaction(interaction),layout_labels(view_state),&semio_plugin::TreeWindows::for_body(view_state,LAYOUT_PLAY_BODY_INSPECTION)).map(semio_plugin::built_to_component_tree).map(Some).map_err(Into::into)
            }
            LayoutPanelRenderWork::Canvas(work) => {if cx.should_yield()||cx.is_cancelled(){return Ok(None);}if work.needs_inputs(){let mut config=blueprint::config::current(cfg);if body_key==LAYOUT_PLAY_BODY_BLUEPRINT{if let Some(utility)=view_state.active_utility_id.as_deref().filter(|utility|!utility.is_empty()){config.active_utility=utility.to_string();}}semio_s_artifact_layout_layout_editor_commands::canvas::prepare_render_work(work,doc.snapshot,&config,&blueprint::transient::current(transient),&LayoutInteractionSnapshot::from_interaction(interaction),body_key==LAYOUT_PLAY_BODY_BLUEPRINT).map_err(|_|semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvalidValue,"layout original render preparation failed"))?;cx.consume_fuel(1);return Ok(None);}if !work.advance(doc.snapshot,Some(doc),cx)?{return Ok(None);}let (surface, name) = if body_key == LAYOUT_PLAY_BODY_BLUEPRINT { (blueprint::LAYOUT_PLAY_SURFACE_BLUEPRINT, blueprint::canvas_name(view_state.locale)) } else { (LAYOUT_PLAY_SURFACE_PREVIEW, preview::canvas_name(view_state.locale)) }; work.take_tree(surface, name).map(Some).map_err(Into::into)}
        }
    }


    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, semio_plugin::NoTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        Self::render_body(body_key, doc, cfg, view_state, &blueprint::transient::current(transient), &LayoutInteractionSnapshot::from_interaction(interaction))

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn context_menu(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        layout_context_menu_items(registry, doc.snapshot, layout_labels(view_state), view_state, &blueprint::config::current(cfg).active_page_id, request.surface.as_ref(), &[])
    }

    fn context_menu_with_request_context(
        request: &ContextMenuRequest,
        doc: &ArtifactView<'_, LayoutSnapshot>,
        cfg: &ConfigView<'_, NoConfig>,
        view_state: &semio_plugin::ViewModel,
        interaction: &InteractionView<'_>,
        registry: &AppActionRegistry,
    ) -> Vec<ContextMenuItemSpec> {
        let fallback = LayoutInteractionSnapshot::from_interaction(interaction).ids;
        layout_context_menu_items(registry, doc.snapshot, layout_labels(view_state), view_state, &blueprint::config::current(cfg).active_page_id, request.surface.as_ref(), &fallback)
    }
}
//#endregion 🔖️LayoutPlayApp
