//! 🎯️ World3d tool pick cursor: finds what a click takes while a tool asks for operands, a bounded number of primitives per step.
//!
//! The rules are those of `world3dToolPickResolve` (`🌐️World3dHost/🎯️tool-pick`), held together by the fixture `🧫️fixtures/🎯️tool-pick.json`.

use super::*;
use semio_os_infinite_world_components::{WorldToolPickElement, WorldToolPickMark};
use semio_os_infinite_world_model::{WorldInteractionIntent, WorldInteractionPhase};
use ui_scene::math::{Mesh3dFault, Mesh3dLease, Mesh3dSchema};

/// 📏️ Screen distance within which a point counts as under the pointer.
pub const TOOL_PICK_VERTEX_SCREEN_PX: f32 = 10.0;

/// 📏️ Screen distance within which a line counts as under the pointer.
pub const TOOL_PICK_EDGE_SCREEN_PX: f32 = 8.0;

/// 🤏️ Screen distances closer than this are the same distance, so rounding never decides between two drawn lines.
const TOOL_PICK_SAME_SCREEN_PX: f32 = 0.01;

const TOOL_PICK_PRIMITIVES_PER_STEP: usize = 64;

pub const WORLD_TOOL_PICK_ACTION_ID: &str = "worldToolPick";

/// 🎬️ What a finished cursor is for: the hover outline, a press that may claim the pointer, or a finger that lifted in place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldToolPickPurpose {
    Hover,
    Press { finger: bool },
    Release,
}

#[derive(Clone, Copy, Debug)]
struct ElementHit {
    distance: f32,
    depth: f32,
    point: Vec3,
    index: Option<u32>,
}

impl ElementHit {
    fn wins_over(&self, held: &Self) -> bool {
        let apart = self.distance - held.distance;
        if apart.abs() > TOOL_PICK_SAME_SCREEN_PX { apart < 0.0 } else { self.depth < held.depth }
    }
}

