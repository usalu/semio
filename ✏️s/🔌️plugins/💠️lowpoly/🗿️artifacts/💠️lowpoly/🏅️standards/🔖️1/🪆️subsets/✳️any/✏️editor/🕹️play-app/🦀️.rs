//! 🕹️ Lowpoly play app: the `LowpolyPlayApp` editor with its media export, its render and the `ArtifactEditor` implementation.

use super::*;

#[path = "🖱️context-menu/🦀️.rs"]
mod context_menu;
#[path = "👁️operation-preview/🦀️.rs"]
mod operation_preview;
#[path = "../📚️examples/🌱️empty-state/🦀️.rs"]
mod empty_state;
use semio_framework_2d_compute::EngineHandles;
use edit::windows::model::LOWPOLY_PLAY_BODY_MAIN;
use semio_s_artifact_lowpoly_lowpoly_modes::editor::lowpoly::modes::paint::windows::uv::LOWPOLY_PLAY_BODY_UV;
use semio_s_artifact_lowpoly_lowpoly_panels::document::LOWPOLY_PLAY_BODY_ARTIFACT;
use semio_s_artifact_lowpoly_lowpoly_panels::inspection::LOWPOLY_PLAY_BODY_INSPECTION;
use semio_s_artifact_lowpoly_lowpoly_panels::catalogue::LOWPOLY_PLAY_BODY_CATALOGUE;
use semio_s_artifact_lowpoly_lowpoly_panels::layers::LOWPOLY_PLAY_BODY_LAYERS;
use semio_s_artifact_lowpoly_lowpoly_kit::reset_document_effect;
use semio_s_artifact_lowpoly_lowpoly_modes::lowpoly_window_engagement;
use semio_s_artifact_lowpoly_lowpoly_modes::lowpoly_window_engagement_with_selection;
use semio_s_artifact_lowpoly_lowpoly_modes::lowpoly_window_measures;
use semio_s_artifact_lowpoly_lowpoly_commands::object::clipboard;

fn lowpoly_export_media(port: &str, doc: &ArtifactView<'_, LowpolySnapshot>) -> Result<Media, MediaError> {
    match port {
        "mesh:out" => {
            let mesh = semio_s_artifact_lowpoly_lowpoly_engine::lowpoly_mesh_from_document(doc.snapshot).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?;
            let mesh_document = semio_s_artifact_lowpoly_lowpoly_model::mesh_document_value(&mesh);
            let json = semio_framework_pack_json::to_json_string(&mesh_document);
            Ok(Media { media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh }, payload: MediaPayload::Structured { schema: "mesh.document".into(), json } })
        }
        "artifact:out" => {
            let media_type = LowpolyPlayApp::io().map_or(MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh }, |io| io.artifact_media_type);
            let bytes = doc.snapshot.encode_pack();
            Ok(Media { media_type, payload: MediaPayload::Structured { schema: LOWPOLY_DOCUMENT_SCHEMA.to_string(), json: store::pack_rt::pack_value_to_base64(&bytes) } })
        }
        _ => Err(MediaError::NotImplemented),
    }
}

/// 🎛️ Resolve the addressed window utility before the app tool, preserving an empty selection.
pub(crate) fn active_control(view: &semio_plugin::ViewModel) -> &str {
    view.window_input().unwrap_or_default()
}

