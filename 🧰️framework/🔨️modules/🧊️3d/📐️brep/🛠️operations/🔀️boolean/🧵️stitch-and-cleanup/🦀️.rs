//! 🧵️ Stitch and cleanup: the selected face stitching, the shell grouping and the removal of orphan solids, faces, edges and vertices. See [`super`].

use super::*;

// #region 🔖️Scoping
// #region 🔖️Stitch
/// 🔀 Groups `selected` faces into connected shells via shared edges, orients every group outward
/// (flipping the whole group when its net signed volume comes out negative), then assembles ONE
/// solid out of all of them: a group that a containment test ([`solid_wholly_inside`]) places
/// inside another becomes an inverted VOID shell, and every remaining group joins the outer shell.
/// 🐛 This used to return only the largest-volume group and leave the rest live-but-unreturned,
/// which silently dropped every other lump: two barely-tangent spheres united to the volume of ONE
/// sphere. Disjoint lumps sharing one shell is the same representation
/// [`trivial_topology_fast_path`]'s own disjoint-union branch already produces.
/// 🐛 The sign probe's own `chord_tol` used to be `1e-6`: for a full-circle imprint edge that made
/// `segments_for_chord_deviation` sample ~1700+ boundary points, and `ear_clip`'s O(n³) worst case
/// over that many points took minutes. Only the SIGN of this volume is used here (to decide
/// whether to flip a group's faces), so it now matches `validation_report`'s own sign-probe
/// tolerance (`PROBE_TOL = 1e-3`) instead of a precision this call never needed.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn stitch_selected_faces(body: &mut Body, selected: &[FaceId], tol: f64, rec: &mut OpRecorder) -> Result<SolidId, KernelError> {
    let groups = group_shells(body, selected);
    if groups.is_empty() {
        return Err(KernelError::Boolean(BooleanError::InvalidResult("stitch produced no shells".into())));
    }
    let mut lumps: Vec<(Vec<FaceId>, ShellId, SolidId)> = Vec::with_capacity(groups.len());
    for group in groups {
        let shell = add_shell(body, group.clone(), rec);
        if shell_signed_volume(body, shell, 1e-3).unwrap_or(0.0) < 0.0 {
            for &f in &group {
                flip_face(body, f);
            }
        }
        let solid = add_solid(body, shell, Vec::new(), rec);
        lumps.push((group, shell, solid));
    }
    let mut void_of: Vec<Option<usize>> = vec![None; lumps.len()];
    for inner in 0..lumps.len() {
        for outer in 0..lumps.len() {
            if inner == outer || void_of[outer] == Some(inner) {
                continue;
            }
            if solid_wholly_inside(body, lumps[inner].2, lumps[outer].2, tol)? {
                void_of[inner] = Some(outer);
                break;
            }
        }
    }
    let mut outer_faces: Vec<FaceId> = Vec::new();
    let mut void_shells: Vec<ShellId> = Vec::new();
    for (index, (group, shell, _)) in lumps.iter().enumerate() {
        if void_of[index].is_some() {
            for &f in group {
                flip_face(body, f);
            }
            void_shells.push(*shell);
        } else {
            outer_faces.extend(group.iter().copied());
        }
    }
    for (index, (_, shell, solid)) in lumps.iter().enumerate() {
        if let Some(label) = body.solids.get(*solid).map(|s| s.label) {
            rec.record_deleted(label);
        }
        body.solids.remove(*solid);
        if void_of[index].is_none() {
            if let Some(label) = body.shells.get(*shell).map(|s| s.label) {
                rec.record_deleted(label);
            }
            body.shells.remove(*shell);
        }
    }
    if outer_faces.is_empty() {
        return Err(KernelError::Boolean(BooleanError::InvalidResult("stitch found only enclosed shells and no outer boundary".into())));
    }
    let outer = add_shell(body, outer_faces, rec);
    Ok(add_solid(body, outer, void_shells, rec))
}

