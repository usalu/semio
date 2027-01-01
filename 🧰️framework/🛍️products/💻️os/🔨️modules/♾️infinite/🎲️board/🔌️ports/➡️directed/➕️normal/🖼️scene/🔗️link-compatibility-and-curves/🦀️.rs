//! 🔗️ Link compatibility and curves of the board scene: the compatible link targets and handles, the free handle probes, edge and wire curves, the level of detail gates and node hits. See [`super`].

use super::*;

/// 🧭️ Visible target node ids that expose at least one free handle compatible with `source_handle_id`.
pub fn link_drag_compatible_target_node_ids(scene: &BoardSceneState, style: &BoardStyleState, source_handle_id: &str) -> Vec<String> {
    let Some(source) = scene.handles.get(source_handle_id) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for (hid, h) in &scene.handles {
        if !scene.handle_selectable(hid) || !scene.link_pair_available(source, h) {
            continue;
        }
        if !handles_link_compatible_for_drag(scene, style, source, h) {
            continue;
        }
        if !scene.nodes.get(&h.node_id).is_some_and(|n| n.visible) {
            continue;
        }
        if seen.insert(h.node_id.clone()) {
            out.push(h.node_id.clone());
        }
    }
    out.sort();
    out
}

/// 🧭️ Count of visible free handles on `node_id` compatible with `source_handle_id`.
pub fn link_compatible_handle_count_on_node(scene: &BoardSceneState, style: &BoardStyleState, source_handle_id: &str, node_id: &str) -> usize {
    scene.handles.iter().filter(|(id, h)| h.node_id == node_id && handle_eligible_link_target_ring(scene, style, id, source_handle_id)).count()
}

/// 🧭️ Free compatible handle ids on `node_id` for an active link from `source_handle_id`.
pub fn link_compatible_handle_ids_on_node(scene: &BoardSceneState, style: &BoardStyleState, source_handle_id: &str, node_id: &str) -> Vec<String> {
    let mut out: Vec<String> = scene.handles.iter()
        .filter(|(id, handle)| handle.node_id == node_id && handle_eligible_link_target_ring(scene, style, id, source_handle_id))
        .map(|(id, _)| id.clone())
        .collect();
    out.sort();
    out
}

/// 🧭️ Compatible target node under `world` while a link wire is active (node body hit).
pub fn link_drag_ring_target_node_id(scene: &BoardSceneState, style: &BoardStyleState, source_handle_id: &str, world: Point) -> Option<String> {
    let nid = resolve_node_hit_world(scene, style, world)?;
    node_has_any_free_link_compatible_handle(scene, style, source_handle_id, nid.as_str()).then_some(nid)
}

/// 🧭️ When the drop target has exactly one free handle compatible with `source_handle_id`, returns that handle id (otherwise `None`).
pub fn node_sole_free_link_compatible_handle(scene: &BoardSceneState, style: &BoardStyleState, source_handle_id: &str, target_node_id: &str) -> Option<String> {
    let mut handles = scene.handles.iter()
        .filter(|(id, handle)| handle.node_id == target_node_id && handle_eligible_link_target_ring(scene, style, id, source_handle_id));
    let (first, _) = handles.next()?;
    handles.next().is_none().then(|| first.clone())
}

/// 🧭️ True when `target_node_id` hosts at least one visible free handle that can pair with `source_handle_id` under link-compat rules.
pub fn node_has_any_free_link_compatible_handle(scene: &BoardSceneState, style: &BoardStyleState, source_handle_id: &str, target_node_id: &str) -> bool {
    scene.handles.iter().any(|(id, handle)| handle.node_id == target_node_id && handle_eligible_link_target_ring(scene, style, id, source_handle_id))
}

/// 💫️ True when the handle may appear on a link-target ghost ring (`overview`/`normal` LOD).
pub fn handle_eligible_link_target_ring(scene: &BoardSceneState, style: &BoardStyleState, handle_id: &str, source_handle_id: &str) -> bool {
    if !scene.handle_selectable(handle_id) || !scene.handle_selectable(source_handle_id) {
        return false;
    }
    let Some(source) = scene.handles.get(source_handle_id) else {
        return false;
    };
    let Some(target) = scene.handles.get(handle_id) else {
        return false;
    };
    scene.link_pair_available(source, target) && handles_link_compatible_for_drag(scene, style, source, target)
}

pub fn board_edge_curve(scene: &BoardSceneState, style: &BoardStyleState, e: &EdgeData) -> Option<CubicBez> {
    if !style.has_ports() {
        let source_node = scene.nodes.get(&e.source)?;
        let target_node = scene.nodes.get(&e.target)?;
        let source_center = Point::new(source_node.x, source_node.y);
        let target_center = Point::new(target_node.x, target_node.y);
        let source_pos = style.node_rim_point_toward(source_node, target_center);
        let target_pos = style.node_rim_point_toward(target_node, source_center);
        return Some(compute_edge_bezier_points(source_pos, target_pos, source_center, target_center));
    }
    let source_handle = scene.handles.get(&e.source)?;
    let target_handle = scene.handles.get(&e.target)?;
    let (source_pos, source_out, _) = handle_cap_attachment(scene, style, source_handle)?;
    let (target_pos, target_out, _) = handle_cap_attachment(scene, style, target_handle)?;
    Some(compute_edge_bezier_outward(source_pos, target_pos, source_out, target_out))
}

