//! 🕹️ Commands of the GIS 2D play app: the aggregated command enum, the app type and the retained tool job factories with their publication contracts. See [`super`].

use super::*;

//#region 🔖️Commands
semio_plugin::app_commands! {
    /// 🎯️ `Gis2dPlayApp::Command` — the SOLE dispatch surface for gis2d's own behavior, covering every
    /// action `create_gis2d_app` declares. Row order is the binary variant ordinal: appending is safe,
    /// reordering is a wire-format break.
    pub enum Gis2dCommand for GisMapSnapshot, GisMapMutation, NoConfig, NoConfigMutation {
        "setActiveExample" as "active-example" => set_active_example::SetActiveExample,
        "patchPositions" as "patch-positions" => patch_positions::PatchPositions,
        "patchRoutes" as "patch-routes" => patch_routes::PatchRoutes,
        "patchRoute" as "patch-route" => patch_route::PatchRoute,
        "toggleLayerVisibility" as "toggle-layer-visibility" => toggle_layer_visibility::ToggleLayerVisibility,
        "fitWorld" as "fit-world" => fit_world::FitWorld,
        "setCamera" as "camera" => set_camera::SetCamera,
        "setRenderMode" as "render-mode" => set_render_mode::SetRenderMode,
        "setVectorStyle" as "vector-style" => set_vector_style::SetVectorStyle,
        "setLodMode" as "lod-mode" => set_lod_mode::SetLodMode,
        "focusFeature" as "focus-feature" => focus_feature::FocusFeature,
        "setLayerStrokeScale" as "layer-stroke-scale" => set_layer_stroke_scale::SetLayerStrokeScale,
        "openSource" as "open-source" => open_source::OpenSource,
        "proposeBoundsRegion" as "propose-bounds-region" => propose_bounds_region::ProposeBoundsRegion,
        "addFeature" as "add-feature" => add_feature::AddFeature,
        "moveFeature" as "move-feature" => move_feature::MoveFeature,
        "renameFeature" as "rename-feature" => rename_feature::RenameFeature,
        "deleteFeature" as "delete-feature" => delete_feature::DeleteFeature,
        "deleteSelection" as "delete-selection" => delete_selection::DeleteSelection,
        "setFeatureProperty" as "set-feature-property" => set_feature_property::SetFeatureProperty,
        "importMapFile" as "import-map-file" => import_map_file::ImportMapFile,
        "importMapFileContent" as "import-map-file-content" => import_map_file_content::ImportMapFileContent,
        "exportMapFile" as "export-map-file" => export_map_file::ExportMapFile,
        "drawFeature" as "draw-feature" => draw_feature::DrawFeature,
        "editVertex" as "edit-vertex" => edit_vertex::EditVertex,
        "setFeatureStyle" as "set-feature-style" => set_feature_style::SetFeatureStyle,
        "duplicateSelection" as "duplicate-selection" => duplicate_selection::DuplicateSelection,
        "goTo" as "go-to" => go_to::GoTo,
        "fitSelection" as "fit-selection" => fit_selection::FitSelection,
        "moveLayer" as "move-layer" => move_layer::MoveLayer,
        "addFeatureProperty" as "add-feature-property" => add_feature_property::AddFeatureProperty,
        "removeFeatureProperty" as "remove-feature-property" => remove_feature_property::RemoveFeatureProperty,
        "splitRoute" as "split-route" => split_route::SplitRoute,
        "joinRoutes" as "join-routes" => join_routes::JoinRoutes,
        "bufferSelection" as "buffer-selection" => buffer_selection::BufferSelection,
        "simplifySelection" as "simplify-selection" => simplify_selection::SimplifySelection,
        "hullSelection" as "hull-selection" => hull_selection::HullSelection,
        "centroidSelection" as "centroid-selection" => centroid_selection::CentroidSelection,
        "uniteSelection" as "unite-selection" => unite_selection::UniteSelection,
        "intersectSelection" as "intersect-selection" => intersect_selection::IntersectSelection,
        "subtractSelection" as "subtract-selection" => subtract_selection::SubtractSelection,
        "toggleSnapping" as "toggle-snapping" => toggle_snapping::ToggleSnapping,
        "selectByAttribute" as "select-by-attribute" => select_by_attribute::SelectByAttribute,
        "colourByAttribute" as "colour-by-attribute" => colour_by_attribute::ColourByAttribute,
        "resetSelectionStyle" as "reset-selection-style" => reset_selection_style::ResetSelectionStyle,
        "setTableView" as "set-table-view" => set_table_view::SetTableView,
    }
}
//#endregion 🔖️Commands