/// 🧵 Makes the selected faces stitchable as 2-manifold lumps. Vertices of the kept faces that sit at one position (the corner two touching operands share) are welded to one id, then every edge used by more than two coedges — an edge or tangent curve where lumps merely touch — is split: the coedges are paired around the edge by the angle of each face's inward direction in the plane normal to it, each face pairing with its angular neighbour on its material side, and every pair beyond the first gets its own copy of the edge, so each lump keeps a manifold boundary while the copies keep sharing their carrier curve and end vertices.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn separate_contact_lumps(body: &mut Body, selected: &[FaceId], tol: f64, rec: &mut OpRecorder) {
    let mut coedges_of_edge: HashMap<EdgeId, Vec<(CoedgeId, FaceId)>> = HashMap::new();
    for &face in selected {
        for coedge in body.face_coedges(face) {
            if let Some(edge) = body.coedges.get(coedge).map(|c| c.edge) {
                coedges_of_edge.entry(edge).or_default().push((coedge, face));
            }
        }
    }
    let mut canonical: Vec<(Pnt3, VertexId)> = Vec::new();
    let radius = tol.max(1e-9) * 10.0;
    let mut edges: Vec<EdgeId> = coedges_of_edge.keys().copied().collect();
    edges.sort();
    for &edge in &edges {
        let Some(data) = body.edges.get(edge).cloned() else { continue };
        let mut welded = [data.v0, data.v1];
        for vertex in &mut welded {
            let Some(position) = body.vertices.get(*vertex).map(|v| v.position) else { continue };
            match canonical.iter().find(|(p, _)| p.distance(position) <= radius) {
                Some(&(_, existing)) => *vertex = existing,
                None => canonical.push((position, *vertex)),
            }
        }
        if let Some(entry) = body.edges.get_mut(edge) {
            (entry.v0, entry.v1) = (welded[0], welded[1]);
        }
    }
    let open: Vec<EdgeId> = edges.iter().copied().filter(|edge| coedges_of_edge[edge].len() == 1).collect();
    let mut merged: HashSet<EdgeId> = HashSet::new();
    for (i, &keep) in open.iter().enumerate() {
        if merged.contains(&keep) {
            continue;
        }
        for &other in &open[i + 1..] {
            if merged.contains(&other) {
                continue;
            }
            let (Some(a), Some(b)) = (body.edges.get(keep).cloned(), body.edges.get(other).cloned()) else { continue };
            let closed = a.v0 == a.v1 && b.v0 == b.v1 && a.v0 == b.v0;
            let same_sense = if closed {
                let (Some(ca), Some(cb)) = (body.curves3.get(a.curve), body.curves3.get(b.curve)) else { continue };
                ca.tangent(a.range.0).zip(cb.tangent(b.range.0)).is_some_and(|(x, y)| x.dot(y) >= 0.0)
            } else {
                a.v0 == b.v0 && a.v1 == b.v1
            };
            let opposite_sense = if closed { !same_sense } else { a.v0 == b.v1 && a.v1 == b.v0 };
            if (a.v0 == a.v1 && !closed) || !(same_sense || opposite_sense) {
                continue;
            }
            let (Some(ca), Some(cb)) = (body.curves3.get(a.curve), body.curves3.get(b.curve)) else { continue };
            let along = |t: f64| if same_sense { t } else { 1.0 - t };
            let coincide = [0.25, 0.5, 0.75].into_iter().all(|t| ca.eval(a.range.0 + (a.range.1 - a.range.0) * t).distance(cb.eval(b.range.0 + (b.range.1 - b.range.0) * along(t))) <= radius);
            if !coincide {
                continue;
            }
            for &(coedge, _) in &coedges_of_edge[&other] {
                if let Some(entry) = body.coedges.get_mut(coedge) {
                    entry.edge = keep;
                    entry.forward ^= !same_sense;
                }
            }
            merged.insert(other);
            break;
        }
    }
    for &edge in &edges {
        if merged.contains(&edge) {
            continue;
        }
        let uses = &coedges_of_edge[&edge];
        if uses.len() < 3 || uses.len() % 2 != 0 {
            continue;
        }
        let Some(pairs) = pair_coedges_around_edge(body, edge, uses) else { continue };
        let Some(data) = body.edges.get(edge).cloned() else { continue };
        for pair in pairs.into_iter().skip(1) {
            let copy = make_edge(body, data.curve, data.range, data.v0, data.v1, data.tol, rec);
            for coedge in pair {
                if let Some(entry) = body.coedges.get_mut(coedge) {
                    entry.edge = copy;
                }
            }
        }
    }
}