/// 🪢️ Separates coincident edges or routes a self-loop outside its node.
pub fn routed_board_edge_curve(base: CubicBez, offset: f64, loop_center: Option<Point>) -> CubicBez {
    let (a, b) = (base.p0(), base.p3());
    if let Some(center) = loop_center {
        let middle = Point::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
        let (mut x, mut y) = (middle.x - center.x, middle.y - center.y);
        let length = x.hypot(y);
        if length < 1e-9 { (x, y) = (0.0, -1.0); } else { (x, y) = (x / length, y / length); }
        let reach = 40.0 * (1.0 + offset / (40.0 + offset.abs()));
        return CubicBez::new(a, Point::new(a.x + x * reach - y * reach, a.y + y * reach + x * reach), Point::new(b.x + x * reach + y * reach, b.y + y * reach - x * reach), b);
    }
    if offset == 0.0 { return base; }
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length = dx.hypot(dy);
    let (x, y) = if length < 1e-9 { (0.0, offset) } else { (-dy * offset / length, dx * offset / length) };
    let (p, q) = (base.p1(), base.p2());
    CubicBez::new(a, Point::new(p.x + x, p.y + y), Point::new(q.x + x, q.y + y), b)
}

/// 📏️ Keeps ordinary edge spacing and compresses dense groups around their common endpoints.
fn parallel_board_edge_offset(base: CubicBez, rank: usize, count: usize) -> f64 {
    let chord = (base.p3().x - base.p0().x).hypot(base.p3().y - base.p0().y);
    let gaps = count.saturating_sub(1) as f64;
    let spread = chord.clamp(144.0, 720.0);
    let step = (spread / gaps.max(1.0)).min(18.0);
    (rank as f64 - gaps * 0.5) * step
}

/// 🗺️ Edge ranks for one geometry pass, derived in edge-id order across the full scene.
pub struct BoardEdgeRoutes<'a> {
    ranks: std::collections::HashMap<&'a str, (usize, usize)>,
}

impl<'a> BoardEdgeRoutes<'a> {
    pub fn new(scene: &'a BoardSceneState) -> Self {
        let mut ranks = std::collections::HashMap::new();
        if scene.allow_multigraph_links {
            let mut pairs = std::collections::HashMap::new();
            for edge in scene.edges.values() {
                let (count, _) = pairs.entry((edge.source.as_str(), edge.target.as_str())).or_insert((0usize, 0usize));
                *count += 1;
            }
            for edge in scene.edges.values() {
                if let Some((count, rank)) = pairs.get_mut(&(edge.source.as_str(), edge.target.as_str())) {
                    if *count > 1 {
                        ranks.insert(edge.id.as_str(), (*rank, *count));
                        *rank += 1;
                    }
                }
            }
        }
        Self { ranks }
    }

    pub fn curve(&self, scene: &BoardSceneState, style: &BoardStyleState, edge: &EdgeData) -> Option<CubicBez> {
        let base = board_edge_curve(scene, style, edge)?;
        if !scene.allow_multigraph_links {
            return Some(base);
        }
        let (rank, count) = self.ranks.get(edge.id.as_str()).copied().unwrap_or((0, 1));
        let loop_node = if style.has_ports() {
            let source = scene.handles.get(&edge.source)?;
            let target = scene.handles.get(&edge.target)?;
            (source.node_id == target.node_id).then(|| source.node_id.as_str())
        } else {
            (edge.source == edge.target).then(|| edge.source.as_str())
        };
        if let Some(node) = loop_node.and_then(|id| scene.nodes.get(id)) {
            let bounds = style.node_world_bounds(node, 0.0);
            let extent = (bounds.max_x - bounds.min_x).max(bounds.max_y - bounds.min_y);
            return Some(routed_board_edge_curve(base, extent + rank as f64 * 18.0, Some(Point::new(node.x, node.y))));
        }
        let offset = parallel_board_edge_offset(base, rank, count);
        Some(routed_board_edge_curve(base, offset, None))
    }
}

pub fn link_drag_wire_curve_world(scene: &BoardSceneState, style: &BoardStyleState, source_id: &str, target_id: Option<&str>, end_world: Point) -> Option<CubicBez> {
    let source_handle = scene.handles.get(source_id)?;
    let (source_pos, source_out, _) = handle_cap_attachment(scene, style, source_handle)?;
    let (target_pos, target_out) = if let Some(tid) = target_id {
        let (peak, outward, _) = handle_cap_attachment(scene, style, scene.handles.get(tid)?)?;
        (peak, outward)
    } else {
        (end_world, Vec2::ZERO)
    };
    Some(compute_edge_bezier_outward(source_pos, target_pos, source_out, target_out))
}