#[path = "📥️import-job/🦀️.rs"]
mod import_job;
pub(super) use import_job::GisImportWork;

#[path = "📐️geometry-job/🦀️.rs"]
mod geometry_job;
pub(super) use geometry_job::{geometry_operation, GisGeometryWork, GEOMETRY_TOOL_IDS};

//#region 🔖️Gis2dPlayApp
/// 🗺️ GIS 2D map play app. The document holds positions/routes/regions; everything else (camera,
/// render mode, style, LOD, layer visibility, and stroke weights) is [`MapWindowConfig`] — a
/// session-only but real, undoable config artifact. Layer AND feature selection/hover now live in
/// the framework-owned `"features"` interaction domain (ticket
/// 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM).
#[derive(Default)]
pub struct Gis2dPlayApp;

//#region 🧵️RetainedCommands
pub const GIS2D_RETAINED_TOOL_IDS: &[&str] =
    &["setActiveExample", "patchPositions", "patchRoutes", "patchRoute", "addFeature", "moveFeature", "renameFeature", "setFeatureProperty", "deleteFeature", "deleteSelection", "toggleLayerVisibility", "fitWorld", "setCamera", "setRenderMode", "setVectorStyle", "setLodMode", "focusFeature", "setLayerStrokeScale", "openSource", "proposeBoundsRegion", "importMapFile", "drawFeature", "editVertex", "setFeatureStyle", "duplicateSelection", "goTo", "fitSelection", "moveLayer", "addFeatureProperty", "removeFeatureProperty", "splitRoute", "joinRoutes", "toggleSnapping", "selectByAttribute", "colourByAttribute", "resetSelectionStyle", "setTableView", "bufferSelection", "simplifySelection", "hullSelection", "centroidSelection", "uniteSelection", "intersectSelection", "subtractSelection"];

const GIS2D_RETAINED_PAYLOAD_SCHEMA: &str = "gis.map.tool-command.v1";

pub(super) const GIS2D_RETAINED_RAW_BYTES: usize = 8_192;

pub(super) const GIS2D_RETAINED_WORK_ITEMS: usize = 64;

