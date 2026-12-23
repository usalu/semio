//! 🪟️ Moving the view out from under floating controls and laying out the selection on its own. See [`super`].

use super::*;

/// 🛬️ One eased camera move; `duration_ms` is zero under reduced motion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DagViewShift {
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub zoom: f64,
    pub duration_ms: f64,
}

impl DagViewShift {
    /// 🎥️ Camera position after `elapsed_ms`, and whether the move is over.
    pub fn camera_at(&self, elapsed_ms: f64) -> ((f64, f64), bool) {
        if elapsed_ms >= self.duration_ms {
            return (self.to, true);
        }
        let t = (elapsed_ms / self.duration_ms).max(0.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        ((self.from.0 + (self.to.0 - self.from.0) * eased, self.from.1 + (self.to.1 - self.from.1) * eased), false)
    }
}

impl DagGraphState {
    fn selected_indices(&self) -> Vec<usize> {
        let mut found: Vec<usize> = self.engine.selection.node_ids.iter().filter_map(|nid| self.node_id_map.get(nid)).copied().filter(|&idx| idx < self.host_snapshot.nodes.len()).collect();
        found.sort_unstable();
        found
    }

    /// 🪟️ The camera move that brings the selected nodes out from under the floating controls, given as surface rects `[x0, y0, x1, y1]`.
    pub fn view_shift_clearing(&self, viewport: &DagViewportState, obscured: &[[f64; 4]]) -> Option<DagViewShift> {
        let mut found = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
        for idx in self.selected_indices() {
            let node = &self.host_snapshot.nodes[idx];
            let (x0, y0) = world_to_screen_point(viewport, self, node.x - node.width * 0.5, node.y - node.height * 0.5);
            let (x1, y1) = world_to_screen_point(viewport, self, node.x + node.width * 0.5, node.y + node.height * 0.5);
            found = [found[0].min(x0), found[1].min(y0), found[2].max(x1), found[3].max(y1)];
        }
        if found[0] > found[2] {
            return None;
        }
        let (dx, dy) = dag_clearing_shift((f64::from(viewport.width), f64::from(viewport.height)), found, obscured)?;
        let camera = &self.host_snapshot.camera;
        let from = (camera.x, camera.y);
        let to = (camera.x - dx / camera.zoom, camera.y - dy / camera.zoom);
        Some(DagViewShift { from, to, zoom: camera.zoom, duration_ms: if viewport.reduced_motion { 0.0 } else { DAG_VIEW_SHIFT_MS } })
    }

    /// 🌳️ Lays out the selected nodes among themselves, keeps their upper left corner and leaves the others where they are; returns how many moved.
    pub fn reorganize_selection(&mut self, options: &DagLayoutOptions, control: &mut LayoutControl<'_>) -> Result<usize, DagError> {
        let selected = self.selected_indices();
        if selected.len() < 2 {
            return Ok(0);
        }
        let mut part = self.host_snapshot.clone();
        part.nodes = selected.iter().map(|&idx| self.host_snapshot.nodes[idx].clone()).collect();
        let corner = |nodes: &[DagNodeSpec]| nodes.iter().fold((f64::INFINITY, f64::INFINITY), |found, node| (found.0.min(node.x - node.width * 0.5), found.1.min(node.y - node.height * 0.5)));
        let before = corner(&part.nodes);
        apply_dag_layout(&mut part, options, control)?;
        let after = corner(&part.nodes);
        let mut moved: Vec<(usize, f64, f64)> = selected.iter().zip(&part.nodes).map(|(&idx, node)| (idx, node.x + before.0 - after.0, node.y + before.1 - after.1)).collect();
        let (dx, dy) = self.drop_offset(&moved);
        for found in &mut moved {
            (found.1, found.2) = (found.1 + dx, found.2 + dy);
        }
        for &(idx, x, y) in &moved {
            let id = self.host_snapshot.nodes[idx].id.clone();
            self.set_widget_position(&id, x, y)?;
        }
        Ok(moved.len())
    }
}