fn lowpoly_render(
    body_key: &str,
    doc: &ArtifactView<'_, LowpolySnapshot>,
    cfg: &ConfigView<'_, LowpolyConfig>,
    view_state: &semio_plugin::ViewModel,
    scratch: &mut LowpolyScratch,
    interaction: Option<&InteractionView<'_>>,
) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
    let config = cfg.snapshot;
    let drawn = semio_s_artifact_lowpoly_lowpoly_view::visible_snapshot(doc.snapshot, config);
    let committed = drawn.as_ref();
    let dragged = matches!(body_key, LOWPOLY_PLAY_BODY_MAIN | LOWPOLY_PLAY_BODY_UV).then(|| scratch.uv_preview(committed)).flatten();
    let projection = dragged.as_ref().unwrap_or(committed);
    let empty_domain_selection = protocol::DomainSelection::default();
    let domain_selection = interaction.map_or(&empty_domain_selection, |interaction| interaction.selection(MESH_INTERACTION_DOMAIN));
    let world_selection = semio_s_artifact_lowpoly_lowpoly_view::world_selection_with_hover(projection, config, domain_selection, interaction.and_then(|interaction| interaction.active_granularity(MESH_INTERACTION_DOMAIN)), interaction.map(|interaction| interaction.hover(MESH_INTERACTION_DOMAIN, "pointer")));
    let selected_object = semio_s_artifact_lowpoly_lowpoly_view::selection_object_id(projection, domain_selection);
    let focused = selected_object.clone().filter(|id| *id != config.active_object_id).map(|active_object_id| LowpolyConfig { active_object_id, ..config.clone() });
    let config = focused.as_ref().unwrap_or(config);
    scratch.set_selection_object_id(selected_object);
    let labels = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels(view_state);
    let active_control = active_control(view_state);
    if matches!(body_key, LOWPOLY_PLAY_BODY_MAIN | LOWPOLY_PLAY_BODY_UV) {
        scratch.refresh_texture_cache(projection);
    }
    let texture_cache = scratch.textures();
    let view = LowpolyView { snapshot: projection, config };
    let loaded_snapshot = if body_key == LOWPOLY_PLAY_BODY_ARTIFACT { doc.snapshot } else { projection };
    let loaded = matches!(body_key, LOWPOLY_PLAY_BODY_MAIN | LOWPOLY_PLAY_BODY_ARTIFACT).then(|| semio_s_artifact_lowpoly_lowpoly_view::build_doc(loaded_snapshot, config, scratch)).flatten();
    let node = match body_key {
        LOWPOLY_PLAY_BODY_MAIN if doc.snapshot.objects.is_empty() => empty_state::render(labels),
        LOWPOLY_PLAY_BODY_MAIN => {
            let shown = operation_preview::of(projection, config, &world_selection);
            let view = shown.document.as_ref().map_or(view, |document| LowpolyView { snapshot: document, config });
            let lines = with_seams(shown.lines, view.snapshot);
            edit::windows::model::render(view, loaded.as_ref(), active_control, &shown.selection, labels, lines, &crate::model_window_config::current(cfg.window).camera())
        }
        LOWPOLY_PLAY_BODY_UV => {
            let local = crate::uv_window_config::current(cfg.window);
            let settings = local.settings();
            let window = view_state.window_id.clone().unwrap_or_default();
            let object = projection.objects.iter().find(|object| object.id == world_selection.active_object_id);
            let mesh = object.and_then(|object| semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(object).ok()).map(|mesh| {
                let chosen = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection { mode: world_selection.granularity.clone(), ids: world_selection.component_ids.clone(), ..Default::default() };
                let typed = uv::transform_uv::pending(&settings).and_then(|pending| uv::transform_uv::transformed(&mesh.halfedge, &mesh_edit::component_selection(&chosen), config, &pending).ok());
                typed.map_or_else(|| std::sync::Arc::clone(&mesh.halfedge), std::sync::Arc::new)
            });
            paint_mode::windows::uv::render(
                &paint_mode::windows::uv::UvWindow {
                    settings: &settings,
                    camera: local.has_camera.then_some([local.camera_x, local.camera_y, local.zoom]),
                    fit_revision: local.fit_revision,
                    mesh: mesh.as_deref(),
                    granularity: &world_selection.granularity,
                    ids: &world_selection.component_ids,
                    utility: active_control,
                    marquee: scratch.uv_drag(&window).filter(|drag| matches!(drag.mode.as_str(), "uvSelect" | "uvLasso")).map(|drag| (drag.mode.as_str(), drag.path.as_slice())),
                    texture: object.and_then(|object| texture_cache.get(&object.id)).map(|texture| &**texture),
                },
                labels,
            )
        }
        LOWPOLY_PLAY_BODY_ARTIFACT => match &loaded {
            Some(loaded) => document_panel::render(LowpolyView { snapshot: doc.snapshot, config }, loaded, labels, &semio_plugin::TreeWindows::for_body(view_state, LOWPOLY_PLAY_BODY_ARTIFACT)),
            None => semio_plugin::built_text_node(labels.failed_model.into())
                .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "lowpoly document failed-load text admission failed")),
        },
        LOWPOLY_PLAY_BODY_CATALOGUE => catalogue_panel::render(labels, &semio_plugin::TreeWindows::for_body(view_state, LOWPOLY_PLAY_BODY_CATALOGUE)),
        LOWPOLY_PLAY_BODY_INSPECTION => inspection_panel::render(view, active_control, labels, &semio_plugin::TreeWindows::for_body(view_state, LOWPOLY_PLAY_BODY_INSPECTION)),
        LOWPOLY_PLAY_BODY_LAYERS => layers_panel::render(view, labels, &semio_plugin::TreeWindows::for_body(view_state, LOWPOLY_PLAY_BODY_LAYERS)),
        _ => semio_plugin::built_text_node(semio_ui_locale::Label::data(format!("Unknown body: {body_key}")))
            .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "lowpoly unknown-body text admission failed")),
    }?;
    let node = if matches!(body_key, LOWPOLY_PLAY_BODY_MAIN | LOWPOLY_PLAY_BODY_UV) { with_operation_progress(node, body_key, doc.operations(), view_state.locale)? } else { node };
    Ok(semio_plugin::built_to_component_tree(node))
}

/// 📶️ `node` in one column that always stands, followed by the progress and Cancel controls of the running operations. The
/// surface keeps its place and its parent, so no viewport is torn down because an operation started or ended.
fn with_operation_progress(node: semio_plugin::BuiltNode, body_key: &str, operations: &[semio_plugin::app::ArtifactOperationProgress], locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    use semio_plugin::{app::HasStackLayout, Buildable, HasBase, HasChildren};
    fn refused<E>(_: E) -> semio_plugin::PluginAssemblyError {
        semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "lowpoly progress container")
    }
    let mut rows = vec![node];
    if !operations.is_empty() {
        rows.push(semio_plugin::app::operation_progress::operation_progress_controls(operations, semio_s_artifact_lowpoly_lowpoly_kit::lowpoly_controller_id(), locale)?);
    }
    semio_ui_contract::column().grow(true).try_id(format!("{body_key}.with-progress")).map_err(refused)?.try_children(rows).map_err(refused)?.try_build().map_err(refused)
}

/// 🪡️ The model view's overlay lines: the open operation's, then every seam of the drawn objects.
fn with_seams(lines: Option<String>, snapshot: &LowpolySnapshot) -> Option<String> {
    let mut segments: Vec<serde_json::Value> = lines.as_deref().and_then(|lines| serde_json::from_str(lines).ok()).unwrap_or_default();
    segments.extend(uv::seam_lines(snapshot));
    (!segments.is_empty()).then(|| serde_json::Value::Array(segments).to_string())
}

