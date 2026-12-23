//! 🧲️ Drawing snapping: the candidates of one gesture and the correction of the pointer the canvas tool receives.

use super::*;
use semio_s_artifact_draw_drawing_geometry::handles::handle_motion;
use semio_s_artifact_draw_drawing_geometry::snapping::{SnapIndex, SNAP_TOLERANCE_PX};
use semio_s_artifact_draw_drawing_scene::preparation::DocumentSceneContent;
use semio_s_artifact_draw_drawing_scene_mounted::candidates::{anchor, shown, SceneCandidates};
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;

//#region 🧲️Snapping
/// 🔭️ How far beyond the visible canvas candidates are indexed, in canvas sizes per side.
const SNAP_VIEW_MARGIN: f64 = 0.5;
const HANDLE_SIDES: [[f64; 2]; 8] = [[0.0, 0.0], [0.5, 0.0], [1.0, 0.0], [1.0, 0.5], [1.0, 1.0], [0.5, 1.0], [0.0, 1.0], [0.0, 0.5]];

/// 🗂️ One gesture's candidates, the scene job's runs without what the gesture moves, and the measures of what moves:
/// its bounds `[x0, y0, x1, y1]` and its points. `region` `[x0, y0, x1, y1]` is the taken part of the canvas and `ready`
/// the number of runs the scene job had indexed.
pub struct SnapGesture {
    grab: Option<DrawingGrab>,
    objects: bool,
    region: [f64; 4],
    build: u64,
    ready: usize,
    layers: BTreeSet<String>,
    dragged: BTreeMap<String, Vec<(usize, PathPoint)>>,
    index: SnapIndex,
    bounds: Option<[f64; 4]>,
    anchors: [Vec<f64>; 2],
}

/// 🧲️ Ephemeral snapping state of one gesture session: the suspending modifier, the canvas size in pixels, the guides
/// to show and the index.
#[derive(Default)]
pub struct DrawingSnapping {
    pub suspended: bool,
    pub view: Option<[f64; 2]>,
    pub guides: Vec<[f64; 4]>,
    pub gesture: Option<SnapGesture>,
}

fn path_point(segment: &PathSegment, point: PathPoint) -> Option<[f64; 2]> {
    match (segment, point) {
        (PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. }, PathPoint::Anchor) => Some(*to),
        (PathSegment::Quad { ctrl, .. }, PathPoint::Control1) => Some(*ctrl),
        (PathSegment::Cubic { ctrl1, .. }, PathPoint::Control1) => Some(*ctrl1),
        (PathSegment::Cubic { ctrl2, .. }, PathPoint::Control2) => Some(*ctrl2),
        _ => None,
    }
}

fn extremes(values: &mut Vec<f64>) {
    let (low, high) = values.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| (low.min(*value), high.max(*value)));
    if values.len() > 64 {
        *values = vec![low, low / 2.0 + high / 2.0, high];
    }
}

impl SnapGesture {
    /// 🌱️ A gesture with the artboard indexed. Without `objects` there are no other candidates, only the measures of
    /// what moves, which the grid snaps.
    pub fn new(document: Option<&DrawingSnapshot>, grab: Option<DrawingGrab>, objects: bool, region: [f64; 4], build: u64) -> Self {
        let (mut layers, mut dragged) = (BTreeSet::new(), BTreeMap::<String, Vec<(usize, PathPoint)>>::new());
        match &grab {
            Some(DrawingGrab::Layers { targets, .. }) => layers.extend(targets.iter().map(PagedUtf8::to_string_owner)),
            Some(DrawingGrab::Points { targets }) => {
                for target in targets {
                    dragged.entry(target.layer_id.to_string_owner()).or_default().push((target.index, target.point));
                }
            }
            _ => {}
        }
        let artboard = document.and_then(|document| document.artboard.as_ref()).filter(|artboard| objects && artboard.width > 0.0 && artboard.height > 0.0);
        let index = artboard.map_or_else(SnapIndex::default, |artboard| SnapIndex::new(&[[0.0, 0.0, artboard.width, artboard.height]], &[]));
        Self { grab, objects, region, build, ready: 0, layers, dragged, index, bounds: None, anchors: [Vec::new(), Vec::new()] }
    }

    fn serves(&self, grab: Option<&DrawingGrab>, objects: bool, visible: [f64; 4], build: u64, ready: usize) -> bool {
        let inside = self.region[0] <= visible[0] && self.region[1] <= visible[1] && self.region[2] >= visible[2] && self.region[3] >= visible[3];
        self.grab.as_ref() == grab && self.objects == objects && self.build == build && self.ready == ready && inside
    }

    fn sees(&self, [x0, y0, x1, y1]: [f64; 4]) -> bool {
        x0 <= self.region[2] && x1 >= self.region[0] && y0 <= self.region[3] && y1 >= self.region[1]
    }