fn keep_closer(held: &mut Option<ElementHit>, next: ElementHit) {
    if held.is_none_or(|held| next.wins_over(&held)) {
        *held = Some(next);
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct ObjectHits {
    vertex: Option<ElementHit>,
    edge: Option<ElementHit>,
    face: Option<ElementHit>,
}

#[derive(Clone, Copy, Debug)]
struct ObjectRank {
    drawn: bool,
    hit: ElementHit,
}

impl ObjectRank {
    fn wins_over(&self, held: &Self) -> bool {
        if self.drawn == held.drawn { self.hit.wins_over(&held.hit) } else { self.drawn }
    }
}

impl ObjectHits {
    fn rank(&self) -> Option<ObjectRank> {
        self.edge.or(self.vertex).map(|hit| ObjectRank { drawn: true, hit }).or(self.face.map(|hit| ObjectRank { drawn: false, hit }))
    }

    fn taken(&self, object: WorldInteractionObjectToken, kind: &str, accept: &[String], components: bool) -> Option<WorldToolPickHit> {
        let accepts = |kind: &str| accept.iter().any(|accepted| accepted == kind);
        let whole = self.edge.or(self.vertex).or(self.face)?;
        if whole_object_accepts(kind).iter().any(|kind| accepts(kind)) {
            return Some(WorldToolPickHit { object, element: WorldToolPickElement::Object, index: 0, point: whole.point });
        }
        if !components {
            return None;
        }
        [(WorldToolPickElement::Vertex, self.vertex), (WorldToolPickElement::Edge, self.edge), (WorldToolPickElement::Face, self.face)]
            .into_iter()
            .filter(|(element, _)| accepts(element.as_str()))
            .find_map(|(element, hit)| hit.and_then(|hit| hit.index.map(|index| WorldToolPickHit { object, element, index, point: hit.point })))
    }
}

/// 🧮️ The accepted kinds a whole object of `kind` satisfies.
fn whole_object_accepts(kind: &str) -> &'static [&'static str] {
    match kind {
        "wire" | "edge" => &["wire", "edge"],
        "face" => &["face", "shell"],
        "shell" => &["shell"],
        "solid" => &["solid", "shell"],
        _ => &[],
    }
}

/// 📍️ The element a pick takes and the world point it was hit at.
#[derive(Clone, Copy, Debug)]
pub struct WorldToolPickHit {
    pub object: WorldInteractionObjectToken,
    pub element: WorldToolPickElement,
    pub index: u32,
    pub point: Vec3,
}

/// 🏁️ The answer of a finished cursor.
#[derive(Clone, Debug)]
pub enum WorldToolPickOutcome {
    Pick(WorldToolPickHit),
    Refused(String),
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToolPickStage {
    Admission,
    Vertices,
    Edges,
    Faces,
}

/// 🎯️ Walks the instances of a surface in drawing order and keeps the best accepted element and the best object of any kind.
pub struct WorldToolPickCursor {
    pub revision: u64,
    pub purpose: WorldToolPickPurpose,
    pub at: [f32; 2],
    local: [f32; 2],
    viewport: Rect,
    view_projection: Mat4,
    projection_spec: Viewport3dProjectionSpec,
    origin: Vec3,
    direction: Vec3,
    instance: u16,
    stage: ToolPickStage,
    primitive: u32,
    hits: ObjectHits,
    nearest: Option<(ObjectRank, WorldInteractionObjectToken)>,
    taken: Option<(ObjectRank, WorldToolPickHit)>,
    complete: bool,
}

impl WorldToolPickCursor {
    /// 🎬️ A cursor under the pointer, or `None` when no tool asks or the point lies outside the surface.
    pub fn new(session_state: &WorldSessionState, camera_state: &WorldCameraState, selection_state: &WorldSelectionState, purpose: WorldToolPickPurpose, at: [f32; 2]) -> Option<Self> {
        selection_state.tool_pick.request.as_ref()?;
        let (x, y, viewport) = pointer_in_pick_rect(session_state, at[0], at[1])?;
        let camera = camera_state.orbit.to_camera();
        let (origin, direction) = ui_scene::math::projection_spec_ray_from_screen(&camera, camera_state.projection_spec, x, y, viewport.w, viewport.h);
        Some(Self {
            revision: session_state.interaction_revision,
            purpose,
            at,
            local: [x, y],
            viewport,
            view_projection: ui_scene::math::projection_spec_view_proj(&camera, camera_state.projection_spec, viewport.w, viewport.h),
            projection_spec: camera_state.projection_spec,
            origin,
            direction,
            instance: 0,
            stage: ToolPickStage::Admission,
            primitive: 0,
            hits: ObjectHits::default(),
            nearest: None,
            taken: None,
            complete: false,
        })
    }

    fn leave_instance(&mut self) {
        self.instance += 1;
        self.stage = ToolPickStage::Admission;
        self.primitive = 0;
        self.hits = ObjectHits::default();
    }

    /// 🦘️ Whether the pointer lies clearly outside the screen box of the mesh, so none of its primitives needs a test.
    fn misses_bounds(&self, mesh: Mesh3dLease, model: &Mat4) -> bool {
        if matches!(self.projection_spec.mode, semio_ui_viewport::Viewport3dProjectionMode::Curvilinear { .. }) {
            return false;
        }
        let Ok((low, high)) = mesh.aabb() else { return false };
        let mut screen = [[f32::INFINITY; 2], [f32::NEG_INFINITY; 2]];
        for corner in 0..8 {
            let point = Vec3::new(if corner & 1 == 0 { low[0] } else { high[0] }, if corner & 2 == 0 { low[1] } else { high[1] }, if corner & 4 == 0 { low[2] } else { high[2] });
            let Some(at) = ui_scene::math::projection_spec_project_point(self.view_projection, self.projection_spec, model.transform_point(point), self.viewport.w, self.viewport.h) else { return false };
            for axis in 0..2 {
                screen[0][axis] = screen[0][axis].min(at[axis]);
                screen[1][axis] = screen[1][axis].max(at[axis]);
            }
        }
        (0..2).any(|axis| self.local[axis] < screen[0][axis] - TOOL_PICK_VERTEX_SCREEN_PX || self.local[axis] > screen[1][axis] + TOOL_PICK_VERTEX_SCREEN_PX)
    }

    fn depth(&self, point: Vec3) -> f32 {
        point.sub(self.origin).dot(self.direction)
    }

    fn test_vertex(&mut self, mesh: Mesh3dLease, model: &Mat4, at: u32) -> Result<(), Mesh3dFault> {
        let index = mesh.u32(Mesh3dField::VertexIds, at)?;
        if index == u32::MAX {
            return Ok(());
        }
        let [x, y, z] = mesh.vec3(Mesh3dField::Positions, at)?;
        let point = model.transform_point(Vec3::new(x, y, z));
        if let Some(screen) = ui_scene::math::projection_spec_project_point(self.view_projection, self.projection_spec, point, self.viewport.w, self.viewport.h) {
            let distance = (screen[0] - self.local[0]).hypot(screen[1] - self.local[1]);
            if distance <= TOOL_PICK_VERTEX_SCREEN_PX {
                let depth = self.depth(point);
                keep_closer(&mut self.hits.vertex, ElementHit { distance, depth, point, index: Some(index) });
            }
        }
        Ok(())
    }

    fn test_edge(&mut self, mesh: Mesh3dLease, schema: &Mesh3dSchema, model: &Mat4, at: u32) -> Result<(), Mesh3dFault> {
        let [a, b] = mesh.edge(at)?.map(|[x, y, z]| model.transform_point(Vec3::new(x, y, z)));
        let index = if schema.edge_ids == schema.edges { Some(mesh.u32(Mesh3dField::EdgeIds, at)?).filter(|index| *index != u32::MAX) } else { None };
        let Some(segment) = ui_scene::math::projection_spec_project_segment(self.view_projection, self.projection_spec, a, b, self.viewport.w, self.viewport.h) else { return Ok(()) };
        let [from, to] = segment.screen;
        let distance = ui_scene::math::screen_segment_distance(self.local[0], self.local[1], from[0], from[1], to[0], to[1]);
        if distance <= TOOL_PICK_EDGE_SCREEN_PX {
            let point = ui_scene::math::ray_segment_closest(self.origin, self.direction, segment.points[0], segment.points[1]).map_or(segment.points[0], |closest| closest.segment_point);
            let depth = self.depth(point);
            keep_closer(&mut self.hits.edge, ElementHit { distance, depth, point, index });
        }
        Ok(())
    }

    fn test_face(&mut self, mesh: Mesh3dLease, schema: &Mesh3dSchema, model: &Mat4, at: u32) -> Result<(), Mesh3dFault> {
        let mut corners = [Vec3::ZERO; 3];
        for (corner, slot) in corners.iter_mut().enumerate() {
            let [x, y, z] = mesh.vec3(Mesh3dField::Positions, mesh.u32(Mesh3dField::Indices, at * 3 + corner as u32)?)?;
            *slot = model.transform_point(Vec3::new(x, y, z));
        }
        let index = if schema.face_ids == schema.indices / 3 { Some(mesh.u32(Mesh3dField::FaceIds, at)?).filter(|index| *index != u32::MAX) } else { None };
        if let Some((depth, _, _)) = world_ray_triangle_barycentric(self.origin, self.direction, corners[0], corners[1], corners[2]) {
            keep_closer(&mut self.hits.face, ElementHit { distance: 0.0, depth, point: self.origin.add(self.direction.scale(depth)), index });
        }
        Ok(())
    }

    fn settle_instance(&mut self, object: WorldInteractionObjectToken, kind: &str, accept: &[String], components: bool) {
        if let Some(rank) = self.hits.rank() {
            if self.nearest.is_none_or(|(held, _)| rank.wins_over(&held)) {
                self.nearest = Some((rank, object));
            }
            if let Some(hit) = self.hits.taken(object, kind, accept, components) {
                if self.taken.is_none_or(|(held, _)| rank.wins_over(&held)) {
                    self.taken = Some((rank, hit));
                }
            }
        }
        self.leave_instance();
    }

    /// 👣️ Tests the next primitives. `Stale` means the scene moved on under the cursor and the same point needs a new one.
    pub fn step(&mut self, session_state: &WorldSessionState, selection_state: &WorldSelectionState, interaction_state: &WorldInteractionState, scene_state: &WorldSceneState, context: &mut semio_framework_job::StepContext<'_>) -> WorldInteractionStep {
        if context.should_yield() {
            return WorldInteractionStep::Pending;
        }
        if self.complete {
            return WorldInteractionStep::Complete;
        }
        let objects = &interaction_state.interaction_objects;
        if objects.faulted || interaction_state.interaction_meshes.faulted {
            return WorldInteractionStep::Fault;
        }
        let Some(request) = selection_state.tool_pick.request.as_ref().filter(|_| self.revision == session_state.interaction_revision && objects.terminal_for_revision(self.revision)) else { return WorldInteractionStep::Stale };
        context.consume_fuel(1);
        if self.instance >= objects.instance_len {
            self.complete = true;
            return WorldInteractionStep::Pending;
        }
        let Some((token, entry)) = objects.instance_order[usize::from(self.instance)].and_then(|token| objects.resolve(token).map(|entry| (token, entry))) else {
            self.leave_instance();
            return WorldInteractionStep::Pending;
        };
        let Some(&mesh) = entry.mesh.and_then(|mesh| interaction_state.interaction_meshes.resolve(mesh)).and_then(|admitted| scene_state.meshes.get(admitted.id.as_str())) else {
            self.leave_instance();
            return WorldInteractionStep::Pending;
        };
        let schema = match mesh.schema() {
            Ok(schema) => schema,
            Err(Mesh3dFault::Busy) => return WorldInteractionStep::Pending,
            Err(_) => {
                self.leave_instance();
                return WorldInteractionStep::Pending;
            }
        };
        if self.stage == ToolPickStage::Admission {
            let id = entry.id.as_str();
            if selection_state.disabled_instance_ids.contains(id) || selection_state.provisional_instance_ids.contains(id) || self.misses_bounds(mesh, &entry.model) {
                self.leave_instance();
                return WorldInteractionStep::Pending;
            }
            self.stage = ToolPickStage::Vertices;
        }
        for _ in 0..TOOL_PICK_PRIMITIVES_PER_STEP {
            let (count, next) = match self.stage {
                ToolPickStage::Vertices => (if schema.vertex_ids == schema.vertices { schema.vertices } else { 0 }, Some(ToolPickStage::Edges)),
                ToolPickStage::Edges => (schema.edges, Some(ToolPickStage::Faces)),
                ToolPickStage::Faces | ToolPickStage::Admission => (schema.indices / 3, None),
            };
            if self.primitive >= count {
                self.primitive = 0;
                match next {
                    Some(stage) => self.stage = stage,
                    None => {
                        let components = !interaction_state.component_unpickable_instance_ids.contains(entry.id.as_str());
                        self.settle_instance(token, tool_pick_kind(interaction_state, entry, &schema), &request.accept, components);
                        return WorldInteractionStep::Pending;
                    }
                }
                continue;
            }
            let tested = match self.stage {
                ToolPickStage::Vertices => self.test_vertex(mesh, &entry.model, self.primitive),
                ToolPickStage::Edges => self.test_edge(mesh, &schema, &entry.model, self.primitive),
                ToolPickStage::Faces | ToolPickStage::Admission => self.test_face(mesh, &schema, &entry.model, self.primitive),
            };
            match tested {
                Ok(()) => self.primitive += 1,
                Err(Mesh3dFault::Busy) => break,
                Err(_) => {
                    self.leave_instance();
                    break;
                }
            }
        }
        WorldInteractionStep::Pending
    }

    /// 🏁️ What the finished walk found.
    pub fn outcome(&self, interaction_state: &WorldInteractionState, scene_state: &WorldSceneState) -> WorldToolPickOutcome {
        if let Some((_, hit)) = self.taken {
            return WorldToolPickOutcome::Pick(hit);
        }
        let refused = self.nearest.and_then(|(_, object)| {
            let entry = interaction_state.interaction_objects.resolve(object)?;
            let admitted = interaction_state.interaction_meshes.resolve(entry.mesh?)?;
            let schema = scene_state.meshes.get(admitted.id.as_str())?.schema().ok()?;
            Some(tool_pick_kind(interaction_state, entry, &schema).to_string())
        });
        refused.map_or(WorldToolPickOutcome::Nothing, WorldToolPickOutcome::Refused)
    }
}

/// 🏷️ The operand kind of a whole object: the one its scene row names, else a curve when only lines are drawn and a solid otherwise.
fn tool_pick_kind<'a>(interaction_state: &'a WorldInteractionState, entry: &WorldInteractionObjectSlot, schema: &Mesh3dSchema) -> &'a str {
    interaction_state.instance_pick_kinds.get(entry.id.as_str()).map_or(if schema.indices == 0 && schema.edges > 0 { "wire" } else { "solid" }, String::as_str)
}