/// 🕹️ The dispatch context of a clipboard verb: the live mesh selection, as a command would see it.
fn lowpoly_clipboard_scratch(snapshot: &LowpolySnapshot, config: &LowpolyConfig, interaction: &InteractionView<'_>) -> LowpolyScratch {
    let selected = interaction.selection(MESH_INTERACTION_DOMAIN);
    let active = semio_s_artifact_lowpoly_lowpoly_view::active_object_for_selection(snapshot, config, selected);
    let mut scratch = LowpolyScratch::from_transient(&LowpolyTransient::default(), selection_from_interaction(&active, interaction));
    scratch.set_selection_object_id(semio_s_artifact_lowpoly_lowpoly_view::selection_object_id(snapshot, selected));
    scratch.set_selected_object_ids(selected.ids.iter().filter_map(|raw| semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(raw)).filter(|(_, component)| component.is_none()).map(|(id, _)| id).collect());
    scratch
}

//#region 🔖️LowpolyPlayApp
/// 🖌️ B1: sheds `RefCell<LowpolyPlayRuntime>` entirely — every former runtime field now lives in
/// `LowpolyConfig`, written through `LowpolyConfigMutation`s emitted from `handle`. The one remaining
/// field is genuine mid-gesture scratch state (`LowpolyScratch`) — the "scratch + commit" pattern the
/// `ArtifactEditor` trait itself sanctions for `&self`-only `handle`/`render`.
#[derive(Default, Clone, Copy)]
pub struct LowpolyPlayApp;

impl ArtifactEditor for LowpolyPlayApp {
    fn register_window_config_owners(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), Fault> {
        registry.register::<crate::model_window_config::LowpolyModelWindowOwner>()?;
        registry.register::<crate::uv_window_config::LowpolyUvWindowOwner>()
    }