pub const GIS2D_RETAINED_PUBLICATION_CONTRACTS: &[ArtifactToolPublicationContract] = &[
    ArtifactToolPublicationContract { tool_id: "setActiveExample", lanes: &[ArtifactToolPublicationLane::Artifact, ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "patchPositions", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchRoutes", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "patchRoute", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "addFeature", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "moveFeature", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "renameFeature", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setFeatureProperty", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteFeature", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "deleteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "toggleLayerVisibility", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "fitWorld", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setCamera", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setRenderMode", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setVectorStyle", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setLodMode", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "focusFeature", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "setLayerStrokeScale", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "openSource", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "proposeBoundsRegion", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "importMapFile", lanes: &[ArtifactToolPublicationLane::HostOnly] },
    ArtifactToolPublicationContract { tool_id: "drawFeature", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "editVertex", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setFeatureStyle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "duplicateSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "goTo", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "fitSelection", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "moveLayer", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "addFeatureProperty", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "removeFeatureProperty", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "splitRoute", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "joinRoutes", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "bufferSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "simplifySelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "hullSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "centroidSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "uniteSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "intersectSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "subtractSelection", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "toggleSnapping", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "selectByAttribute", lanes: &[ArtifactToolPublicationLane::Interaction, ArtifactToolPublicationLane::WindowConfig] },
    ArtifactToolPublicationContract { tool_id: "colourByAttribute", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "resetSelectionStyle", lanes: &[ArtifactToolPublicationLane::Artifact] },
    ArtifactToolPublicationContract { tool_id: "setTableView", lanes: &[ArtifactToolPublicationLane::WindowConfig] },
];

fn gis2d_retained_contract() -> ToolExecutionContract {
    ToolExecutionContract::bounded_first_step(GIS2D_RETAINED_RAW_BYTES, 64, GIS2D_RETAINED_WORK_ITEMS as u64, 16_384, 7_500)
}

pub(super) fn gis2d_map_window_mutation(command: &Gis2dCommand, document: &GisMapSnapshot, config: &MapWindowConfig, selected: &[String]) -> Option<MapWindowConfigMutation> {
    let camera = |camera_json: String| MapWindowConfigMutation::SetCamera(map_config_mutations::SetCamera { camera_json });
    match command {
        Gis2dCommand::GoTo(payload) => go_to::camera(payload, document).map(camera),
        Gis2dCommand::FitSelection(payload) => fit_selection::camera(payload, document, selected).map(camera),
        Gis2dCommand::SetActiveExample(payload) if !payload.example_id.is_empty() => {
            Some(camera(crate::editor::gis2d::maphost::world_camera()))
        }
        Gis2dCommand::ToggleLayerVisibility(payload) => {
            let visible = !layer_visible(config, &payload.layer_id);
            Some(MapWindowConfigMutation::SetLayerVisibility(map_config_mutations::SetLayerVisibility { layer_id: payload.layer_id.clone(), visible: (!visible).then_some(false) }))
        }
        Gis2dCommand::ToggleSnapping(_) => Some(MapWindowConfigMutation::SetFreePlacement(map_config_mutations::SetFreePlacement { value: !config.free_placement })),
        Gis2dCommand::MoveLayer(payload) => move_layer::order(payload, document, config).map(|order| MapWindowConfigMutation::SetLayerOrder(map_config_mutations::SetLayerOrder { order })),
        Gis2dCommand::FitWorld(_) => Some(camera(crate::editor::gis2d::maphost::world_camera())),
        Gis2dCommand::SetCamera(payload) => Some(MapWindowConfigMutation::SetCamera(map_config_mutations::SetCamera { camera_json: payload.camera_json.clone() })),
        Gis2dCommand::SetRenderMode(payload) => Some(MapWindowConfigMutation::SetRenderMode(map_config_mutations::SetRenderMode { value: payload.value.clone() })),
        Gis2dCommand::SetVectorStyle(payload) => Some(MapWindowConfigMutation::SetVectorStyle(map_config_mutations::SetVectorStyle { value: payload.value.clone() })),
        Gis2dCommand::SetLodMode(payload) => Some(MapWindowConfigMutation::SetLodMode(map_config_mutations::SetLodMode { value: payload.value.clone() })),
        Gis2dCommand::FocusFeature(payload) => focus_feature::camera(payload, document).map(camera),
        Gis2dCommand::SelectByAttribute(payload) => matches(payload, document).ok().and_then(|ids| framed_camera(&selected_vertices(document, &ids), true)).map(camera),
        Gis2dCommand::SetTableView(payload) => Some(MapWindowConfigMutation::SetTableView(map_config_mutations::SetTableView { value: TableView::parse(&config.table_view).changed(&payload.field, &payload.value).stored() })),
        Gis2dCommand::SetLayerStrokeScale(payload) => {
            let value = semio_framework_surface::tiled_map::clamp_map_layer_weight(payload.value);
            Some(MapWindowConfigMutation::SetLayerStrokeScale(map_config_mutations::SetLayerStrokeScale { layer_id: payload.layer_id.clone(), value: (value != 1.0).then_some(value) }))
        }
        _ => None,
    }
}

/// 🔔️ Says how many features a `selectByAttribute` selected.
pub(super) fn gis2d_selection_notice(command: &Gis2dCommand, emit: &mut Emit<GisMapMutation, NoConfigMutation>, view: Option<&semio_plugin::ViewModel>) {
    let (Gis2dCommand::SelectByAttribute(_), Some(view)) = (command, view) else { return };
    let count = emit.interaction_writes.iter().map(|write| write.targets.len()).sum::<usize>();
    emit.effects.push(semio_plugin::Effect::Notify { message: gis2d_labels(view).features_selected.as_str().replace("{count}", &count.to_string()) });
}

pub(super) struct GisMapWindowWork {
    pub(super) tool_id: &'static str,
    completed: bool,
}

impl GisMapWindowWork {
    pub(super) fn new(tool_id: &'static str) -> Self { Self { tool_id, completed: false } }
}

impl ArtifactCommandWork<EditorApp<Gis2dPlayApp>> for GisMapWindowWork {
    fn work_demands(&self, _input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<Gis2dPlayApp>>, _maximum_copy_bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_framework_value::RetirementDemand { depth: 1, ..Default::default() })
    }
    fn terminal_frame_release_bytes(&self) -> Option<usize> {
        self.terminal_is_empty().then_some(size_of::<Self>())
    }
    fn tool_id(&self) -> &'static str { self.tool_id }

    fn extent(
        &self,
        command: &Gis2dCommand,
        _snapshot: &GisMapSnapshot,
        _interaction: &protocol::InteractionState,
        _context: Option<&semio_plugin::app::ArtifactOwnedToolJobContext<EditorApp<Gis2dPlayApp>>>,
    ) -> Option<usize> {
        (!self.completed && command.command_id() == self.tool_id).then_some(1)
    }

    fn step(
        &mut self,
        input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<Gis2dPlayApp>>,
    _cx: &mut semio_framework_job::StepContext<'_>,
    ) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<Gis2dPlayApp>>, semio_framework_job::OriginalTurnFailure> {
        let original: Result<_, Fault> = (|| {
        if self.completed || input.command.command_id() != self.tool_id {
            return Err(Fault::from("gis-map-window-work-terminal"));
        }
        let window = input.context.and_then(|context| context.window_config.as_ref());
        let config = map_config::from_snapshot(window);
        let config_view = ConfigView { snapshot: input.config, window };
        let doc = ArtifactView::with_operation(input.snapshot, input.history, input.operation.clone());
        let selected = input.interaction.selection.get(GIS2D_INTERACTION_DOMAIN).map(|domain| domain.ids.clone()).unwrap_or_default();
        let mut emit = match input.command {
            Gis2dCommand::DeleteSelection(_) => delete_features(input.snapshot, &selected),
            Gis2dCommand::DuplicateSelection(_) => duplicate_features(input.snapshot, &selected),
            Gis2dCommand::JoinRoutes(_) => join_selected_routes(input.snapshot, &selected)?,
            Gis2dCommand::SplitRoute(payload) => split_route::apply(payload, input.snapshot, &selected)?,
            Gis2dCommand::ColourByAttribute(payload) => colour_emit(payload, input.snapshot, &selected)?,
            Gis2dCommand::ResetSelectionStyle(_) => reset_emit(input.snapshot, &selected)?,
            command => command.dispatch(&doc, &config_view)?,
        };
        gis2d_selection_notice(input.command, &mut emit, input.context.and_then(|context| context.view_state.as_deref()));
        if let Some(mutation) = gis2d_map_window_mutation(input.command, input.snapshot, &config, &selected) {
            let view = input.context.and_then(|context| context.view_state.as_deref()).ok_or_else(|| Fault::from("gis-map-window-view-required"))?;
            emit.window_config_mutations.push(map_config::addressed(view, mutation)?);
        }
        self.completed = true;
        Ok(semio_plugin::retained_command::ArtifactCommandWorkStep::Complete(emit))
    
        })();
        original.map_err(semio_framework_job::OriginalTurnFailure::from)
    }
}

pub struct Gis2dRetainedCommandJobFactory {
    pub keys: Vec<ToolFactoryKey>,
}

impl Gis2dRetainedCommandJobFactory {
    pub fn new(controller_id: &str) -> Self {
        Self { keys: GIS2D_RETAINED_TOOL_IDS.iter().map(|tool_id| ToolFactoryKey::new(controller_id, *tool_id)).collect() }
    }
}

impl ToolJobFactory for Gis2dRetainedCommandJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Gis2dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Gis2dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] {
        &self.keys
    }

    fn payload_schema_id(&self) -> &str {
        GIS2D_RETAINED_PAYLOAD_SCHEMA
    }

    fn classification(&self) -> InteractiveJobClassification {
        InteractiveJobClassification::Migrated
    }

    fn execution_contract(&self) -> ToolExecutionContract {
        gis2d_retained_contract()
    }

    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GIS2D_RETAINED_RAW_BYTES, checkpoint_resume: false);

}