pub fn wire_curve(scene: &BoardSceneState, style_state: &BoardStyleState, w: &WireData) -> Option<CubicBez> {
    let end_world = match (&w.target, w.end_x, w.end_y) {
        (None, Some(x), Some(y)) if x.is_finite() && y.is_finite() => Point::new(x, y),
        (Some(tid), _, _) => {
            scene.handles.get(tid)?;
            return board_edge_curve(scene, style_state, &EdgeData { label: None,
                id: w.id.clone(),
                source: w.source.clone(),
                target: tid.clone(),
                selected: w.selected,
                visible: w.visible,
                locked: w.locked,
                style: w.style.clone(),
                edge_kind: String::new(),
                source_tip: None,
                target_tip: None,
                properties: w.properties.clone(),
            });
        }
        _ => return None,
    };
    link_drag_wire_curve_world(scene, style_state, w.source.as_str(), None, end_world)
}

/// 🧭️ Minimap/overview LOD: group selection and bounded drag only — no per-node/edge/handle picks.
pub fn lod_disables_discrete_pick(scene: &BoardSceneState, style: &BoardStyleState) -> bool {
    matches!(current_draw_lod(scene, style), BoardDrawLod::Minimap | BoardDrawLod::Overview)
}

/// 🧭️ Minimap/overview LOD: pointer-down inside the selection AABB moves the group without a discrete hit.
pub fn board_lod_uses_bounded_drag(scene: &BoardSceneState, style: &BoardStyleState) -> bool {
    matches!(current_draw_lod(scene, style), BoardDrawLod::Minimap | BoardDrawLod::Overview)
}

pub fn resolve_node_hit_world(scene: &BoardSceneState, style: &BoardStyleState, point: Point) -> Option<String> {
    for n in scene.nodes.values().rev() {
        if !n.visible {
            continue;
        }
        match n.shape {
            NodeShape::Rectangle => {
                let hw = style.scaled_node_width(n) / 2.0;
                let hh = style.scaled_node_height(n) / 2.0;
                if (point.x - n.x).abs() <= hw && (point.y - n.y).abs() <= hh {
                    return Some(n.id.clone());
                }
            }
            NodeShape::Circle => {
                if distance_between(point, Point::new(n.x, n.y)) <= style.scaled_node_radius(n) {
                    return Some(n.id.clone());
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod routed_tests {
    use super::*;

    #[test]
    fn parallel_routes_keep_small_gaps_and_bound_the_width_of_dense_groups() {
        let cases: serde_json::Value = serde_json::from_str(include_str!("parallel-lane-aperture.json")).unwrap();
        for row in cases.as_array().unwrap() {
            let chord = row["chord"].as_f64().unwrap();
            let count = row["count"].as_u64().unwrap() as usize;
            let base = CubicBez::new(Point::new(0.0, 0.0), Point::new(chord / 3.0, 0.0), Point::new(chord * 2.0 / 3.0, 0.0), Point::new(chord, 0.0));
            for (rank, offset) in row["ranks"].as_array().unwrap().iter().zip(row["offsets"].as_array().unwrap()) {
                let actual = parallel_board_edge_offset(base, rank.as_u64().unwrap() as usize, count);
                let expected = offset.as_f64().unwrap();
                assert!((actual - expected).abs() < 1e-10, "{}: {actual} != {expected}", row["name"]);
                let curve = routed_board_edge_curve(base, actual, None);
                assert_eq!((curve.p0(), curve.p3()), (base.p0(), base.p3()));
                assert!((curve.p1().y - expected).abs() < 1e-10);
                assert!((curve.p2().y - expected).abs() < 1e-10);
            }
            if count > 1 {
                for rank in 1..count {
                    assert!(parallel_board_edge_offset(base, rank, count) > parallel_board_edge_offset(base, rank - 1, count));
                }
            }
        }
    }

    #[test]
    fn parallel_offsets_and_loops_have_distinct_geometry() {
        let base = CubicBez::new(Point::new(0.0, 0.0), Point::new(3.0, 0.0), Point::new(7.0, 0.0), Point::new(10.0, 0.0));
        let plain = routed_board_edge_curve(base, 0.0, None);
        assert_eq!((plain.p1(), plain.p2()), (base.p1(), base.p2()));
        let above = routed_board_edge_curve(base, 20.0, None);
        let below = routed_board_edge_curve(base, -20.0, None);
        assert_eq!((above.p0(), above.p3()), (base.p0(), base.p3()));
        assert!(above.p1().y > 0.0 && below.p1().y < 0.0);
        let loop_a = routed_board_edge_curve(base, 0.0, Some(Point::new(5.0, 5.0)));
        let loop_b = routed_board_edge_curve(base, 20.0, Some(Point::new(5.0, 5.0)));
        assert_ne!(loop_a.p1(), loop_b.p1());
        assert_eq!((loop_a.p0(), loop_a.p3()), (base.p0(), base.p3()));
    }
}