    /// 🧩️ Takes over the runs of `candidates` that rest in the region and measures what moves. The work is bounded by
    /// the scene's node limit, since the scene job has already walked and sorted every candidate.
    pub(crate) fn assemble(&mut self, scene: &PreparedScene, candidates: &SceneCandidates) {
        let nodes = &scene.plan.nodes;
        let bounds = |at: usize| scene.geometry.get(at).and_then(|geometry| geometry.geometry_bounds);
        let paths: BTreeSet<&[u16]> = nodes.iter().filter(|node| self.layers.contains(&node.id)).map(|node| node.source_path.as_slice()).collect();
        let moved: Vec<bool> = nodes.iter().map(|node| (1..=node.source_path.len()).any(|length| paths.contains(&node.source_path[..length]))).collect();
        for (at, node) in nodes.iter().enumerate().filter(|(_, node)| shown(node)) {
            if moved[at] {
                if let Some(next) = bounds(at) {
                    self.bounds = Some(self.bounds.map_or(next, |bounds| [bounds[0].min(next[0]), bounds[1].min(next[1]), bounds[2].max(next[2]), bounds[3].max(next[3])]));
                }
                continue;
            }
            let (Some(edited), DocumentSceneContent::Path { segments, .. }) = (self.dragged.get(&node.id), &node.content) else { continue };
            let mut resting = Vec::new();
            for (index, segment) in segments.iter().enumerate() {
                if !edited.contains(&(index, PathPoint::Anchor)) {
                    resting.extend(anchor(node.transform, segment));
                }
            }
            for &(index, point) in edited {
                if let Some([x, y]) = segments.get(index).and_then(|segment| path_point(segment, point)) {
                    let [a, b, c, d, e, f] = node.transform;
                    self.anchors[0].push(a * x + c * y + e);
                    self.anchors[1].push(b * x + d * y + f);
                }
            }
            if self.objects {
                self.index.extend(&[], &resting);
            }
        }
        self.anchors.iter_mut().for_each(extremes);
        self.ready = candidates.entries().len();
        if !self.objects {
            return;
        }
        for entry in candidates.entries() {
            let Some(node) = nodes.get(entry.node) else { continue };
            if !moved[entry.node] && !self.dragged.contains_key(&node.id) && bounds(entry.node).is_none_or(|bounds| self.sees(bounds)) {
                self.index.append(&entry.index);
            }
        }
    }

    pub fn index(&self) -> &SnapIndex {
        &self.index
    }
}

impl DrawingSession {
    /// 🔭️ The visible canvas `[x0, y0, x1, y1]` in document units, grown by `margin` canvas sizes per side; all of the
    /// plane while the canvas size is unknown.
    fn snap_region(&self, margin: f64) -> [f64; 4] {
        let Some([width, height]) = self.snapping.view else { return [f64::NEG_INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::INFINITY] };
        let viewport = &self.window_config.viewport;
        let zoom = viewport.zoom.max(0.01);
        let (across, down) = (width / zoom * (0.5 + margin), height / zoom * (0.5 + margin));
        [viewport.x - across, viewport.y - down, viewport.x + across, viewport.y + down]
    }

    fn snap_gesture(&mut self, grab: Option<&DrawingGrab>) -> Option<SnapGesture> {
        let cached = self.snapping.gesture.take();
        let (visible, region) = (self.snap_region(0.0), self.snap_region(SNAP_VIEW_MARGIN));
        let objects = self.window_config.snap_to_objects;
        let document = self.base.as_ref().map(|base| &*base.document);
        let Some(source) = self.source_identity else { return Some(cached.filter(|gesture| gesture.grab.as_ref() == grab && gesture.objects == objects).unwrap_or_else(|| SnapGesture::new(document, grab.cloned(), objects, region, 0))) };
        semio_s_artifact_draw_drawing_scene_mounted::with_query(source, |_, borrowed| {
            borrowed.map(|borrowed| {
                semio_s_artifact_draw_drawing_scene_mounted::with_candidates(source, |candidates| {
                    let empty = SceneCandidates::default();
                    let candidates = candidates.unwrap_or(&empty);
                    cached.filter(|gesture| gesture.serves(grab, objects, visible, borrowed.build, candidates.entries().len())).unwrap_or_else(|| {
                        let mut gesture = SnapGesture::new(document, grab.cloned(), objects, region, borrowed.build);
                        gesture.assemble(borrowed.scene, candidates);
                        gesture
                    })
                })
            })
        })
    }