impl ArtifactOwnedToolJobFactory for Gis2dRetainedCommandJobFactory {
    type Owner = EditorApp<Gis2dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = GIS2D_RETAINED_TOOL_IDS;
    const DOCUMENT_SCHEMA: &'static str = GIS_MAP_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = GIS2D_RETAINED_PUBLICATION_CONTRACTS;
}

impl Gis2dRetainedCommandJobFactory {
    pub(super) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Gis2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.gis.gismap@1/*#editor",
        artifact_schema: "gis.map",
        factory: "Gis2dRetainedCommandJobFactory",
        factory_type: Gis2dRetainedCommandJobFactory,
        contract: ToolExecutionContract::bounded_first_step(8_192, 64, 64, 16_384, 7_500),
        tools: [
            "setActiveExample", "patchPositions", "patchRoutes", "patchRoute", "addFeature", "moveFeature", "renameFeature", "setFeatureProperty", "deleteFeature", "deleteSelection", "toggleLayerVisibility", "fitWorld", "setCamera", "setRenderMode", "setVectorStyle", "setLodMode", "focusFeature", "setLayerStrokeScale", "openSource", "proposeBoundsRegion", "importMapFile", "drawFeature", "editVertex", "setFeatureStyle", "duplicateSelection", "goTo", "fitSelection", "moveLayer", "addFeatureProperty", "removeFeatureProperty", "splitRoute", "joinRoutes", "toggleSnapping", "selectByAttribute", "colourByAttribute", "resetSelectionStyle", "setTableView", "bufferSelection", "simplifySelection", "hullSelection", "centroidSelection", "uniteSelection", "intersectSelection", "subtractSelection",
        ]
    }
}

pub struct MapFileImportJobFactory {
    keys: [ToolFactoryKey; 1],
}

impl MapFileImportJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller_id, transfer::FILE_ACTION)] }
    }

    pub(super) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Gis2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.gis.gismap@1/*#editor",
        artifact_schema: "gis.map",
        factory: "MapFileImportJobFactory",
        factory_type: MapFileImportJobFactory,
        contract: ToolExecutionContract::resumable(transfer::MAX_WIRE_BYTES, 32, 4096, 2 * transfer::MAX_IMPORT_DATA_BYTES, 7_500, 64, 1),
        tools: ["importMapFileContent"]
    }
}

impl ToolJobFactory for MapFileImportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Gis2dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Gis2dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "gis.map.local-file.tool-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(transfer::MAX_WIRE_BYTES, 32, 4096, 2 * transfer::MAX_IMPORT_DATA_BYTES, 7_500, 64, 1)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: transfer::MAX_WIRE_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for MapFileImportJobFactory {
    type Owner = EditorApp<Gis2dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[transfer::FILE_ACTION];
    const DOCUMENT_SCHEMA: &'static str = GIS_MAP_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: transfer::FILE_ACTION, lanes: &[ArtifactToolPublicationLane::Artifact] }];
}

pub struct MapFileExportJobFactory {
    keys: [ToolFactoryKey; 1],
}

impl MapFileExportJobFactory {
    pub(super) fn new(controller_id: &str) -> Self {
        Self { keys: [ToolFactoryKey::new(controller_id, transfer::EXPORT_ACTION)] }
    }

    pub(super) fn proofs() -> Vec<semio_plugin::ArtifactBoundedFirstStepProof> {
        Self::bounded_first_step_tool_proofs()
    }

    semio_plugin::bounded_first_step_tool_proofs! {
        owner: EditorApp<Gis2dPlayApp>,
        owner_file: "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs",
        controller: "s.gis.gismap@1/*#editor",
        artifact_schema: "gis.map",
        factory: "MapFileExportJobFactory",
        factory_type: MapFileExportJobFactory,
        contract: ToolExecutionContract::resumable(GIS2D_RETAINED_RAW_BYTES, 32, 4096, transfer::MAX_EXPORT_BYTES, 7_500, 64, 1),
        tools: ["exportMapFile"]
    }
}

impl ToolJobFactory for MapFileExportJobFactory {
    type Payload = ArtifactRetainedCommandPayload<EditorApp<Gis2dPlayApp>>;
    type Job = ArtifactRetainedCommandJob<EditorApp<Gis2dPlayApp>>;

    fn keys(&self) -> &[ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "gis.map.local-file-download.tool-command.v1" }
    fn classification(&self) -> InteractiveJobClassification { InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> ToolExecutionContract {
        ToolExecutionContract::resumable(GIS2D_RETAINED_RAW_BYTES, 32, 4096, transfer::MAX_EXPORT_BYTES, 7_500, 64, 1)
    }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: GIS2D_RETAINED_RAW_BYTES, checkpoint_resume: false);
}

impl ArtifactOwnedToolJobFactory for MapFileExportJobFactory {
    type Owner = EditorApp<Gis2dPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[transfer::EXPORT_ACTION];
    const DOCUMENT_SCHEMA: &'static str = GIS_MAP_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = &[ArtifactToolPublicationContract { tool_id: transfer::EXPORT_ACTION, lanes: &[ArtifactToolPublicationLane::HostOnly] }];
}
//#endregion 🧵️RetainedCommands
//#endregion 🔖️Gis2dPlayApp

