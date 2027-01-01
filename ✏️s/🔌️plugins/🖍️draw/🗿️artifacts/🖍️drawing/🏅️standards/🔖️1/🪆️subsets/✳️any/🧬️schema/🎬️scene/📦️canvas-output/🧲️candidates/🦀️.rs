//! 🧲️ World-space snapping candidates of one prepared scene, indexed a bounded chunk at a time by the scene job and
//! kept for every node a new revision leaves unchanged.

use semio_s_artifact_draw_drawing_geometry::snapping::SnapIndex;
use semio_s_artifact_draw_drawing_model::PathSegment;
use semio_s_artifact_draw_drawing_scene::preparation::{DocumentSceneContent, DocumentSceneNode};
use semio_s_artifact_draw_drawing_scene_paint::scene::PreparedScene;

/// ⏱️ How many nodes and path segments one chunk indexes at most.
pub const CANDIDATE_CHUNK: usize = 1024;

/// 📍️ One run of candidates of a scene node: its box, or with `anchors` a stretch of its path anchors.
pub struct SceneCandidate {
    pub node: usize,
    pub anchors: bool,
    pub index: SnapIndex,
}

/// 🗂️ The candidates of the visible nodes indexed so far; locked nodes are candidates, hidden ones are not.
#[derive(Default)]
pub struct SceneCandidates {
    entries: Vec<SceneCandidate>,
    done: Vec<bool>,
    node: usize,
    segment: usize,
}

/// 👁️ Whether a node paints anything at all.
pub fn shown(node: &DocumentSceneNode) -> bool {
    node.visible && node.opacity > 0.0 && node.groups.iter().all(|group| group.opacity > 0.0)
}

/// ⚓️ The world position of a segment's anchor under the node transform.
pub fn anchor(matrix: [f64; 6], segment: &PathSegment) -> Option<[f64; 2]> {
    match segment {
        PathSegment::Move { to } | PathSegment::Line { to } | PathSegment::Quad { to, .. } | PathSegment::Cubic { to, .. } | PathSegment::Arc { to, .. } => {
            Some([matrix[0] * to[0] + matrix[2] * to[1] + matrix[4], matrix[1] * to[0] + matrix[3] * to[1] + matrix[5]])
        }
        PathSegment::Close => None,
    }
}

impl SceneCandidates {
    pub fn entries(&self) -> &[SceneCandidate] {
        &self.entries
    }

    /// ⏭️ Indexes the next chunk of `scene` and returns the work done, which is zero once every node is indexed.
    pub fn advance(&mut self, scene: &PreparedScene) -> usize {
        self.done.resize(scene.plan.nodes.len(), false);
        let mut budget = CANDIDATE_CHUNK;
        while budget > 1 && self.node < scene.plan.nodes.len() {
            budget -= 1;
            let at = self.node;
            let node = &scene.plan.nodes[at];
            if !self.done[at] && shown(node) {
                if self.segment == 0 {
                    if let Some([x0, y0, x1, y1]) = scene.geometry.get(at).and_then(|geometry| geometry.geometry_bounds) {
                        self.entries.push(SceneCandidate { node: at, anchors: false, index: SnapIndex::new(&[[x0, y0, x1 - x0, y1 - y0]], &[]) });
                    }
                }
                if let DocumentSceneContent::Path { segments, .. } = &node.content {
                    let end = segments.len().min(self.segment + budget);
                    let points: Vec<[f64; 2]> = (self.segment..end).filter_map(|index| segments.get(index).and_then(|segment| anchor(node.transform, segment))).collect();
                    budget -= end - self.segment;
                    self.segment = end;
                    if !points.is_empty() {
                        self.entries.push(SceneCandidate { node: at, anchors: true, index: SnapIndex::new(&[], &points) });
                    }
                    if end < segments.len() {
                        break;
                    }
                }
            }
            self.done[at] = true;
            self.node += 1;
            self.segment = 0;
        }
        CANDIDATE_CHUNK - budget
    }

    /// 🩹️ Forgets the nodes of the changed document `roots` and everything half indexed; the other nodes keep their runs.
    pub fn invalidate(&mut self, scene: &PreparedScene, roots: &[usize]) {
        self.done.resize(scene.plan.nodes.len(), false);
        for (done, node) in self.done.iter_mut().zip(&scene.plan.nodes) {
            *done &= node.source_path.first().is_none_or(|root| !roots.contains(&usize::from(*root)));
        }
        let done = &self.done;
        self.entries.retain(|entry| done.get(entry.node) == Some(&true));
        self.node = 0;
        self.segment = 0;
    }
}
