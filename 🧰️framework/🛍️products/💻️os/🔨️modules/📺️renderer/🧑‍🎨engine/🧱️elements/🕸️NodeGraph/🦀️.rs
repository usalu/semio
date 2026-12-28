//! 🕸️ OS DAG render-session composition over neutral General scene records.
use semio_framework_surface_node_graph::{GraphPortRecord,GraphNodeRecord,GraphEdgeRecord,NodeGraphScenePayload,SelectionGather};
pub use canvas;
#[path = "🏷️marks/🦀️.rs"]
mod marks;
pub use marks::{drop_rows, free_wiring};
#[path = "⏳️evaluation/🦀️.rs"]
mod evaluation;
pub use evaluation::{graph_evaluation, GraphEvaluation, GraphEvaluationPhase};
#[path = "✋️provisional/🦀️.rs"]
mod provisional;
pub use provisional::{provisional_marks, provisional_nodes, ProvisionalMark, ProvisionalShape};
#[path = "🗒️annotations/🦀️.rs"]
mod annotations;
#[path = "📺️displays/🦀️.rs"]
mod displays;
pub use displays::{catalogue_displays, display_places, display_values, DisplayContent, DisplayDeclaration, DisplayPlace};
pub use annotations::{annotation_create_row, annotation_follow_rows, annotation_hue, annotation_key_intent, annotation_look, annotation_members, annotation_move_row, annotation_press, annotation_scope, AnnotationIntent, annotation_rows, clamp_annotation_size, parse_annotations, AnnotationBoxIndex, AnnotationLevel, AnnotationLook, AnnotationPart, AnnotationRect, CanvasAnnotation, ANNOTATION_TINT};
pub use semio_os_infinite_board::board::ports::directed_dag as dag;

use dag::{dag_screen_to_world, fit_node_size, DagHost};
use semio_os_infinite_directed_presentation::{DagCamera, DagHostSnapshot, DagHostSnapshotEdge};

use semio_os_infinite_directed_presentation::{DagNodeKind, DagNodeSpec, IoPortSpec};
use protocol::{DomainHover, DomainSelection, SelectionMethod};
use semio_ui_viewport::Viewport2d;
// 🌱️ `ToValue`/`FromValue` here is the first-party analog of `Serialize`/`Deserialize` below, for
// ticket 26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS.
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_pack_error::PackError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

//#region 🔖️ScenePayload
//#region ⚠️ Errors
/// ⚠️ Node-graph host errors — JSON decode failures plus passthrough of the underlying DAG engine's own error.
#[derive(Debug)]
pub enum NodeGraphError {
    Json(ValueError),
    Pack(PackError),
    Dag(dag::DagError),
}

impl std::fmt::Display for NodeGraphError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => error.fmt(formatter),
            Self::Pack(error) => error.fmt(formatter),
            Self::Dag(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for NodeGraphError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::Pack(error) => Some(error),
            Self::Dag(error) => Some(error),
        }
    }
}

fn json_error(error: serde_json::Error) -> NodeGraphError {
    NodeGraphError::Json(ValueError::new(ValueRefusalKind::InvalidValue, error.to_string()))
}

impl From<PackError> for NodeGraphError {
    fn from(error: PackError) -> Self {
        Self::Pack(error)
    }
}

impl From<dag::DagError> for NodeGraphError {
    fn from(error: dag::DagError) -> Self {
        Self::Dag(error)
    }
}
//#endregion ⚠️ Errors

fn port_label(port: &GraphPortRecord) -> String {
    port.label.clone().unwrap_or_else(|| {
        let segments: Vec<_> = port.id.split('@').collect();
        segments.last().map_or_else(|| port.id.clone(), |s| (*s).to_string())
    })
}

fn port_handle_id(port: &GraphPortRecord) -> String {
    port.id.rsplit_once('@').map(|(_, id)| id.to_string()).unwrap_or_else(|| port.id.clone())
}

fn port_to_io(port: &GraphPortRecord) -> IoPortSpec {
    let label = port_label(port);
    let mut spec = IoPortSpec::simple(port_handle_id(port), label);
    if let Some(code) = &port.code {
        spec.code = code.clone();
    }
    if let Some(abbrev) = &port.abbreviation {
        spec.abbreviation = abbrev.clone();
    }
    if let Some(full) = &port.full_name {
        spec.full_name = full.clone();
    }
    if let Some(kind) = &port.artifact_kind {
        spec.artifact_kind = Some(kind.clone());
    }
    if let Some(value_type) = &port.value_type {
        spec.value_type = Some(value_type.clone());
    }
    spec
}

fn node_record_to_spec(record: &GraphNodeRecord) -> DagNodeSpec {
    let name = record.label.clone().unwrap_or_else(|| record.id.clone());
    let abbreviation = name.chars().take(3).collect::<String>();
    let icon = record.icon.clone().unwrap_or_else(|| "emoji:🔷️".into());
    let x = record.x.unwrap_or(0.0);
    let y = record.y.unwrap_or(0.0);
    let width = record.width.unwrap_or(180.0);
    let height = record.height.unwrap_or(72.0);
    let inputs: Vec<IoPortSpec> = record.inputs.as_deref().unwrap_or(&[]).iter().map(port_to_io).collect();
    let outputs: Vec<IoPortSpec> = record.outputs.as_deref().unwrap_or(&[]).iter().map(port_to_io).collect();
    if let Some(instance_id) = &record.instance_id {
        let mut node = DagNodeSpec {
            id: record.id.clone(),
            name,
            abbreviation,
            icon: icon.clone(),
            x,
            y,
            width,
            height,
            kind: DagNodeKind::AppInstance { instance_id: instance_id.clone(), plugin_id: record.plugin_id.clone().unwrap_or_else(|| "app".into()), app_id: record.app_id.clone().unwrap_or_else(|| record.id.clone()), icon, inputs, outputs },
            ..Default::default()
        };
        fit_node_size(&mut node);
        return node;
    }
    let mut node = DagNodeSpec::computation(record.id.clone(), &name, &abbreviation, icon, inputs, outputs, false, false, x, y, width, height);
    node.name = name;
    node.abbreviation = abbreviation;
    fit_node_size(&mut node);
    node
}