/// 🧵 Angular distance below which two wedge faces around one edge lie in the same direction (two surfaces tangent along the edge: a cylinder resting against a plane); the one whose material turns towards decreasing angle comes first, so each wedge's neighbour on its material side is the wedge it truly pairs with.
const WEDGE_TIE: f64 = 1e-9;

/// 🧵 Pairs the coedges meeting at one non-manifold `edge` into material wedges: each coedge pairs with the neighbour, in angular order around the edge, on the side its solid material lies, when that neighbour's material faces back. `None` when the wedges do not tile (a degenerate contact), leaving the edge alone.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn pair_coedges_around_edge(body: &Body, edge: EdgeId, uses: &[(CoedgeId, FaceId)]) -> Option<Vec<[CoedgeId; 2]>> {
    let data = body.edges.get(edge)?;
    let curve = body.curves3.get(data.curve)?;
    let middle = 0.5 * (data.range.0 + data.range.1);
    let along = curve.tangent(middle)?.normalized()?;
    let reference = along.any_orthogonal();
    let around = along.cross(reference);
    let mut wedges: Vec<(f64, f64, CoedgeId)> = Vec::with_capacity(uses.len());
    for &(coedge, face) in uses {
        let (co, face_data) = (body.coedges.get(coedge)?, body.faces.get(face)?);
        let surface = body.surfaces.get(face_data.surface)?;
        let pcurve = body.curves2.get(co.pcurve?)?;
        let uv = pcurve.eval(0.5 * (co.prange.0 + co.prange.1));
        let outward = surface.normal(uv.x, uv.y)?.normalized()? * if face_data.flipped { -1.0 } else { 1.0 };
        let travel = along * if co.forward != face_data.flipped { 1.0 } else { -1.0 };
        let inward = outward.cross(travel);
        let flat = |v: Vec3| v - along * v.dot(along);
        let direction = flat(inward).normalized()?;
        let material = flat(-outward).normalized()?;
        let angle = direction.dot(around).atan2(direction.dot(reference));
        let sense = if direction.cross(material).dot(along) >= 0.0 { 1.0 } else { -1.0 };
        wedges.push((angle, sense, coedge));
    }
    wedges.sort_by(|a, b| if (a.0 - b.0).abs() <= WEDGE_TIE { a.1.total_cmp(&b.1) } else { a.0.total_cmp(&b.0) });
    let count = wedges.len();
    let neighbour = |i: usize| if wedges[i].1 > 0.0 { (i + 1) % count } else { (i + count - 1) % count };
    let mut taken = vec![false; count];
    let mut pairs = Vec::with_capacity(count / 2);
    for i in 0..count {
        if taken[i] {
            continue;
        }
        let j = neighbour(i);
        if j == i || taken[j] || neighbour(j) != i || wedges[j].1 == wedges[i].1 {
            return None;
        }
        taken[i] = true;
        taken[j] = true;
        pairs.push([wedges[i].2, wedges[j].2]);
    }
    Some(pairs)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn group_shells(body: &Body, selected: &[FaceId]) -> Vec<Vec<FaceId>> {
    let mut edge_to_faces: HashMap<EdgeId, Vec<FaceId>> = HashMap::new();
    for &f in selected {
        for cid in body.face_coedges(f) {
            if let Some(co) = body.coedges.get(cid) {
                edge_to_faces.entry(co.edge).or_default().push(f);
            }
        }
    }
    let mut adjacency: std::collections::BTreeMap<FaceId, std::collections::BTreeSet<FaceId>> = std::collections::BTreeMap::new();
    for &f in selected {
        adjacency.entry(f).or_default();
    }
    for faces in edge_to_faces.values() {
        for i in 0..faces.len() {
            for j in (i + 1)..faces.len() {
                adjacency.entry(faces[i]).or_default().insert(faces[j]);
                adjacency.entry(faces[j]).or_default().insert(faces[i]);
            }
        }
    }
    let mut visited: HashSet<FaceId> = HashSet::new();
    let mut groups = Vec::new();
    for &f in selected {
        if visited.contains(&f) {
            continue;
        }
        let mut stack = vec![f];
        visited.insert(f);
        let mut comp = Vec::new();
        while let Some(cur) = stack.pop() {
            comp.push(cur);
            if let Some(neighbors) = adjacency.get(&cur) {
                for &n in neighbors {
                    if visited.insert(n) {
                        stack.push(n);
                    }
                }
            }
        }
        groups.push(comp);
    }
    groups
}
// #endregion 🔖️Stitch