/// 👆️ A press the tool pick claimed; `pending` while a finger may still lift where it landed.
#[derive(Clone, Copy, Debug)]
pub struct WorldToolPress {
    pub at: [f32; 2],
    pub epoch: u64,
    pub finger: bool,
    pub pending: bool,
}

impl WorldToolPress {
    pub fn travelled(&self, intent: &WorldInteractionIntent) -> bool {
        (intent.x - self.at[0]).hypot(intent.y - self.at[1]) > CLICK_DRAG_THRESHOLD_PX
    }
}

/// 🔕️ Whether a tool pick silences this intent for the shared selection and hover, once the camera and the drawing plane had their turn.
pub fn world_tool_pick_silences(selection_state: &WorldSelectionState, intent: &WorldInteractionIntent) -> bool {
    selection_state.tool_pick.request.is_some() && !intent.down && (intent.phase == WorldInteractionPhase::PointerMove || intent.phase == WorldInteractionPhase::PointerButton && intent.button == 0)
}

/// 📌️ The mark a hit leaves on the surface.
pub fn world_tool_pick_mark(interaction_state: &WorldInteractionState, hit: &WorldToolPickHit) -> Option<WorldToolPickMark> {
    let entry = interaction_state.interaction_objects.resolve(hit.object)?;
    Some(WorldToolPickMark { instance: entry.id.as_str().to_string(), element: hit.element, index: hit.index })
}