/// 🕸️ Projects the typed `NodeGraphScene` records into the retained DAG host.
pub fn fixture_from_node_graph_records(nodes: &[GraphNodeRecord], edges: &[GraphEdgeRecord], viewport: Option<&Viewport2d>) -> DagHostSnapshot {
    let viewport = viewport.cloned().unwrap_or_default();
    DagHostSnapshot {
        schema: "dag.host_snapshot".into(),
        camera: DagCamera { x: viewport.x, y: viewport.y, zoom: viewport.zoom },
        nodes: nodes.iter().map(node_record_to_spec).collect(),
        edges: edges.iter().map(|edge| DagHostSnapshotEdge { id: edge.id.clone(), source: semio_os_infinite_directed_presentation::dag_endpoint(&edge.source_node_id, &edge.source_port_id), target: semio_os_infinite_directed_presentation::dag_endpoint(&edge.target_node_id, &edge.target_port_id), ..Default::default() }).collect(),
    }
}

/// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM W3c: `selection`/`hover` deleted —
/// they used to mirror whatever an app pushed in, duplicating the framework's own `InteractionState`.
/// [`GraphHost::sync_interaction`] reads the framework's `DomainSelection`/`DomainHover` for this
/// domain instead, kept as a call separate from geometry sync since interaction state changes far
/// more often than the node/edge content this payload still carries.
fn expand_payload_pack_fields(payload: &mut NodeGraphScenePayload) -> Result<(), NodeGraphError> {
    if let Some(json) = payload.preview_off_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.lod_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.controls_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.clusters_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.status_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.computing_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.capabilities_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    if let Some(json) = payload.host_snapshot_json.as_mut() {
        *json = store::pack_rt::scene_field_json_text(json)?;
    }
    Ok(())
}

fn payload_from_json(value:&Value)->Result<NodeGraphScenePayload,NodeGraphError>{
        Ok(NodeGraphScenePayload {
            nodes: value.get("nodes").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default(),
            edges: value.get("edges").cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default(),
            viewport: value.get("viewport").cloned().map(serde_json::from_value).transpose().map_err(json_error)?,
            preview_off_json: value.get("previewOffJson").and_then(|v| v.as_str()).map(str::to_string),
            lod_json: value.get("lodJson").and_then(|v| v.as_str()).map(str::to_string),
            controls_json: value.get("controlsJson").and_then(|v| v.as_str()).map(str::to_string),
            clusters_json: value.get("clustersJson").and_then(|v| v.as_str()).map(str::to_string),
            computing_json: value.get("computingJson").and_then(|v| v.as_str()).map(str::to_string),
            status_json: value.get("statusJson").and_then(|v| v.as_str()).map(str::to_string),
            capabilities_json: value.get("capabilitiesJson").and_then(|v| v.as_str()).map(str::to_string),
            host_snapshot_json: value.get("hostSnapshotJson").and_then(|v| v.as_str()).map(str::to_string),
        })
}
//#endregion 🔖️ScenePayload

/// 🎯️ Raw geometric hit-test result of one completed pick/marquee gesture — see
/// [`GraphHost::take_selection_gather`]. No merge/mode algebra lives on this type; the caller pairs it
/// with the active modifier→merge policy and dispatches ONE `interactionSelect`.
fn selection_method_from_dag_label(label: &str) -> SelectionMethod {
    match label {
        "lasso" => SelectionMethod::Lasso,
        _ => SelectionMethod::Rectangle,
    }
}

//#region 🔖️GraphHost
#[derive(Clone, Copy, Debug)]
pub struct GraphWheelPlan {
    revision: u64,
    expected: [f64; 3],
    next: [f64; 3],
}

impl GraphWheelPlan {
    pub fn camera(&self) -> [f64; 3] {
        self.next
    }
}

/// 🕸️ Retained generic node-graph host wrapping the DAG canvas engine.
pub struct GraphHost {
    /// 🧱️ (d) ephemeral working representation — hit-testing/layout structure rebuilt wholesale from
    /// `NodeGraphScenePayload` on every content-hash change (see [`GraphHost::sync_from_payload`]).
    /// Node positions/connections are real document content whose authoritative owner is OS `flow`'s
    /// `FlowHostSnapshot` (see module docstring); this field is a render-session mirror of it, not a second
    /// authoritative copy.
    pub dag: DagHost,
    /// 📇 (c) Preview/Effect — the app-static palette catalogue, pushed once per app instance through
    /// [`GraphHost::set_catalogue_json`] from the reserved `framework.section.catalogue` surface. It is
    /// NOT a scene field: with real operator sets installed it is ~100 KB against the 32 KiB fixed
    /// per-surface admission (ticket 26/09/09/PROCEDURAL-3D-END-TO-END §3.1). Never persisted.
    pub catalogue_json: String,
    /// 🎛️ (c) Preview/Effect — transient control-overlay UI state, never persisted.
    pub controls_json: String,
    /// 📡️ (c) Preview/Effect — transient capability-advertisement UI state, never persisted.
    pub capabilities_json: String,
    /// 🔗️ (d) runtime wiring — content-hash of the last-applied payload, so [`GraphHost::sync_from_payload`]
    /// only rebuilds `dag` when upstream content actually changed. `None` distinguishes the initial
    /// scene attach, whose typed viewport hydrates the live session once, from later scene echoes.
    last_payload_signature: Option<u64>,
    /// 📐️ (d) runtime wiring — the session viewport `(width, height, dpr)` last given to
    /// [`GraphHost::set_viewport`]. `dag` is rebuilt wholesale on every content change and a fresh
    /// `DagHost` starts at `1×1`, so the size is re-applied after every rebuild: without it the
    /// label overlay, hit testing and wheel anchoring all measured a 1×1 viewport while the GPU
    /// painted at the real size — every caption sat half a canvas away from its node.
    viewport_size: (u32, u32, f64),
    /// 🎯️ (c) Preview/Effect — the raw geometric hit-test result of the last completed pick/marquee
    /// gesture, read once by [`GraphHost::take_selection_gather`] so the caller can dispatch it as ONE
    /// batched `interactionSelect` — no merge algebra lives here, `next_selection` owns that.
    pending_gather: Option<SelectionGather>,
    /// ✋️ (c) Preview/Effect — every node's position at the screen-path press, so the release journals what the
    /// gesture moved as node-graph gesture records (design §13.3); empty outside a screen-path gesture.
    press_positions: Vec<(String, f64, f64)>,
    interaction_revision: u64,
    interaction_projection: Option<dag::DagInteractionProjection>,
}

impl Default for GraphHost {
    fn default() -> Self {
        Self::from_host_snapshot(DagHostSnapshot::default())
    }
}

impl GraphHost {
    pub fn from_host_snapshot(fixture: DagHostSnapshot) -> Self {
        let dag = DagHost::from_host_snapshot_without_layout(fixture);
        let interaction_projection = dag.graph.bounded_interaction_projection(0).ok();
        Self { dag, catalogue_json: String::new(), controls_json: String::new(), capabilities_json: String::new(), last_payload_signature: None, viewport_size: (1, 1, 1.0), pending_gather: None, press_positions: Vec::new(), interaction_revision: 0, interaction_projection }
    }