// #region 🔖️Cleanup
/// 🔀 Removes every face of `solid`'s original shells that is NOT in `keep` (a face that WAS kept
/// survives as a floating face until [`stitch_selected_faces`]'s new shell picks it back up), then
/// drops the now-superseded shell(s)/solid wrapper itself.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn remove_solid_and_orphans(body: &mut Body, solid: SolidId, keep: &HashSet<FaceId>, rec: &mut OpRecorder) {
    let Some(data) = body.solids.get(solid).cloned() else { return };
    let shells: Vec<ShellId> = std::iter::once(data.outer).chain(data.inners.iter().copied()).collect();
    for shell_id in shells {
        let Some(shell) = body.shells.get(shell_id).cloned() else { continue };
        for f in shell.faces {
            if !keep.contains(&f) {
                remove_face(body, f, rec);
            }
        }
        if let Some(label) = body.shells.get(shell_id).map(|s| s.label) {
            rec.record_deleted(label);
        }
        body.shells.remove(shell_id);
    }
    if let Some(label) = body.solids.get(solid).map(|s| s.label) {
        rec.record_deleted(label);
    }
    body.solids.remove(solid);
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn remove_face(body: &mut Body, face: FaceId, rec: &mut OpRecorder) {
    let Some(data) = body.faces.get(face).cloned() else { return };
    let mut loops = Vec::new();
    if let Some(o) = data.outer {
        loops.push(o);
    }
    loops.extend(data.inners.iter().copied());
    for loop_id in loops {
        for cid in body.loop_coedges(loop_id) {
            body.coedges.remove(cid);
        }
        body.loops.remove(loop_id);
    }
    rec.record_deleted(data.label);
    body.faces.remove(face);
}

/// 🔀 Drops every edge/vertex THIS boolean minted that no live coedge/edge references any more —
/// the imprint pipeline creates edges/vertices speculatively (both faces of a pair queue the same
/// shared edge even when only one side ends up selected) and `remove_face` only clears coedges, not
/// the shared geometry underneath them.
/// 🐛 `protected` is every edge/vertex that predates the job, and the sweep may never cross it: a
/// bare [`semio_framework_3d_brep_representation::topology::Wire`]'s member edges
/// carry no coedge at all, so an unscoped orphan sweep read every live wire handle's geometry as
/// garbage and freed it — the same "a boolean frees what it did not create" law its operands are
/// now protected by.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn gc_orphan_edges_and_vertices(body: &mut Body, (protected_edges, protected_vertices): (&HashSet<EdgeId>, &HashSet<VertexId>), rec: &mut OpRecorder) {
    let used_edges: HashSet<EdgeId> = body.coedges.iter().map(|(_, c)| c.edge).collect();
    let dead_edges: Vec<EdgeId> = body.edges.iter().map(|(id, _)| id).filter(|id| !used_edges.contains(id) && !protected_edges.contains(id)).collect();
    for e in dead_edges {
        if let Some(data) = body.edges.get(e) {
            rec.record_deleted(data.label);
        }
        body.edges.remove(e);
    }
    let mut used_verts: HashSet<VertexId> = HashSet::new();
    for (_, e) in body.edges.iter() {
        used_verts.insert(e.v0);
        used_verts.insert(e.v1);
    }
    let dead_verts: Vec<VertexId> = body.vertices.iter().map(|(id, _)| id).filter(|id| !used_verts.contains(id) && !protected_vertices.contains(id)).collect();
    for v in dead_verts {
        if let Some(data) = body.vertices.get(v) {
            rec.record_deleted(data.label);
        }
        body.vertices.remove(v);
    }
}
// #endregion 🔖️Cleanup
// #endregion 🔖️ExactImprintEngine