/// 🪪️ The id the tool is told for a hit: the object's own target id, or its component address with the persistent label.
pub fn world_tool_pick_target(interaction_state: &WorldInteractionState, scene_state: &WorldSceneState, hit: &WorldToolPickHit) -> Option<String> {
    let entry = interaction_state.interaction_objects.resolve(hit.object)?;
    let object = instance_interaction_id(interaction_state, entry.id.as_str());
    let kind = match hit.element {
        WorldToolPickElement::Object => return Some(object.to_string()),
        WorldToolPickElement::Vertex => WorldComponentKind::Vertex,
        WorldToolPickElement::Edge => WorldComponentKind::Edge,
        WorldToolPickElement::Face => WorldComponentKind::Face,
    };
    WorldComponentTarget::of_object(object, interaction_state, scene_state, entry, kind, hit.index).ok().map(|target| target.as_str().to_string())
}

/// 📝️ The one `worldToolPick` a taken element owes, or `None` when the window does not declare the action.
pub fn plan_world3d_tool_pick(session_state: &WorldSessionState, generation: u64, target: &str, element: WorldToolPickElement, point: Vec3) -> Option<WorldInteractionPlan> {
    if !world3d_declares_action(session_state, WORLD_TOOL_PICK_ACTION_ID) {
        return None;
    }
    let mut plan = WorldInteractionPlan::new(session_state.interaction_revision, generation);
    let controller = plan.push_string(&session_state.controller_id)?;
    let surface = plan.push_string(&session_state.surface_id)?;
    let window = plan.push_string(session_state.window_instance_id.as_deref().unwrap_or(&session_state.surface_id))?;
    let target = plan.push_string(target)?;
    let granularity = plan.push_string(element.as_str())?;
    let action = WorldFlatAction {
        kind: WorldFlatActionKind::ToolPick,
        strings: [Some(controller), Some(surface), Some(window), Some(target), Some(granularity), None, None, None],
        numbers: [f64::from(point.x), f64::from(point.y), f64::from(point.z), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    };
    plan.push_action(action).then_some(plan)
}

/// 📮️ Publishes `worldToolPick`; answers `false` when the tool stopped asking meanwhile.
pub fn publish_world3d_tool_pick(selection_state: &WorldSelectionState, plan: &WorldInteractionPlan, action: WorldFlatAction, input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Result<bool, semio_ui_action::BoundedActionFault> {
    if selection_state.tool_pick.request.is_none() {
        return Ok(false);
    }
    let [controller, surface, window, target, granularity] = std::array::from_fn(|index| plan.string(action.strings[index].expect("tool pick action span")));
    let pane = surface.rsplit('/').next().unwrap_or(surface);
    let bytes = semio_ui_action::checked_action_string_bytes(&[controller, WORLD_TOOL_PICK_ACTION_ID, "surfaceId", surface, "windowId", window, "pane", pane, "id", target, "granularity", granularity, "position"])?;
    let mut reservation = input.reserve_action(controller, WORLD_TOOL_PICK_ACTION_ID, bytes)?;
    let builder = reservation.builder();
    builder.begin_object(None)?;
    builder.string(Some("surfaceId"), surface)?;
    builder.string(Some("windowId"), window)?;
    builder.string(Some("pane"), pane)?;
    builder.string(Some("id"), target)?;
    builder.string(Some("granularity"), granularity)?;
    builder.begin_array(Some("position"))?;
    for value in &action.numbers[..3] {
        builder.number(None, *value)?;
    }
    builder.end_container()?;
    builder.end_container()?;
    reservation.publish()?;
    Ok(true)
}