    fn refresh_interaction_projection(&mut self) {
        self.interaction_projection = self.dag.graph.bounded_interaction_projection(self.interaction_revision).ok();
    }

    fn payload_signature(payload: &NodeGraphScenePayload) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        format!("{:?}", payload.nodes).hash(&mut hasher);
        format!("{:?}", payload.edges).hash(&mut hasher);
        payload.preview_off_json.hash(&mut hasher);
        payload.lod_json.hash(&mut hasher);
        payload.computing_json.hash(&mut hasher);
        payload.status_json.hash(&mut hasher);
        hasher.finish()
    }

    /// 🛍️ Installs the app-static palette catalogue. Its own channel, not a scene field: the catalogue
    /// is published once per app instance on the reserved `framework.section.catalogue` retained
    /// surface, while [`Self::sync_from_payload`] runs on every scene change.
    pub fn set_catalogue_json(&mut self, json: &str) {
        self.catalogue_json.clear();
        self.catalogue_json.push_str(json);
    }

    pub fn sync_from_payload(&mut self, payload: &NodeGraphScenePayload) -> Result<(), NodeGraphError> {
        let signature = Self::payload_signature(payload);
        if self.last_payload_signature != Some(signature) {
            let shown = &self.dag.graph.host_snapshot.nodes;
            let arrives = shown.is_empty() && payload.nodes.len() > 1;
            let replaced = match (shown.first(), payload.nodes.first()) {
                (Some(previous), Some(incoming)) if previous.id != incoming.id => {
                    let shown_ids: std::collections::HashSet<&str> = shown.iter().map(|node| node.id.as_str()).collect();
                    !payload.nodes.iter().any(|node| shown_ids.contains(node.id.as_str()))
                }
                _ => false,
            };
            let viewport = if self.last_payload_signature.is_none() || arrives || replaced { payload.viewport } else { Some(self.viewport()) };
            let fixture = fixture_from_node_graph_records(&payload.nodes, &payload.edges, viewport.as_ref());
            let marks = std::mem::take(&mut self.dag.paint.marks);
            let declared = std::mem::take(&mut self.dag.pointer.drop_rows);
            let theme = self.dag.viewport.canvas_theme;
            let selected = self.dag.graph.selection_domains();
            self.dag = DagHost::from_host_snapshot_without_layout(fixture);
            self.dag.graph.set_selection_domains(&selected);
            self.dag.set_marks(marks);
            self.dag.pointer.drop_rows = declared;
            self.dag.viewport.canvas_theme = theme;
            let (width, height, dpr) = self.viewport_size;
            self.dag.viewport.set_viewport(width, height, dpr);
            self.last_payload_signature = Some(signature);
        }
        self.dag.graph.set_free_wiring(free_wiring(payload.capabilities_json.as_deref()));
        if let Some(preview_off_json) = &payload.preview_off_json {
            if let Ok(ids) = serde_json::from_str::<Vec<String>>(preview_off_json) {
                set_dimmed(&mut self.dag.graph, &mut self.dag.paint, &ids);
            }
        }
        if let Some(lod_json) = &payload.lod_json {
            if let Ok(value) = serde_json::from_str::<Value>(lod_json) {
                if let Some(automatic) = value.get("automatic").and_then(|v| v.as_bool()) {
                    self.dag.viewport.set_automatic_lod(automatic);
                }
                if let Some(label) = value.get("lod").and_then(|v| v.as_str()) {
                    self.dag.viewport.set_forced_draw_lod_label(label);
                }
                if let Some(distance) = value.get("proximityDistance").and_then(|v| v.as_f64()) {
                    self.dag.graph.set_proximity_distance(distance);
                }
                if let Some(visible) = value.get("gridVisible").and_then(|v| v.as_bool()) {
                    self.dag.viewport.set_grid_visible(visible);
                }
                if let Some(enabled) = value.get("gridSnapEnabled").and_then(|v| v.as_bool()) {
                    self.dag.viewport.set_grid_snap_enabled(enabled);
                }
                if let Some(factor) = value.get("gridFactor").and_then(|v| v.as_f64()) {
                    let _ = self.dag.viewport.set_grid_factor(factor);
                }
                if let Some(label) = value.get("forcedLabel").and_then(|v| v.as_str()) {
                    self.dag.viewport.set_forced_draw_lod_label(label);
                }
            }
        }
        if let Some(status_json) = &payload.status_json {
            let mut observe=|progress:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|progress.total<=64*1024;
            let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(256*1024,&mut observe);
            if let Ok(statuses)=semio_os_infinite_board::board::io::text::dag_input::decode_dag_node_statuses_json(status_json,&mut control){set_node_statuses(&mut self.dag.graph, &mut self.dag.paint, &statuses); statuses.retire_cold();}
        } else if let Some(computing_json) = &payload.computing_json {
            if let Ok(value) = serde_json::from_str::<Value>(computing_json) {
                let active = value.get("active").and_then(|v| v.as_str()).map(str::to_string);
                let stale: Vec<String> = value.get("stale").and_then(|v| v.as_array()).map(|items| items.iter().filter_map(|item| item.as_str().map(str::to_string)).collect()).unwrap_or_default();
                set_computing_progress(&mut self.dag.graph, &mut self.dag.paint, active.as_deref(), &stale);
            }
        }
        self.controls_json = payload.controls_json.clone().unwrap_or_default();
        self.capabilities_json = payload.capabilities_json.clone().unwrap_or_default();
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.refresh_interaction_projection();
        Ok(())
    }

    pub fn sync_from_scene_json(&mut self, scene_json: &str) -> Result<(), NodeGraphError> {
        let value: Value = serde_json::from_str(scene_json).map_err(json_error)?;
        self.sync_from_scene_value(&value)
    }

    pub fn sync_from_scene_pack(&mut self, bytes: &[u8]) -> Result<(), NodeGraphError> {
        let dsl = store::pack_rt::decode_wire_value(bytes).or_else(|_| store::pack_rt::decode_pack_value(bytes))?;
        let value = store::pack_rt::dsl_value_to_json(dsl);
        self.sync_from_scene_value(&value)
    }

    fn sync_from_scene_value(&mut self, value: &Value) -> Result<(), NodeGraphError> {
        let mut payload = payload_from_json(value)?;
        expand_payload_pack_fields(&mut payload)?;
        self.sync_from_payload(&payload)?;
        if let Some(viewport) = payload.viewport.as_ref().filter(|_| value.get("viewportFollows").and_then(Value::as_bool) == Some(true)) {
            self.dag.graph.set_camera(viewport.x, viewport.y, viewport.zoom);
        }
        self.dag.set_marks(dag::DagMarks::from_json(&value.get("marks").map(Value::to_string).unwrap_or_default()));
        let editable = value.get("editable").and_then(Value::as_bool) != Some(false);
        self.dag.pointer.drop_rows = if editable { drop_rows(payload.capabilities_json.as_deref()) } else { Default::default() };
        Ok(())
    }

    pub fn paint_scene(&self, scene: &mut canvas::Scene, width: u32, height: u32, dpr: f64) {
        self.dag.paint_scene(scene, width, height, dpr);
    }

    pub fn set_viewport(&mut self, width: u32, height: u32, dpr: f64) {
        self.viewport_size = (width, height, dpr);
        self.dag.viewport.set_viewport(width, height, dpr);
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.refresh_interaction_projection();
    }

    pub fn viewport(&self) -> Viewport2d {
        let camera = &self.dag.graph.host_snapshot.camera;
        Viewport2d { x: camera.x, y: camera.y, zoom: camera.zoom }
    }

    /// 🎯️ Projects selected semantic node identities.
    pub fn selected_node_ids(&self)->Vec<String>{self.dag.graph.selected_node_ids()}

    pub fn hovered_node_id(&self) -> Option<String> {
        hovered_node_id(&self.dag.viewport, &self.dag.graph)
    }

    /// 🖱️ Projects channel hover and live wire refusal facts.
    pub fn hover_facts(&self)->semio_os_infinite_board::board::schema::dag_input::DagHoverFacts{self.dag.graph.hover_facts()}

    pub fn label_overlay_paint_state_json(&self) -> Result<String, NodeGraphError> {
        Ok(self.dag.label_overlay_paint_state_json()?)
    }

    pub fn wheel_screen(&mut self, sx: f64, sy: f64, delta_x: f64, delta_y: f64, zoom_gesture: bool) {
        let plan = self.plan_wheel(sx, sy, delta_x, delta_y, zoom_gesture);
        let _ = self.commit_wheel(plan);
    }

    /// 🖱️ One wheel step as a camera plan: a zoom gesture scales about the cursor, anything else pans
    /// BOTH axes — a trackpad's horizontal scroll and a two-finger pinch's sideways drift arrive as
    /// `delta_x` and move the camera exactly like `delta_y` moves it vertically.
    pub fn plan_wheel(&self, sx: f64, sy: f64, delta_x: f64, delta_y: f64, zoom_gesture: bool) -> GraphWheelPlan {
        let cam = &self.dag.graph.host_snapshot.camera;
        let expected = [cam.x, cam.y, cam.zoom];
        let next = if !zoom_gesture {
            let zoom = cam.zoom.max(1e-9);
            [cam.x - delta_x / zoom, cam.y - delta_y / zoom, zoom]
        } else {
            let (wx, wy) = dag_screen_to_world(&self.dag.viewport, &self.dag.graph, sx, sy);
            let new_zoom = (cam.zoom * if delta_y < 0.0 { 1.1 } else { 0.9 }).clamp(0.05, 8.0);
            [wx - (wx - cam.x) * (new_zoom / cam.zoom), wy - (wy - cam.y) * (new_zoom / cam.zoom), new_zoom]
        };
        GraphWheelPlan { revision: self.interaction_revision, expected, next }
    }

    pub fn commit_wheel(&mut self, plan: GraphWheelPlan) -> bool {
        let cam = &self.dag.graph.host_snapshot.camera;
        if self.interaction_revision != plan.revision || [cam.x.to_bits(), cam.y.to_bits(), cam.zoom.to_bits()] != [plan.expected[0].to_bits(), plan.expected[1].to_bits(), plan.expected[2].to_bits()] {
            return false;
        }
        self.dag.graph.set_camera(plan.next[0], plan.next[1], plan.next[2]);
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.refresh_interaction_projection();
        true
    }

    /// 🖱️ Re-seeds the bounded pointer-plan projection after a SCREEN-path gesture mutated this host
    /// directly (drawing a wire, dragging the minimap viewport, dragging an inline widget) — without
    /// it `plan_pointer` answers `Unsupported` for the rest of the session, because its stored
    /// projection is a revision behind and nothing else on that path bumps it back into step.
    pub fn resync_interaction_projection(&mut self) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.refresh_interaction_projection();
    }

    /// 🫳️ Whether this host is mid-way through a BOUNDED gesture — a node drag, a marquee or a pan
    /// started by `commit_pointer` and not yet released. A gesture belongs to the path that started it.
    pub fn bounded_pointer_gesture_active(&self) -> bool {
        self.interaction_projection.is_some_and(|projection| projection.gesture_active())
    }

    pub fn plan_pointer(&self, intent: dag::DagPointerIntent) -> Result<dag::DagPointerPlan, dag::DagInteractionPlanFault> {
        let projection = self.interaction_projection.ok_or(dag::DagInteractionPlanFault::NodeCredits)?;
        if projection.revision() != self.interaction_revision {
            return Err(dag::DagInteractionPlanFault::Unsupported);
        }
        derive_pointer_plan(&self.dag.viewport, &self.dag.graph, &self.dag.minimap, projection, intent)
    }

    pub fn commit_pointer(&mut self, plan: dag::DagPointerPlan) -> bool {
        if self.interaction_revision != plan.expected_revision() {
            return false;
        }
        self.press_positions.clear();
        self.dag.graph.apply_pointer_plan(&plan);
        self.interaction_projection = Some(*plan.projection());
        self.interaction_revision = plan.projection().revision();
        true
    }

    pub fn pointer_projection_snapshot(&self, plan: &dag::DagPointerPlan) -> Result<dag::DagPointerSnapshot, dag::DagInteractionPlanFault> {
        let projection = plan.projection();
        let mut bytes = 0usize;
        for id in self.dag.graph.projection_selected_id_refs(projection).chain(self.dag.graph.projection_hovered_id_ref(projection)) {
            bytes = bytes.checked_add(id.len()).ok_or(dag::DagInteractionPlanFault::StringCredits)?;
            if bytes > 16 * 1024 {
                return Err(dag::DagInteractionPlanFault::StringCredits);
            }
        }
        Ok(dag::DagPointerSnapshot { node_ids: self.dag.graph.projection_selected_id_refs(projection).map(str::to_owned).collect(), hovered_id: self.dag.graph.projection_hovered_id_ref(projection).map(str::to_owned), camera: projection.camera() })
    }

    pub fn pointer_down_screen(&mut self, position: [f64; 2], button: u8, shift: bool, ctrl_or_meta: bool, alt: bool, pan: bool) {
        let [sx, sy] = position;
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.press_positions = if pan { Vec::new() } else { self.dag.graph.node_positions() };
        self.dag.pointer_down_screen(sx, sy, button, shift, ctrl_or_meta, alt, pan);
    }

    pub fn pointer_move_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.dag.pointer_move_screen(sx, sy, shift, ctrl_or_meta, alt);
    }

    /// 🕹️ ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM W3c: the DAG engine still owns
    /// geometric hit-testing (plain pick, rectangle/lasso marquee) — that stays here, it is not
    /// selection algebra. What changed: the resulting hit ids no longer become this host's committed
    /// selection by themselves. They are captured into `pending_gather` for the caller to read via
    /// [`GraphHost::take_selection_gather`] and dispatch as ONE batched `interactionSelect`; the
    /// os-kernel `next_selection` machine (not this file) applies merge/mode algebra, and the result
    /// flows back down through [`GraphHost::sync_interaction`] to become what actually paints.
    pub fn pointer_up_screen(&mut self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        let was_marquee = !self.dag.graph.preselect_widget_ids().is_empty();
        let method = if was_marquee { selection_method_from_dag_label(self.dag.graph.selection_preview_method()) } else { SelectionMethod::Pick };
        self.dag.pointer_up_screen(sx, sy, shift, ctrl_or_meta, alt);
        let baseline = std::mem::take(&mut self.press_positions);
        if self.dag.graph.journal_moves_since(&dag::dag_drag_gesture_id(self.interaction_revision), &baseline).is_err() {
            self.dag.graph.restore_node_positions(&baseline);
        }
        let target_ids = self.dag.graph.selected_node_ids();
        self.pending_gather = if target_ids.is_empty() { None } else { Some(SelectionGather { target_ids, method }) };
    }

    /// 🔗️ Drains what the last gesture did to the graph as the `nodeGraphEdit` arguments the renderer dispatches
    /// (`dag::dag_graph_edit_rows_json`, design §13.3) — never the whole fixture.
    pub fn take_graph_edits_json(&mut self) -> String {
        let edits = self.dag.graph.take_graph_edits();
        let refusal = self.dag.graph.take_journal_refusal();
        dag::dag_graph_edit_rows_json(&edits, refusal)
    }

    pub fn pointer_cancel_screen(&mut self) {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.press_positions.clear();
        self.pending_gather = None;
        self.dag.pointer_cancel_screen();
        self.refresh_interaction_projection();
    }

    /// 🎯️ Reads (and clears) the batch of node ids the last completed pick/marquee gesture hit — the
    /// caller turns this into ONE `interactionSelect{targets,method,merge}` dispatch, applying the
    /// modifier→merge policy itself (this host receives no merge concept, only raw geometry).
    pub fn take_selection_gather(&mut self) -> Option<SelectionGather> {
        self.pending_gather.take()
    }

    /// 🕹️ Reads the framework's current selection/hover for this domain and applies it to the paint
    /// backend — replaces the deleted `set_hover`/`set_hover_channel`/scene-payload push path. Called
    /// at render time, independent of geometry sync (interaction state changes far more often).
    pub fn sync_interaction(&mut self, selection: Option<&DomainSelection>, hover: Option<&DomainHover>) {
        let ids: Vec<String> = selection.map(|selection| selection.ids.clone()).unwrap_or_default();
        self.dag.graph.set_selection(&ids);
        let hover_id = hover.and_then(|hover| hover.ids.first()).map(String::as_str);
        self.dag.graph.set_hover(hover_id);
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        self.refresh_interaction_projection();
    }

    pub fn pick_targets_at_screen_json(&self, sx: f64, sy: f64) -> String {
        dag_pick_targets_at_screen_json(&self.dag.viewport, &self.dag.graph, sx, sy)
    }

    /// 🎯️ Screen-space geometry for a live entity (`domain`/`id` in the pick-target grammar) —
    /// see `DagHost::entity_screen_json`. Powers introduction-demonstration semantic targeting.
    pub fn entity_screen_json(&self, domain: &str, id: &str) -> String {
        entity_screen_json(&self.dag.viewport, &self.dag.graph, domain, id)
    }

    /// 📐️ Aligns or distributes the selection and journals what it moved as node-graph gesture records (design §13.3),
    /// which [`Self::take_graph_edits_json`] drains; an align whose records outgrow one dispatch is refused whole and every
    /// node stays where it was.
    pub fn align_selection(&mut self, mode: &str) -> Result<(), NodeGraphError> {
        self.interaction_revision = self.interaction_revision.wrapping_add(1);
        let baseline = self.dag.graph.node_positions();
        self.dag.graph.align_selection(mode)?;
        if self.dag.graph.journal_moves_since(&dag::dag_drag_gesture_id(self.interaction_revision), &baseline).is_err() {
            self.dag.graph.restore_node_positions(&baseline);
        }
        Ok(())
    }

    pub fn host_snapshot_json(&self) -> Result<String, NodeGraphError> {
        Ok(self.dag.graph.host_snapshot_json()?)
    }

    pub fn set_canvas_theme_dark(&mut self, dark: bool) {
        self.dag.viewport.canvas_theme = dag::CanvasPalette::from_board_palette(if dark { &ui_styling::BOARD_DARK } else { &ui_styling::BOARD_LIGHT });
    }
}