    /// 🧲️ The pointer the tool receives for `world`: snapped while a gesture places geometry, with the guides to show.
    /// A drag snaps what it moves, a resize its moving edges, a shape or draft the pointer itself.
    pub(super) fn snap_pointer(&mut self, world: [f64; 2], constrained: bool, centered: bool) -> [f64; 2] {
        self.snapping.guides.clear();
        let grid = self.window_config.snap_grid_spacing();
        if self.snapping.suspended || !(self.window_config.snap_to_objects || grid.is_some()) || !world.iter().all(|value| value.is_finite()) {
            return world;
        }
        let dragging = self.tool.matches("pressing") || self.tool.matches("dragging");
        let context = self.tool.context();
        let (start, active, grab) = (context.start, context.active, context.grab.clone().filter(|_| dragging));
        if dragging && (grab.is_none() || !active && (world[0] - start[0]).hypot(world[1] - start[1]) < self.threshold()) {
            return world;
        }
        let Some(gesture) = self.snap_gesture(grab.as_ref()) else { return world };
        let mut offset = [world[0] - start[0], world[1] - start[1]];
        let locked = (constrained && matches!(grab, Some(DrawingGrab::Layers { handle: None, .. } | DrawingGrab::Points { .. }))).then(|| usize::from(offset[0].abs() >= offset[1].abs()));
        if let Some(axis) = locked {
            offset[axis] = 0.0;
        }
        let mut gain = [1.0, 1.0];
        let mut anchors = [Vec::new(), Vec::new()];
        let mut moved = None;
        match &grab {
            None => anchors = [vec![world[0]], vec![world[1]]],
            Some(DrawingGrab::Layers { handle: None, .. }) => {
                if let Some([x0, y0, x1, y1]) = gesture.bounds {
                    moved = Some([x0 + offset[0], y0 + offset[1], x1 - x0, y1 - y0]).filter(|_| gesture.objects);
                    anchors = [vec![x0 + offset[0], x0 / 2.0 + x1 / 2.0 + offset[0], x1 + offset[0]], vec![y0 + offset[1], y0 / 2.0 + y1 / 2.0 + offset[1], y1 + offset[1]]];
                }
            }
            Some(DrawingGrab::Layers { handle: Some((handle, frame)), .. }) => {
                if let (Some(moving), Some(HandleMotion::Scale { pivot, scale })) = (gesture.bounds, handle_motion(*handle, *frame, start, world, false, centered)) {
                    let dominant = usize::from((scale[1] - 1.0).abs() > (scale[0] - 1.0).abs());
                    for axis in 0..2 {
                        let side = HANDLE_SIDES[*handle][axis];
                        let size = frame[2 + axis];
                        if side == 0.5 || size == 0.0 || constrained && axis != dominant {
                            continue;
                        }
                        let edge = moving[axis + if side == 0.0 { 0 } else { 2 }];
                        gain[axis] = (edge - pivot[axis]) * if centered { 2.0 } else { 1.0 } / ((2.0 * side - 1.0) * size);
                        if gain[axis].abs() > 1e-9 {
                            anchors[axis] = vec![pivot[axis] + scale[axis] * (edge - pivot[axis])];
                        }
                    }
                }
            }
            Some(DrawingGrab::Gradient { .. } | DrawingGrab::TextPath { .. }) => {}
            Some(DrawingGrab::Points { .. }) => {
                for axis in 0..2 {
                    anchors[axis] = gesture.anchors[axis].iter().map(|value| value + offset[axis]).collect();
                }
            }
        }
        if let Some(axis) = locked {
            anchors[axis].clear();
        }
        let snap = gesture.index().snap_moving([&anchors[0], &anchors[1]], moved, grid, SNAP_TOLERANCE_PX, self.window_config.viewport.zoom);
        self.snapping.guides = snap.guides;
        self.snapping.gesture = Some(gesture);
        let mut snapped = world;
        for axis in 0..2 {
            if snap.delta[axis] != 0.0 {
                snapped[axis] += snap.delta[axis] / gain[axis];
            }
        }
        if let Some(axis) = locked {
            snapped[axis] = start[axis];
        }
        snapped
    }

    /// 🖱️ The pointer of one press: a press that places geometry is snapped, a press that selects or picks is not.
    pub(super) fn snap_press(&mut self, pointer: &mut DrawingPointer) {
        self.snapping.gesture = None;
        self.snapping.guides.clear();
        self.snapping.suspended = pointer.ctrl || pointer.meta;
        if !matches!(pointer.utility.as_str(), "selectDirect" | "editNodes" | "selectMarquee" | "selectLasso" | "trace" | "transformMove" | "booleanCombine") && !self.tool.matches("dragging") {
            pointer.world = self.snap_pointer(pointer.world, pointer.shift, pointer.alt);
        }
    }

    /// ⬆️ The pointer of one release: snapped while a drag or shape is in flight.
    pub(super) fn snap_release(&mut self, pointer: &mut DrawingPointer) {
        self.snapping.suspended = pointer.ctrl || pointer.meta;
        if self.tool.matches("dragging") || self.tool.matches("shaping") || self.tool.matches("sketching") {
            pointer.world = self.snap_pointer(pointer.world, pointer.shift, pointer.alt);
        }
    }
}
//#endregion 🧲️Snapping