    fn retained_typed_window_config_target<'a>(_verb: &str, command: &'a LowpolyCommand, view: Option<&'a semio_plugin::ViewModel>) -> Result<Option<(&'a str, &'static str)>, Fault> {
        match command {
            LowpolyCommand::ProjectUv(payload) => crate::model_window_config::project_source(payload, view),
            _ => Ok(None),
        }
    }

    /// 📏️ A model file arrives as one base64 payload, larger than the framework's default import extent.
    fn import_maximum_bytes(action: &str) -> usize {
        if action == "importMeshFile" || action == "importPaintTexture" { semio_s_artifact_lowpoly_lowpoly_commands::media::LOWPOLY_MESH_FILE_BYTES } else { semio_framework::kernel::IMPORT_STAGING_MAXIMUM_BYTES }
    }
    fn fault_notices() -> &'static [(&'static str, semio_ui_locale::LocalizedLabel)] {
        static NOTICES: std::sync::LazyLock<Vec<(&'static str, semio_ui_locale::LocalizedLabel)>> = std::sync::LazyLock::new(|| {
            let mut notices = semio_s_artifact_lowpoly_lowpoly_model::faults::lowpoly_fault_notices().to_vec();
            notices.extend([("lowpoly.snapshot-json.capacity", semio_ui_locale::LocalizedLabel::native("Snapshot JSON must be at most 2 MiB. Import a smaller document.", "Snapshot-JSON darf höchstens 2 MiB groß sein. Importieren Sie ein kleineres Dokument.")), ("lowpoly.snapshot-json.invalid", semio_ui_locale::LocalizedLabel::native("The snapshot JSON is invalid. Check the file and export it again.", "Das Snapshot-JSON ist ungültig. Prüfen Sie die Datei und exportieren Sie sie erneut."))]);
            notices.extend([
                ("lowpoly.camera.plane-invalid", semio_ui_locale::LocalizedLabel::native("The UV camera needs finite coordinates and a positive zoom.", "Die UV-Kamera benötigt endliche Koordinaten und einen positiven Zoom.")),
                ("lowpoly.uv.parameter-invalid", semio_ui_locale::LocalizedLabel::native("The UV setting is invalid.", "Die UV-Einstellung ist ungültig.")),
                ("lowpoly.uv.nothing-to-transform", semio_ui_locale::LocalizedLabel::native("Set a UV transform first.", "Legen Sie zuerst eine UV-Transformation fest.")),
                ("lowpoly.uv.window-required", semio_ui_locale::LocalizedLabel::native("Choose a UV window first.", "Wählen Sie zuerst ein UV-Fenster aus.")),
                ("lowpoly.uv.window-kind-required", semio_ui_locale::LocalizedLabel::native("Choose a UV window first.", "Wählen Sie zuerst ein UV-Fenster aus.")),
                ("lowpoly.camera.pose-incomplete", semio_ui_locale::LocalizedLabel::native("Provide the camera position, target and field of view.", "Geben Sie Kameraposition, Ziel und Sichtfeld an.")),
                ("lowpoly.camera.pose-invalid", semio_ui_locale::LocalizedLabel::native("The camera pose is invalid.", "Die Kameraposition ist ungültig.")),
                ("lowpoly.camera.view-unknown", semio_ui_locale::LocalizedLabel::native("The camera view is unknown.", "Die Kameraansicht ist unbekannt.")),
                ("lowpoly.model.window-required", semio_ui_locale::LocalizedLabel::native("Choose a model window first.", "Wählen Sie zuerst ein Modellfenster aus.")),
                ("lowpoly.model.window-kind-required", semio_ui_locale::LocalizedLabel::native("Choose a model window first.", "Wählen Sie zuerst ein Modellfenster aus.")),
                ("lowpoly.model.source-required", semio_ui_locale::LocalizedLabel::native("Choose a model window for the projection.", "Wählen Sie ein Modellfenster für die Projektion aus.")),
                ("lowpoly.model.source-invalid", semio_ui_locale::LocalizedLabel::native("The selected model window is unavailable.", "Das ausgewählte Modellfenster ist nicht verfügbar.")),
                ("lowpoly.model.source-ambiguous", semio_ui_locale::LocalizedLabel::native("Choose which model window to project from.", "Wählen Sie das Modellfenster für die Projektion aus.")),
            ]);
            notices
        });
        NOTICES.as_slice()
    }
    /// 📶️ Live operation controls appear in both editing windows.
    fn operation_progress_scope() -> semio_framework::kernel::UiDirtyScope {
        semio_framework::kernel::UiDirtyScope::Partial { window_bodies: vec![LOWPOLY_PLAY_BODY_MAIN.into(), LOWPOLY_PLAY_BODY_UV.into()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: false, labels: false }
    }

    /// 📚️ Artifact catalogue stamped by `PluginBuilder::editor` onto the navbar dropdown.
    fn examples() -> Vec<semio_plugin::ExampleSource> {
        let mut examples = semio_s_artifact_lowpoly_lowpoly_examples::gallery::sources();
        examples.push(semio_s_artifact_lowpoly_lowpoly_examples::source());
        examples
    }
    fn empty_example_birth() -> Option<fn() -> Result<LowpolySnapshot, semio_plugin::Fault>> {
        Some(|| Ok(LowpolySnapshot::default()))
    }
    type Snapshot = LowpolySnapshot;
    type Mutation = LowpolyMutation;
    type Config = LowpolyConfig;
    type ConfigMutation = LowpolyConfigMutation;
    type Draft = NoDraft;
    type DraftMutation = NoDraftMutation;
    type Presence = semio_s_artifact_lowpoly_lowpoly_presence::LowpolyPresence;
    type PresenceMutation = semio_s_artifact_lowpoly_lowpoly_presence::LowpolyPresenceMutation;
    type Transient = LowpolyTransient;
    type TransientMutation = LowpolyTransientMutation;

    type Command = LowpolyCommand;

    const DIALECT: semio_plugin::app::Dialect = semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DIALECT;
    const DOCUMENT_SCHEMA: &'static str = LOWPOLY_DOCUMENT_SCHEMA;

    /// 🖱️ "Use selection" over the mesh domain: a row `lowpoly-document.<object>` names that object for an `object`
    /// reference, and a row `lowpoly-document.<object>.<granularity>.<n>` names the component number `n` for a reference of
    /// that granularity (`vertex`, `edge`, `face`); any other row names nothing.
    fn clipboard_media_type() -> Option<MediaType> {
        Some(clipboard::LOWPOLY_CLIPBOARD_MEDIA)
    }
    fn copy_fragment(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        clipboard::copy(doc.snapshot, cfg.snapshot, &lowpoly_clipboard_scratch(doc.snapshot, cfg.snapshot, interaction), semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DIALECT.artifact_kind)
    }
    fn cut_fragment(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, interaction: &InteractionView<'_>) -> Result<semio_framework::kernel::ClipboardFragment, semio_framework::kernel::ClipboardError> {
        clipboard::cut_copy(doc.snapshot, cfg.snapshot, &lowpoly_clipboard_scratch(doc.snapshot, cfg.snapshot, interaction), semio_s_artifact_lowpoly_lowpoly_model::snapshot::LOWPOLY_DIALECT.artifact_kind)
    }
    fn cut_emit(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, interaction: &InteractionView<'_>) -> Emit<LowpolyMutation, LowpolyConfigMutation, Self::DraftMutation> {
        clipboard::cut(doc, cfg, &mut lowpoly_clipboard_scratch(doc.snapshot, cfg.snapshot, interaction)).unwrap_or_default()
    }
    fn paste_emit(doc: &ArtifactView<'_, LowpolySnapshot>, _cfg: &ConfigView<'_, LowpolyConfig>, fragment: &semio_framework::kernel::ClipboardFragment, placement: &semio_framework::kernel::PastePlacement) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation, Self::DraftMutation>, semio_framework::kernel::ClipboardError> {
        clipboard::paste(doc.snapshot, doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str()), fragment, placement)
    }

    fn selection_reference_id(_snapshot: &Self::Snapshot, kinds: &[String], row: &str, _path: &str, _draft: &semio_framework_value::DslValue) -> Option<(String, Option<(String, String)>)> {
        let (object_id, component) = semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(row)?;
        match component {
            None => kinds.iter().any(|kind| kind == "object").then_some(object_id),
            Some((granularity, number)) => kinds.iter().any(|kind| *kind == granularity).then(|| number.to_string()),
        }.map(|id| (id, None))
    }

    fn document_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Snapshot, Self::Mutation>()
    }

    /// 🔁️ The catalog installs the framework's cold replay producer: every tool press, typing run, history preview and history-bearing load folds
    /// lowpoly's leaves through the same `ColdMutation` diff, inverse and apply that [`Self::build_artifact_store_one_item_preparation_factory`] publishes with.
    fn build_document_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Snapshot, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Snapshot, Self::Mutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn config_store_owners_source_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        semio_plugin::cold_replay_document_store_owners_source_demands::<Self::Config, Self::ConfigMutation>()
    }

    fn build_config_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Option<Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::Config, Self::ConfigMutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::Config, Self::ConfigMutation>>> {
        Some(semio_plugin::cold_replay_document_store_owners(grant))
    }

    fn build_artifact_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Snapshot, Self::Mutation>>> {
        Some(std::sync::Arc::new(LowpolyArtifactStorePreparationFactory))
    }

    fn build_config_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::Config, Self::ConfigMutation>>> {
        Some(std::sync::Arc::new(LowpolyConfigStorePreparationFactory))
    }

    /// 🗺️ Everything the framework's `selectAll` can take: each visible object, and each vertex, edge and face of the active one.
    fn interaction_topology(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>) -> Result<semio_plugin::InteractionTopology, semio_framework_value::ValueError> {
        use semio_plugin::TopologyNode;
        use semio_s_artifact_lowpoly_lowpoly_view::{document_object_row_id, document_target_row_id, resolve_active_object_id, visible_snapshot, MESH_GRANULARITY_OBJECT};
        let node = |granularity: &str, id: String| TopologyNode { id, granularity: granularity.to_string(), parent: None };
        let visible = visible_snapshot(doc.snapshot, cfg.snapshot);
        let mut ordered: Vec<TopologyNode> = visible.objects.iter().map(|object| node(MESH_GRANULARITY_OBJECT, document_object_row_id(&object.id))).collect();
        let active = resolve_active_object_id(&visible, cfg.snapshot);
        if let Some(mesh) = visible.objects.iter().find(|object| object.id == active).and_then(|object| semio_s_artifact_lowpoly_lowpoly_engine::cached_mesh(object).ok()) {
            let mesh = mesh.halfedge.as_ref();
            ordered.extend((0..mesh.vertex_count() as u32).map(|id| node("vertex", document_target_row_id(&active, "vertex", id))));
            ordered.extend(mesh.edge_ids().into_iter().map(|id| node("edge", document_target_row_id(&active, "edge", id.0))));
            ordered.extend((0..mesh.face_count() as u32).map(|id| node("face", document_target_row_id(&active, "face", id))));
        }
        Ok(semio_plugin::InteractionTopology { domains: std::collections::BTreeMap::from([(MESH_INTERACTION_DOMAIN.to_string(), semio_plugin::DomainTopology { ordered })]) })
    }

    /// 🎯️ What a mesh-domain interaction verb repaints. Hover: the Model scene only (the guest echoes
    /// `hoveredComponent` there; the rail and panels never show a hover). A moved selection: the scene,
    /// the Artifact tree, Inspection and Layers panels, the engagement rail (`N faces selected`) and the
    /// measures. A granularity or mode switch: the scene (the pick targets change), the engagement
    /// rail and the measures — the framework default refreshes measures but never engagements, which
    /// left the rail's pressed granularity stale until the next pick (2026-09-18).
    fn interaction_scope(verb: semio_plugin::InteractionVerb, domains: &[&str]) -> Option<semio_framework::kernel::UiDirtyScope> {
        use semio_framework::kernel::UiDirtyScope;
        use semio_plugin::InteractionVerb;
        if domains.is_empty() || domains.iter().any(|domain| *domain != MESH_INTERACTION_DOMAIN) {
            return None;
        }
        let windows = vec![LOWPOLY_PLAY_BODY_MAIN.to_string(), LOWPOLY_PLAY_BODY_UV.to_string()];
        Some(match verb {
            InteractionVerb::Hover => UiDirtyScope::Partial { window_bodies: vec![LOWPOLY_PLAY_BODY_MAIN.to_string()], panel_bodies: Vec::new(), utilities: false, tools: false, engagements: false, measures: false, labels: false },
            InteractionVerb::Select | InteractionVerb::ClearSelection | InteractionVerb::SelectAll => UiDirtyScope::Partial {
                window_bodies: windows,
                panel_bodies: vec![LOWPOLY_PLAY_BODY_ARTIFACT.to_string(), LOWPOLY_PLAY_BODY_INSPECTION.to_string(), LOWPOLY_PLAY_BODY_LAYERS.to_string()],
                utilities: false,
                tools: false,
                engagements: true,
                measures: true,
                labels: false,
            },
            InteractionVerb::SetSelectionMode | InteractionVerb::SetGranularity => UiDirtyScope::Partial { window_bodies: windows, panel_bodies: Vec::new(), utilities: false, tools: false, engagements: true, measures: true, labels: false },
        })
    }

    fn build_transient_store_one_item_preparation_factory() -> Option<std::sync::Arc<dyn store::ArtifactEphemeralOneItemPreparationFactory<Self::Transient, Self::TransientMutation>>> {
        Some(semio_plugin::bounded_transient_preparation_factory::<Self::Transient, Self::TransientMutation>())
    }

    fn build_transient_local_root_retirement_factory() -> Option<std::sync::Arc<dyn store::SnapshotRetirementFactory<Self::Transient>>> {
        Some(semio_plugin::bounded_transient_root_retirement_factory::<Self::Transient>())
    }

    fn bounded_first_step_tool_proofs() -> Vec<semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof> {
        let proof = |factory, tool, contract| semio_plugin::plugin_app_close_prelude::ArtifactBoundedFirstStepProof::new::<EditorApp<LowpolyPlayApp>>(
            "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs", "s.lowpoly.lowpoly@1/*#editor", factory, tool, "lowpoly.document", contract);
        let mut proofs: Vec<_> = LOWPOLY_MIGRATED_TOOL_IDS.iter().map(|tool| proof("LowpolyCommandJobFactory", *tool, lowpoly_contract()).with_factory_type::<EditorApp<LowpolyPlayApp>, LowpolyCommandJobFactory>()).collect();
        proofs.extend(LOWPOLY_IMPORT_TOOL_IDS.iter().map(|tool| proof("LowpolyImportJobFactory", *tool, lowpoly_import_contract()).with_factory_type::<EditorApp<LowpolyPlayApp>, LowpolyImportJobFactory>()));
        proofs
    }

    fn register_tool_job_factories(registry: &mut ArtifactToolFactoryRegistry<'_, EditorApp<Self>>) -> Result<(), Fault> {
        let controller = registry.controller_id().to_string();
        registry.register(LowpolyCommandJobFactory::new(&controller))?;
        registry.register(LowpolyImportJobFactory::new(&controller))
    }

    fn build_tool_job(request: &mut Option<ArtifactOwnedToolJobRequest<EditorApp<Self>>>, output: &mut Option<semio_plugin::ErasedToolJob>, _construction:&mut semio_plugin::__job::OriginalConstructionAdmission,cx: &mut semio_plugin::__job::StepContext<'_>) -> Result<bool, semio_plugin::__job::OriginalTurnFailure> {
        let original = request.as_ref().ok_or_else(|| semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "original retained producer request is absent"))?;
        let Some(disposition) = lowpoly_command_disposition(&original.tool_id) else {
            return Ok(false);
        };
        if original.command.command_id() != original.tool_id {
            return Err(semio_plugin::__value::ValueError::literal(semio_plugin::__value::ValueRefusalKind::InvariantViolated, "lowpoly retained command does not match its exact registered tool").into());
        }
        let oversized_snapshot_json = match &*original.command {
            LowpolyCommand::ImportSnapshotJson(payload) => payload.json.len() > LOWPOLY_SNAPSHOT_JSON_BYTES,
            LowpolyCommand::ReplaceSnapshotJson(payload) => payload.json.len() > LOWPOLY_SNAPSHOT_JSON_BYTES,
            _ => false,
        };
        if oversized_snapshot_json {
            return Err(semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("lowpoly.snapshot-json.capacity"), "Snapshot JSON exceeds its declared UTF-8 input budget").into());
        }
        if !lowpoly_command_admitted(&original.command, &original.snapshot, &original.config) {
            return Err(semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind::DocumentTooLarge.fault("lowpoly-retained-command-capacity").into());
        }
        let tool_id = original.command.command_id();
        let maximum_raw_bytes = lowpoly_command_maximum_raw_bytes(&original.command);
        semio_plugin::retained_command::producer::admit_retained_tool_producer(request, output, cx, LowpolyCommand::command_id, maximum_raw_bytes, LOWPOLY_RETAINED_WORK_ITEMS, false, |request| LowpolyRetainedCommandWork::new(tool_id, disposition, request.operation.operation.0, request.operation.generation.0, request.canonical_base_revision, request.context.identity_digest()))
    }

    fn app_schema() -> Option<::semio_framework_schema_registry::AppSchemaDescriptor> {
        Some(semio_s_artifact_lowpoly_lowpoly_config::schema::app_schema_descriptor())
    }

    fn reference_birth()->Option<fn()->Result<LowpolySnapshot,semio_plugin::Fault>>{Some(||{
        Ok(semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::default_snapshot())
    })}

    fn io() -> Option<semio_plugin::AppIo> {
        Some(lowpoly_io())
    }

    /// 🧬️ `import_media`'s `"mesh:in"`/`"artifact:in"` arms build `reset_document_effect` (a `Effect::LoadDocument`, outside
    /// undo history); whole-document replace has no mutation.
    ///
    /// 🎞️ `mesh:out` plus the inherited `document:out` default (the pack of `doc.snapshot`, replicated
    /// inline — overriding `export_media` shadows the trait's provided body for every port on this app,
    /// not just the new one).
    fn export_media(port: &str, doc: &ArtifactView<'_, LowpolySnapshot>) -> Result<Media, MediaError> {
        lowpoly_export_media(port, doc)
    }

    fn export_media_with_request_context(_owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle, port: &str, doc: &ArtifactView<'_, LowpolySnapshot>, _transient: &semio_plugin::TransientView<'_, LowpolyTransient>) -> Result<Media, MediaError> {
        lowpoly_export_media(port, doc)
    }

    /// 🎞️ `mesh:in` round-trips a `mesh.document` payload into a `reset_document_effect`; `document:in`
    /// replicates the trait's default whole-pack import inline (overriding `import_media` shadows the
    /// default for every port on this app, not just the new one).
    fn import_media(port: &str, media: &Media, _doc: &ArtifactView<'_, LowpolySnapshot>) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation, Self::DraftMutation>, MediaError> {
        match port {
            "mesh:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.into(), "mesh:in importer only accepts a Structured payload".into()));
                };
                let mesh_document = semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?;
                let mesh = semio_s_artifact_lowpoly_lowpoly_model::mesh_from_document_value(&mesh_document).map_err(|error| MediaError::Payload(port.into(), error))?;
                let snapshot = semio_s_artifact_lowpoly_lowpoly_model::lowpoly_snapshot_from_mesh(&mesh).map_err(|error| MediaError::Payload(port.into(), error))?;
                Ok(Emit { effects: vec![reset_document_effect(&snapshot)], ..Default::default() })
            }
            "artifact:in" => {
                let MediaPayload::Structured { json, .. } = &media.payload else {
                    return Err(MediaError::Payload(port.into(), "default document:in importer only accepts a Structured (base64 pack) payload".into()));
                };
                let bytes = store::pack_rt::pack_value_from_base64(json).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?;
                let projection = <LowpolySnapshot as ArtifactPack>::decode_pack(&bytes).map_err(|error| MediaError::Payload(port.into(), error.to_string()))?;
                Ok(Emit { effects: vec![reset_document_effect(&projection)], ..Default::default() })
            }
            _ => Err(MediaError::NotImplemented),
        }
    }

    fn original_action_command_producer() -> Option<&'static dyn semio_plugin::ArtifactOriginalCommandProducerFactory<LowpolyCommand>> {
        Some(&semio_plugin::OriginalActionCommandBridge(<Self as ArtifactEditor>::command_from_action, lowpoly_command_maximum_raw_bytes))
    }

    fn command_id(command: &LowpolyCommand) -> &'static str {
        command.command_id()
    }

    fn command_from_action(action: &str, args: &mut Option<semio_framework_value::DslValue>, original_fault: &mut Option<Fault>) -> Result<LowpolyCommand, Fault> {
        if let Some(fault) = original_fault.take() { return Err(fault); }
        let args = args.as_ref();
        args_bridge::command_from_action(action, args)
    }

    /// 🕹️ `interaction` is the mesh domain's current selection/hover/mode/granularity, resolved once per
    /// dispatch into `LowpolyScratch::current_selection` — the `app_commands!`-generated `dispatch` calls
    /// every leaf `🎮️commands/*::handle(payload, doc, cfg, ctx)` uniformly (no `interaction` parameter
    /// of its own), so this is the one seam by which those handlers (via `view::build_doc`/
    /// `session::mesh_edit`) see the framework-owned selection. See `🧭️view/🦀️.rs`'s
    /// `🔖️MeshDomain` region for the id scheme.
    fn handle(
        command: &LowpolyCommand,
        doc: &ArtifactView<'_, LowpolySnapshot>,
        cfg: &ConfigView<'_, LowpolyConfig>,
        interaction: &InteractionView<'_>,
        view_state: Option<&semio_plugin::ViewModel>,
        _draft: &DraftView<'_, Self::Draft>,
        _engines: &EngineHandles,
    ) -> Result<Emit<LowpolyMutation, LowpolyConfigMutation, Self::DraftMutation>, Fault> {
        if let Some(result) = crate::uv_window_config::window_emit(command, view_state, cfg.window) { return result; }
        let domain_selection = interaction.selection(MESH_INTERACTION_DOMAIN);
        let active = semio_s_artifact_lowpoly_lowpoly_view::active_object_for_selection(doc.snapshot, cfg.snapshot, domain_selection);
        let selection = selection_from_interaction(&active, interaction);
        let mut scratch = LowpolyScratch::from_transient(&LowpolyTransient::default(), selection);
        scratch.set_model_camera(crate::model_window_config::from_snapshot(cfg.window));
        scratch.set_selection_object_id(semio_s_artifact_lowpoly_lowpoly_view::selection_object_id(doc.snapshot, domain_selection));
        scratch.set_selected_object_ids(domain_selection.ids.iter().filter_map(|raw| semio_s_artifact_lowpoly_lowpoly_view::parse_mesh_target_id(raw)).filter(|(_, component)| component.is_none()).map(|(id, _)| id).collect());
        if let Some(result) = crate::model_window_config::model_emit(command, view_state, cfg.window, doc, cfg, &scratch) { return result; }
        let emit = if let LowpolyCommand::TransformUv(payload) = command {
            let (payload, reset) = crate::uv_window_config::resolve_transform(payload, view_state, cfg.window)?;
            let mut emit = transform_uv::handle(&payload, doc, cfg, &mut scratch)?;
            emit.window_config_mutations.extend(reset);
            emit
        } else {
            command.dispatch(doc, cfg, &mut scratch)?
        };
        semio_s_artifact_lowpoly_lowpoly_commands::object::refuse_locked(cfg.snapshot, &emit.artifact_mutations)?;
        Ok(emit)
    }

    fn render(body_key: &str, doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {
        lowpoly_render(body_key, doc, cfg, view_state, &mut LowpolyScratch::default(), None)
    }

    fn render_with_request_context(
        _owner: &semio_plugin::ArtifactInstanceOperationOwnerHandle,
        body_key: &str,
        doc: &ArtifactView<'_, LowpolySnapshot>,
        cfg: &ConfigView<'_, LowpolyConfig>,
        view_state: &semio_plugin::ViewModel,
        transient: &semio_plugin::TransientView<'_, LowpolyTransient>,
        interaction: &InteractionView<'_>,
        cx:&mut semio_plugin::StepContext<'_>,
    ) -> semio_plugin::OriginalRenderResult<semio_plugin::ComponentTree> {
        let rendered:semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree>=(||{
        let mut scratch = LowpolyScratch::from_transient(transient.snapshot, semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySelection::default());
        lowpoly_render(body_key, doc, cfg, view_state, &mut scratch, Some(interaction))

        })();
        rendered.map(Some).map_err(Into::into)
        }

    fn context_menu_with_request_context(_request: &semio_plugin::ContextMenuRequest, _doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel, interaction: &InteractionView<'_>, registry: &semio_plugin::AppActionRegistry) -> Vec<semio_plugin::ContextMenuItemSpec> {
        context_menu::of(cfg.snapshot, view_state, interaction, registry)
    }

    fn window_engagements(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, WindowEngagement> {
        let config = cfg.snapshot;
        let active_control = active_control(view_state);
        let labels = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels(view_state);
        let engagement = lowpoly_window_engagement(LowpolyView { snapshot: doc.snapshot, config }, active_control, labels);
        let settings = crate::uv_window_config::current(cfg.window).settings();
        let textured = paint_mode::windows::uv::engagement(engagement.clone(), config, labels, &semio_s_artifact_lowpoly_lowpoly_options::select::SelectState::default(), &settings);
        addressed_window_value(view_state, engagement, textured)
    }

    /// 🎯️ The live engagement: granularity switches pressed to the mesh domain's state, the selected
    /// component count in the status line.
    fn window_engagements_with_request_context(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel, _transient: &semio_plugin::TransientView<'_, LowpolyTransient>, interaction: &InteractionView<'_>) -> HashMap<String, WindowEngagement> {
        let config = cfg.snapshot;
        let active_control = active_control(view_state);
        let labels = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels(view_state);
        let select = semio_s_artifact_lowpoly_lowpoly_options::select::SelectState::from_interaction(interaction);
        let world = semio_s_artifact_lowpoly_lowpoly_view::world_selection_from_state(doc.snapshot, config, interaction.selection(MESH_INTERACTION_DOMAIN), interaction.active_granularity(MESH_INTERACTION_DOMAIN));
        let selected = if world.granularity == MESH_GRANULARITY_OBJECT { world.object_ids.len() } else { world.component_ids.len() };
        let engagement = lowpoly_window_engagement_with_selection(LowpolyView { snapshot: doc.snapshot, config }, active_control, labels, &select, selected);
        let settings = crate::uv_window_config::current(cfg.window).settings();
        let textured = paint_mode::windows::uv::engagement(engagement.clone(), config, labels, &select, &settings);
        addressed_window_value(view_state, engagement, textured)
    }

    fn tool_measures(_doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let labels = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels(view_state);
        let config = cfg.snapshot;
        use semio_s_artifact_lowpoly_lowpoly_options as options;
        HashMap::from([
            ("brush".into(), vec![options::paint_params_brush::measure(config, labels)]),
            ("eraser".into(), vec![options::paint_params_eraser::measure(config, labels)]),
            ("fill".into(), vec![options::paint_params_fill::measure(config, labels)]),
        ])
    }

    fn window_measures(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel) -> HashMap<String, Vec<WindowMeasure>> {
        let config = cfg.snapshot;
        let labels = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels(view_state);
        let measures = lowpoly_window_measures(config, labels, &semio_s_artifact_lowpoly_lowpoly_options::select::SelectState::default());
        let settings = crate::uv_window_config::current(cfg.window).settings();
        let textured = paint_mode::windows::uv::window_measures(config, labels, active_texture_side(doc.snapshot, config), &settings, &view_state.window_instances);
        addressed_window_value(view_state, measures, textured)
    }

    /// 🎛️ The live measures: the granularity/selection-mode toggles read the mesh domain's current
    /// state, so the pressed toggle IS the one the next pick uses (they used to be always-off).
    fn window_measures_with_request_context(doc: &ArtifactView<'_, LowpolySnapshot>, cfg: &ConfigView<'_, LowpolyConfig>, view_state: &semio_plugin::ViewModel, _transient: &semio_plugin::TransientView<'_, LowpolyTransient>, interaction: &InteractionView<'_>) -> HashMap<String, Vec<WindowMeasure>> {
        let config = cfg.snapshot;
        let labels = semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::lowpoly_play_labels(view_state);
        let select = semio_s_artifact_lowpoly_lowpoly_options::select::SelectState::from_interaction(interaction);
        let measures = lowpoly_window_measures(config, labels, &select);
        let settings = crate::uv_window_config::current(cfg.window).settings();
        let textured = paint_mode::windows::uv::window_measures(config, labels, active_texture_side(doc.snapshot, config), &settings, &view_state.window_instances);
        addressed_window_value(view_state, measures, textured)
    }
}
fn addressed_window_value<T>(view: &semio_plugin::ViewModel, main: T, uv: T) -> HashMap<String, T> {
    let Some(id) = view.window_id.as_deref() else { return HashMap::new() };
    match view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()) {
        Some(edit::windows::model::LOWPOLY_PLAY_WINDOW_MAIN) => HashMap::from([(id.to_string(), main)]),
        Some(crate::uv_window_config::LOWPOLY_UV_KIND) => HashMap::from([(id.to_string(), uv)]),
        _ => HashMap::new(),
    }
}

/// 📏️ The paint texture side of the active object, what one UV texel step is measured in.
fn active_texture_side(snapshot: &LowpolySnapshot, config: &LowpolyConfig) -> usize {
    let active = semio_s_artifact_lowpoly_lowpoly_view::resolve_active_object_id(snapshot, config);
    snapshot.objects.iter().find(|object| object.id == active).map_or(semio_s_artifact_lowpoly_lowpoly_model::paint_texture::LOWPOLY_PAINT_DEFAULT_SIDE as usize, |object| object.texture_side())
}
//#endregion 🔖️LowpolyPlayApp

#[cfg(test)]
#[path = "🧪️tests/🚧️declared-action-law/🦀️.rs"]
mod declared_action_law;