/// 🧹 Incremental exact-owner retirement for one retained graph host.
pub struct GraphHostRetirement {
    dag: Option<dag::DagHostRetirement>,
    catalogue_json: String,
    controls_json: String,
    capabilities_json: String,
    pending_gather: Option<SelectionGather>,
    press_positions: Vec<(String, f64, f64)>,
    interaction_projection: Option<dag::DagInteractionProjection>,
    terminal: bool,
}

impl GraphHostRetirement {
    pub fn new(host: GraphHost) -> Self {
        let GraphHost { dag, catalogue_json, controls_json, capabilities_json, last_payload_signature: _, viewport_size: _, pending_gather, press_positions, interaction_revision: _, interaction_projection } = host;
        Self { dag: Some(dag::DagHostRetirement::new(dag)), catalogue_json, controls_json, capabilities_json, pending_gather, press_positions, interaction_projection, terminal: false }
    }

    pub fn close_step(&mut self, context: &mut semio_framework_job::StepContext<'_>) -> bool {
        if context.should_yield() {
            return false;
        }
        if let Some(dag) = self.dag.as_mut() {
            if dag.terminal_is_empty() {
                self.dag = None;
                context.consume_fuel(1);
                return false;
            }
            let bytes = context.retained_grant().maximum_copy_bytes;
            let demand = dag.next_close_demand(bytes).expect("graph host DAG close demand");
            semio_framework_job::close_original_effect_step(context, demand, |effect| dag.close_step(bytes, effect)).expect("graph host DAG retirement");
            context.consume_fuel(1);
            return false;
        }
        if self.catalogue_json.pop().is_some() || self.controls_json.pop().is_some() || self.capabilities_json.pop().is_some() {
            context.consume_fuel(1);
            return false;
        }
        if let Some(gather) = self.pending_gather.as_mut() {
            if gather.target_ids.last_mut().is_some_and(|id| id.pop().is_some()) {
                context.consume_fuel(1);
                return false;
            }
            if gather.target_ids.pop().is_some() {
                context.consume_fuel(1);
                return false;
            }
            self.pending_gather = None;
            context.consume_fuel(1);
            return false;
        }
        if self.press_positions.pop().is_some() {
            context.consume_fuel(1);
            return false;
        }
        if self.interaction_projection.take().is_some() {
            context.consume_fuel(1);
            return false;
        }
        self.terminal = true;
        context.consume_fuel(1);
        true
    }

    pub fn terminal_nonopaque_is_empty(&self) -> bool {
        self.terminal && self.dag.is_none() && self.catalogue_json.is_empty() && self.controls_json.is_empty() && self.capabilities_json.is_empty() && self.pending_gather.is_none() && self.press_positions.is_empty() && self.interaction_projection.is_none()
    }
}

impl Drop for GraphHostRetirement {
    fn drop(&mut self) {
        debug_assert!(self.terminal_nonopaque_is_empty(), "GraphHostRetirement must reach terminal-empty before release");
    }
}
//#endregion 🔖️GraphHost

//#region 🔖️Wasm
// 🌉️ `target_arch = "wasm32"` is TRUE for `wasm32-wasip2` too; this session bridge is
// browser-only (attaches an `HtmlCanvasElement`), so it is narrowed to exclude the WASI
// component target.
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
mod wasm_session {
    use super::*;
    use semio_framework_async::browser::future_to_promise;
    use std::cell::RefCell;
    use std::rc::Rc;
    use wasm_bindgen::prelude::*;
    use web_sys::HtmlCanvasElement;

    struct GraphSessionInner {
        host: GraphHost,
        gpu: canvas::gpu_session::CanvasGpuSession,
        width: u32,
        height: u32,
        dpr: f64,
        gate: canvas::frame_gate::FrameGate,
        scenes: canvas::frame_gate::RevisionCache<canvas::Scene>,
    }

    #[wasm_bindgen]
    pub struct GraphSession {
        state: Rc<RefCell<GraphSessionInner>>,
    }

    impl GraphSession {
        fn mutate(&self) -> std::cell::RefMut<'_, GraphSessionInner> {
            let mut state = self.state.borrow_mut();
            state.gate.invalidate();
            state
        }
    }

    #[wasm_bindgen]
    impl GraphSession {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Self {
            Self { state: Rc::new(RefCell::new(GraphSessionInner { host: GraphHost::default(), gpu: canvas::gpu_session::CanvasGpuSession::default(), width: 1, height: 1, dpr: 1.0, gate: canvas::frame_gate::FrameGate::default(), scenes: canvas::frame_gate::RevisionCache::default() })) }
        }

        #[wasm_bindgen(js_name = syncFromSceneJson)]
        pub fn sync_from_scene_json(&self, json: &str) -> Result<(), JsValue> {
            self.mutate().host.sync_from_scene_json(json).map_err(|e| JsValue::from_str(&e.to_string()))
        }

        #[wasm_bindgen(js_name = syncFromScenePack)]
        pub fn sync_from_scene_pack(&self, bytes: &[u8]) -> Result<(), JsValue> {
            self.mutate().host.sync_from_scene_pack(bytes).map_err(|e| JsValue::from_str(&e.to_string()))
        }

        #[wasm_bindgen(js_name = attachCanvas)]
        pub fn attach_canvas(&mut self, canvas: HtmlCanvasElement, logical_w: u32, logical_h: u32, dpr: f64) -> js_sys::Promise {
            let inner = self.state.clone();
            let lw = logical_w.max(1);
            let lh = logical_h.max(1);
            let dpr = dpr.max(1.0);
            let pw = ((lw as f64 * dpr).round() as u32).max(1);
            let ph = ((lh as f64 * dpr).round() as u32).max(1);
            future_to_promise(async move {
                let admission = canvas::gpu_session::CanvasGpuSession::open_canvas(canvas.clone(), pw, ph).await.map_err(|err| JsValue::from_str(&err))?;
                let mut g = inner.borrow_mut();
                g.gate.invalidate();
                g.width = lw;
                g.height = lh;
                g.dpr = dpr;
                g.host.set_viewport(lw, lh, dpr);
                g.gpu.finish_attach(admission);
                Ok(JsValue::UNDEFINED)
            })
        }

        #[wasm_bindgen(js_name = gpuReady)]
        pub fn gpu_ready(&self) -> bool {
            self.state.borrow().gpu.gpu_ready()
        }

        #[wasm_bindgen(js_name = setSize)]
        pub fn set_size(&mut self, width: u32, height: u32, dpr: f64) {
            let mut inner = self.mutate();
            inner.width = width.max(1);
            inner.height = height.max(1);
            inner.dpr = dpr.max(1.0);
            let (w, h, d) = (inner.width, inner.height, inner.dpr);
            inner.host.set_viewport(w, h, d);
            let pw = ((w as f64 * d).round() as u32).max(1);
            let ph = ((h as f64 * d).round() as u32).max(1);
            inner.gpu.resize_surface(pw, ph);
        }

        #[wasm_bindgen(js_name = setCanvasThemeJson)]
        pub fn set_canvas_theme_json(&mut self, json: &str) {
            let mut accepted = |_| true;
            let mut control = semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(64 * 1024, &mut accepted);
            if let Ok(overlay) = semio_os_infinite_board::board::io::text::palette::decode_board_palette_overlay_json(json, &mut control) {
                match &mut self.mutate().host.dag { __host => dag_set_canvas_palette(&mut __host.viewport, &mut __host.paint, &overlay) };
            }
        }

        #[wasm_bindgen(js_name = renderFrame)]
        pub fn render_frame(&self) -> Result<(), JsValue> {
            let mut inner = self.state.borrow_mut();
            let GraphSessionInner { host, gpu, width, height, dpr, gate, scenes } = &mut *inner;
            let pending = host.dag.paint.computing_active.is_some() || !host.dag.paint.computing_stale.is_empty();
            gate.frame(pending, |revision| {
                let clear = host.dag.viewport.canvas_theme.raster_clear;
                let scene = scenes.get_or_build(revision, || {
                    let mut scene = canvas::Scene::new();
                    host.paint_scene(&mut scene, *width, *height, *dpr);
                    canvas::render::scale_scene_for_device_pixel_ratio(scene, *dpr)
                });
                gpu.render_frame(revision, scene, clear)
            }).map(|_| ())
        }

        #[wasm_bindgen(js_name = pointerDownScreen)]
        pub fn pointer_down_screen(&self, sx: f64, sy: f64, button: u8, shift: bool, ctrl_or_meta: bool, alt: bool) {
            self.mutate().host.pointer_down_screen([sx, sy], button, shift, ctrl_or_meta, alt, false);
        }

        #[wasm_bindgen(js_name = pointerMoveScreen)]
        pub fn pointer_move_screen(&self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
            self.mutate().host.dag.pointer_move_screen(sx, sy, shift, ctrl_or_meta, alt);
        }

        #[wasm_bindgen(js_name = pointerUpScreen)]
        pub fn pointer_up_screen(&self, sx: f64, sy: f64, shift: bool, ctrl_or_meta: bool, alt: bool) {
            self.mutate().host.pointer_up_screen(sx, sy, shift, ctrl_or_meta, alt);
        }

        #[wasm_bindgen(js_name = pointerCancelScreen)]
        pub fn pointer_cancel_screen(&self) {
            self.mutate().host.pointer_cancel_screen();
        }

        #[wasm_bindgen(js_name = wheelScreen)]
        pub fn wheel_screen(&self, sx: f64, sy: f64, delta_x: f64, delta_y: f64, zoom_gesture: bool) {
            self.mutate().host.wheel_screen(sx, sy, delta_x, delta_y, zoom_gesture);
        }

        #[wasm_bindgen(js_name = labelOverlayPaintStateJson)]
        pub fn label_overlay_paint_state_json(&self) -> Result<String, JsValue> {
            self.state.borrow().host.dag.label_overlay_paint_state_json().map_err(|e| JsValue::from_str(&e.to_string()))
        }

        #[wasm_bindgen(js_name = sliderOverlayStateJson)]
        pub fn slider_overlay_state_json(&self) -> Result<String, JsValue> {
            match &self.state.borrow().host.dag { __host => slider_overlay_state_json(&__host.viewport, &__host.graph) }.map_err(|e| JsValue::from_str(&e.to_string()))
        }

        #[wasm_bindgen(js_name = selectionUnionBoundsScreenJson)]
        pub fn selection_union_bounds_screen_json(&self) -> String {
            match &self.state.borrow().host.dag { __host => selection_union_bounds_screen_json(&__host.viewport, &__host.graph) }
        }

        #[wasm_bindgen(js_name = selectionPreviewPointsJson)]
        pub fn selection_preview_points_json(&self) -> String {
            self.state.borrow().host.dag.graph.selection_preview_points_json()
        }

        #[wasm_bindgen(js_name = selectionPreviewCrossing)]
        pub fn selection_preview_crossing(&self) -> bool {
            self.state.borrow().host.dag.graph.selection_preview_crossing()
        }

        #[wasm_bindgen(js_name = selectionPreviewMethod)]
        pub fn selection_preview_method(&self) -> String {
            self.state.borrow().host.dag.graph.selection_preview_method().to_string()
        }

        #[wasm_bindgen(js_name = selectedNodeIds)]
        pub fn selected_node_ids(&self) -> js_sys::Array {
            let ids = js_sys::Array::new();
            for id in self.state.borrow().host.dag.graph.selected_node_id_refs() {
                ids.push(&JsValue::from_str(id));
            }
            ids
        }

        #[wasm_bindgen(js_name = hoveredNodeId)]
        pub fn hovered_node_id(&self) -> Option<String> {
            self.state.borrow().host.hovered_node_id()
        }

        #[wasm_bindgen(js_name = hoveredChannelJson)]
        pub fn hovered_channel_json(&self) -> Result<String,JsValue> {
            let mut observe=|progress:semio_framework_value::native_encoding::NativeEncodeProgress|progress.owned_bytes<=256*1024;
            let mut control=semio_framework_value::NativeEncodeControl::new(256*1024,&mut observe);
            semio_os_infinite_board::board::io::text::dag_input::encode_dag_hover_json(&self.state.borrow().host.hover_facts(),&mut control).map_err(|error|JsValue::from_str(&error.to_string()))
        }

        #[wasm_bindgen(js_name = viewport)]
        pub fn viewport(&self) -> js_sys::Object {
            let viewport = self.state.borrow().host.viewport();
            let object = js_sys::Object::new();
            js_sys::Reflect::set(&object, &JsValue::from_str("x"), &JsValue::from_f64(viewport.x)).expect("viewport x property");
            js_sys::Reflect::set(&object, &JsValue::from_str("y"), &JsValue::from_f64(viewport.y)).expect("viewport y property");
            js_sys::Reflect::set(&object, &JsValue::from_str("zoom"), &JsValue::from_f64(viewport.zoom)).expect("viewport zoom property");
            object
        }

        #[wasm_bindgen(js_name = lodScaleJson)]
        pub fn lod_scale_json(&self) -> String {
            dag::dag_lod_scale_json()
        }

        #[wasm_bindgen(js_name = drawLodLabel)]
        pub fn draw_lod_label(&self) -> String {
            match &self.state.borrow().host.dag { __host => dag_draw_lod_label(&__host.viewport, &__host.graph) }.to_string()
        }

        #[wasm_bindgen(js_name = setAutomaticLod)]
        pub fn set_automatic_lod(&self, enabled: bool) {
            self.mutate().host.dag.viewport.set_automatic_lod(enabled);
        }

        #[wasm_bindgen(js_name = setForcedDrawLodLabel)]
        pub fn set_forced_draw_lod_label(&self, label: &str) {
            self.mutate().host.dag.viewport.set_forced_draw_lod_label(label);
        }

        #[wasm_bindgen(js_name = setGhostNodeJson)]
        pub fn set_ghost_node_json(&self, json: &str) {
            if json.trim().is_empty() {
                self.mutate().host.dag.pointer.set_ghost_node(None);
                return;
            }
            if let Ok(node) = semio_framework_pack_json::from_json_str::<DagNodeSpec>(json, semio_framework_pack_json::JsonMemberPolicy::Reject) {
                self.mutate().host.dag.pointer.set_ghost_node(Some(node));
            }
        }

        #[wasm_bindgen(js_name = clearGhostNode)]
        pub fn clear_ghost_node(&self) {
            self.mutate().host.dag.pointer.set_ghost_node(None);
        }

        #[wasm_bindgen(js_name = pickTargetsAtScreenJson)]
        pub fn pick_targets_at_screen_json(&self, sx: f64, sy: f64) -> String {
            match &self.state.borrow().host.dag { __host => dag_pick_targets_at_screen_json(&__host.viewport, &__host.graph, sx, sy) }
        }

        #[wasm_bindgen(js_name = entityScreenJson)]
        pub fn entity_screen_json(&self, domain: &str, id: &str) -> String {
            match &self.state.borrow().host.dag { __host => entity_screen_json(&__host.viewport, &__host.graph, domain, id) }
        }

        /// 🕹️ Replaces the deleted `setHover`/`setHoverChannel` push-setters — `selectedIdsJson`/
        /// `hoveredId` are the caller's resolved `DomainSelection.ids`/`DomainHover.ids.first()` for
        /// this domain, read from the framework's `InteractionState` at render time, not pushed
        /// arbitrarily from app code.
        #[wasm_bindgen(js_name = syncInteraction)]
        pub fn sync_interaction(&self, selected_ids_json: &str, hovered_id: Option<String>) -> Result<(), JsValue> {
            let ids: Vec<String> = if selected_ids_json.trim().is_empty() { Vec::new() } else { serde_json::from_str(selected_ids_json).map_err(|e| JsValue::from_str(&e.to_string()))? };
            let selection = DomainSelection { granularity: String::new(), ids, anchor_id: None };
            let hover = hovered_id.map(|id| DomainHover { channel: "pointer".into(), ids: vec![id] });
            self.mutate().host.sync_interaction(Some(&selection), hover.as_ref());
            Ok(())
        }

        /// 🎯️ Drains the last completed pick/marquee gesture's raw hit targets — the JS host pairs
        /// this with its own modifier→merge policy and dispatches ONE `interactionSelect`.
        #[wasm_bindgen(js_name = takeSelectionGatherJson)]
        pub fn take_selection_gather_json(&self) -> Option<String> {
            self.mutate().host.take_selection_gather().map(|gather| serde_json::to_string(&gather).unwrap_or_else(|_| "null".into()))
        }

        #[wasm_bindgen(js_name = alignSelection)]
        pub fn align_selection(&self, mode: &str) -> Result<(), JsValue> {
            self.mutate().host.align_selection(mode).map_err(|e| JsValue::from_str(&e.to_string()))
        }

        /// 🔗️ Drains the last gesture's (or align's) graph edits as the `nodeGraphEdit` arguments to dispatch.
        #[wasm_bindgen(js_name = takeGraphEditsJson)]
        pub fn take_graph_edits_json(&self) -> String {
            self.mutate().host.take_graph_edits_json()
        }

        #[wasm_bindgen(js_name = hostSnapshotJson)]
        pub fn host_snapshot_json(&self) -> Result<String, JsValue> {
            self.state.borrow().host.host_snapshot_json().map_err(|e| JsValue::from_str(&e.to_string()))
        }

        #[wasm_bindgen(js_name = takePendingOpenInstanceId)]
        pub fn take_pending_open_instance_id(&self) -> Option<String> {
            dag_take_pending_open_instance_id(&mut self.mutate().host.dag.pointer)
        }

        #[wasm_bindgen(js_name = screenToWorld)]
        pub fn screen_to_world(&self, x: f64, y: f64) -> js_sys::Array {
            let (wx, wy) = dag_screen_to_world(&self.state.borrow().host.dag.viewport, &self.state.borrow().host.dag.graph, x, y);
            let out = js_sys::Array::new();
            out.push(&JsValue::from_f64(wx));
            out.push(&JsValue::from_f64(wy));
            out
        }

        #[wasm_bindgen(js_name = worldFromScreen)]
        pub fn world_from_screen(&self, x: f64, y: f64) -> js_sys::Array {
            self.screen_to_world(x, y)
        }

        #[wasm_bindgen(js_name = selectAll)]
        pub fn select_all(&self) {
            self.mutate().host.dag.graph.select_all();
        }

        #[wasm_bindgen(js_name = deleteSelection)]
        pub fn delete_selection(&self) {
            self.mutate().host.dag.graph.delete_selected();
        }

        #[wasm_bindgen(js_name = cancelAreaSelect)]
        pub fn cancel_area_select(&self) {
            self.mutate().host.dag.graph.cancel_area_select();
        }

        #[wasm_bindgen(js_name = reorganize)]
        pub fn reorganize(&self,options_json:&str,maximum_bytes:u32,maximum_work:u32,progress:js_sys::Function)->Result<(),JsValue>{
            let report=|phase:&str,completed:u64|progress.call2(&JsValue::NULL,&JsValue::from_str(phase),&JsValue::from_f64(completed as f64)).map(|v|v.as_bool().unwrap_or(false)).unwrap_or(false);
            let mut decoding=|p:semio_framework_value_native_owned::native_decoding::NativeDecodeProgress|report("decode",p.completed as u64);let mut decode=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(maximum_bytes as usize,&mut decoding);
            let opts=semio_os_infinite_board::board::io::text::layout::decode_dag_options_json(options_json,&mut decode).map_err(|e|JsValue::from_str(&e.to_string()))?;
            let mut working=|p:semio_os_infinite_board::board::schema::layout::LayoutProgress|report("layout",p.completed);let mut work=semio_os_infinite_board::board::schema::layout::LayoutControl::new(maximum_work as u64,&mut working);
            self.mutate().host.dag.graph.reorganize(&opts,&mut work).map_err(|e|JsValue::from_str(&e.to_string()))
        }
    }
}

#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
pub use wasm_session::GraphSession;
//#endregion 🔖️Wasm

//#region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🔖️Tests

#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
use dag::{dag_take_pending_open_instance_id};
use semio_os_infinite_board_dag_graph::{dag_pick_targets_at_screen_json, entity_screen_json, hovered_node_id};
use semio_os_infinite_board_dag_host::{derive_pointer_plan, set_computing_progress, set_dimmed, set_node_statuses};
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
use semio_os_infinite_board_dag_graph::{dag_draw_lod_label, selection_union_bounds_screen_json, slider_overlay_state_json};
#[cfg(all(target_arch = "wasm32", not(target_env = "p2")))]
use semio_os_infinite_board_dag_host::dag_set_canvas_palette;
