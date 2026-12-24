//! 🔪️ Face surgery: the patch trimming, the carried edge minting, the original face rebuild and the patch and corner face assembly. See [`super`].

use super::*;
use semio_framework_3d_brep_representation::arena::LoopId;

// #region 🔖️Surgery
/// 🎨️ Orders the patch's two ends by its own run parameter and derives the end trims: an iso-line
/// wherever both faces stop at the same station (every constant-radius blend, whose cap plane is
/// perpendicular to its axis), the exact conic otherwise.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn trim_patch(body: &Body, edge: EdgeId, patch: &mut Patch, corners: &BTreeMap<VertexId, Corner>) -> Result<(), KernelError> {
    if patch.closed {
        patch.run = [(0.0, TAU); 2];
        patch.ends = [EndTrim::Iso(0.0), EndTrim::Iso(TAU)];
        return Ok(());
    }
    let faces = patch.faces;
    let mut ends = patch.end_vertex;
    let at = |ends: &[VertexId; 2], slot: usize, i: usize| corners[&ends[slot]].runs[&(edge, faces[i])];
    let position = |vertex: VertexId| body.vertices.get(vertex).map(|v| v.position).ok_or_else(|| KernelError::MissingEntity("vertex".into()));
    let along = position(ends[1])? - position(ends[0])?;
    for i in 0..2 {
        if let Curve3::Line { dir, .. } = patch.tangency(i) {
            if (at(&ends, 1, i) - at(&ends, 0, i)) * dir.dot(along).signum() < -WELD {
                return Err(BlendRefusal::BlendsOverlap.into());
            }
        }
    }
    if at(&ends, 0, 0) > at(&ends, 1, 0) {
        ends.swap(0, 1);
    }
    let mut run = [(0.0, 0.0); 2];
    for (i, entry) in run.iter_mut().enumerate() {
        let (lo, hi) = (at(&ends, 0, i), at(&ends, 1, i));
        if hi - lo < -WELD {
            return Err(BlendRefusal::BlendsOverlap.into());
        }
        *entry = (lo, hi);
    }
    patch.end_vertex = ends;
    patch.run = run;
    for slot in 0..2 {
        let (a, b) = (at(&ends, slot, 0), at(&ends, slot, 1));
        if let Some(chain) = corners[&ends[slot]].compound.as_ref().and_then(|compound| compound.chains.get(&edge)) {
            patch.ends[slot] = EndTrim::Chain(chain.clone());
            continue;
        }
        if let Some(contact) = corners[&ends[slot]].trims.get(&edge) {
            patch.ends[slot] = EndTrim::Conic(contact.clone());
            continue;
        }
        let Some(cap) = corners[&ends[slot]].cap else {
            patch.ends[slot] = EndTrim::Iso(a);
            continue;
        };
        let (point, normal) = face_plane(body, cap)?;
        patch.ends[slot] = if (a - b).abs() <= 1e-9 && iso_lies_in_plane(patch, a, point, normal) {
            EndTrim::Iso(a)
        } else {
            EndTrim::Conic(conic_end_trim(patch, point, normal)?)
        };
    }
    Ok(())
}

/// 🎨️ Whether the patch's own cross-section at run parameter `w` lies IN the given plane — the
/// precondition for trimming that end with an iso-line instead of the plane's own conic section.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn iso_lies_in_plane(patch: &Patch, w: f64, plane_point: Pnt3, plane_normal: Vec3) -> bool {
    let curve = patch.surface.isocurve(patch.run_dir(), w);
    let (lo, hi) = (patch.cross[0], patch.cross[1]);
    (0..=8).all(|i| {
        let t = lo + (hi - lo) * f64::from(i) / 8.0;
        (curve.eval(t) - plane_point).dot(plane_normal).abs() <= 1e-9
    })
}

/// 🎨️ The parameters an unblended edge keeps once the corners at its ends have pulled them back.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn carried_params(body: &Body, edge: EdgeId, corners: &BTreeMap<VertexId, Corner>, solid_faces: &BTreeSet<FaceId>) -> Result<[f64; 2], KernelError> {
    let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
    let curve = body.curves3.get(ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
    let mut params = [ent.range.0, ent.range.1];
    for (slot, original) in [ent.v0, ent.v1].into_iter().enumerate() {
        if let Some(corner) = corners.get(&original) {
            let point = corner.points[&blended_face_of(body, edge, corner, solid_faces)?];
            params[slot] = curve_param_at(curve, point, ent.range).ok_or_else(|| KernelError::Operation("blend: a shortened endpoint is not on its own edge".into()))?;
        }
    }
    Ok(params)
}

/// 🎨️ Carries one unblended edge over into the result, shortened wherever a corner pulled one of
/// its ends back, with fresh vertices so the input solid stays intact. An edge shortened to nothing
/// is left out.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn mint_carried_edge(body: &mut Body, edge: EdgeId, corners: &BTreeMap<VertexId, Corner>, solid_faces: &BTreeSet<FaceId>, minted: &mut Minted, rec: &mut OpRecorder) -> Result<(), KernelError> {
    let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?.clone();
    let curve = body.curves3.get(ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?.clone();
    let params = carried_params(body, edge, corners, solid_faces)?;
    let originals = [ent.v0, ent.v1];
    let mut verts = originals;
    for slot in 0..2 {
        if let Some(corner) = corners.get(&originals[slot]) {
            verts[slot] = corner.verts[&blended_face_of(body, edge, corner, solid_faces)?];
            continue;
        }
        let position = body.vertices.get(originals[slot]).ok_or_else(|| KernelError::MissingEntity("vertex".into()))?.position;
        verts[slot] = minted.vertex(body, position, rec);
    }
    let span = ent.range.1 - ent.range.0;
    if originals.iter().any(|vertex| corners.contains_key(vertex)) && (params[1] - params[0]) * span.signum() < -WELD {
        return Err(BlendRefusal::BlendsOverlap.into());
    }
    let range = (params[0], params[1]);
    if let Some((fresh, _)) = minted.edge(body, &curve, Some(ent.curve), range, verts, rec) {
        minted.edges.insert(edge, fresh);
        minted.ranges.insert(edge, range);
    }
    Ok(())
}

/// 🎨️ A blended face an unblended edge touches at a corner — the face whose own boundary pulled that
/// edge's endpoint back to the corner point. At a tangent joint both its faces do, to one point.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn blended_face_of(body: &Body, edge: EdgeId, corner: &Corner, solid_faces: &BTreeSet<FaceId>) -> Result<FaceId, KernelError> {
    let hits: Vec<FaceId> = edge_faces(body, solid_faces, edge).into_iter().filter(|f| corner.points.contains_key(f)).collect();
    match hits.as_slice() {
        [first, rest @ ..] if rest.iter().all(|face| corner.points[face].distance(corner.points[first]) <= WELD) => Ok(*first),
        _ => Err(KernelError::Operation("blend: an unblended edge at a blended vertex touches no single blended face".into())),
    }
}

/// 🎨️ Rebuilds one original face: every selected edge becomes that face's own tangency curve, every
/// other edge is carried over (its p-curve reused verbatim, its parameter range remapped where a
/// corner shortened it), and a partially blended vertex splices in the blend's end curve.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn rebuild_face(body: &mut Body, face: FaceId, patches: &BTreeMap<EdgeId, Patch>, corners: &BTreeMap<VertexId, Corner>, minted: &Minted, rec: &mut OpRecorder) -> Result<Option<FaceId>, KernelError> {
    let fd = body.faces.get(face).ok_or_else(|| KernelError::MissingEntity("face".into()))?.clone();
    let surface = body.surfaces.get(fd.surface).unwrap().clone();
    let outer = fd.outer.ok_or_else(|| KernelError::Operation("blend: face has no outer loop".into()))?;
    let mut members = rebuild_ring(body, face, &surface, outer, patches, corners, minted)?;
    let mut holes = fd.inners.iter().map(|&ring| rebuild_ring(body, face, &surface, ring, patches, corners, minted)).collect::<Result<Vec<_>, _>>()?;
    if vanished(&members) {
        return Ok(None);
    }
    Ok(Some(attach_with_pcurves(body, fd.surface, &mut members, &mut holes, fd.flipped, rec)))
}

/// 🎨️ Whether a face's outer ring encloses nothing: no edge left, or one edge there and back.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn vanished(members: &[Member]) -> bool {
    members.is_empty() || (members.len() == 2 && members[0].edge == members[1].edge)
}

/// 🎨️ A face's use of a minted blend edge, with the p-curve of that edge's own curve.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn blend_member(body: &Body, surface: &Surface, (edge, reversed): (EdgeId, bool), forward: bool) -> Result<Member, KernelError> {
    let ent = body.edges.get(edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
    let curve = body.curves3.get(ent.curve).ok_or_else(|| KernelError::MissingEntity("curve".into()))?;
    Ok(Member { edge, forward: forward != reversed, pcurve: blend_pcurve(surface, curve, ent.range)?, prange: ent.range })
}

/// 🎨️ The members of one boundary ring of `face` after surgery — its outer loop or a hole's.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn rebuild_ring(body: &Body, face: FaceId, surface: &Surface, ring: LoopId, patches: &BTreeMap<EdgeId, Patch>, corners: &BTreeMap<VertexId, Corner>, minted: &Minted) -> Result<Vec<Member>, KernelError> {
    let ring = body.loop_coedges(ring);
    let turned = body.faces.get(face).is_some_and(|face| face.flipped);
    let mut members: Vec<Member> = Vec::with_capacity(ring.len() + 2);
    for &cid in &ring {
        let coedge = body.coedges.get(cid).unwrap().clone();
        let end_vertex = body.coedge_endpoints(cid).map(|(_, b)| b).ok_or_else(|| KernelError::Operation("blend: broken coedge".into()))?;
        if let Some(patch) = patches.get(&coedge.edge) {
            let i = patch.faces.iter().position(|f| *f == face).ok_or_else(|| KernelError::Operation("blend: a patch does not know its own face".into()))?;
            if let Some(&fresh) = minted.tangency.get(&(patch.edge, i)) {
                members.push(blend_member(body, surface, fresh, patch_tangency_forward(patch, i) == (patch.flipped != turned))?);
            }
        } else if let Some(&range) = minted.ranges.get(&coedge.edge) {
            let original = body.edges.get(coedge.edge).map(|e| e.range).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
            let pcurve_id = coedge.pcurve.ok_or_else(|| KernelError::Operation("blend: the input solid has a coedge without a p-curve".into()))?;
            let pcurve = body.curves2.get(pcurve_id).ok_or_else(|| KernelError::MissingEntity("pcurve".into()))?.clone();
            members.push(Member { edge: minted.edges[&coedge.edge], forward: coedge.forward, pcurve, prange: remap_prange(coedge.prange, original, range) });
        }
        if let Some(corner) = corners.get(&end_vertex) {
            if corner.cap == Some(face) {
                let patch = &patches[&corner.corner_edges[0]];
                let slot = usize::from(patch.end_vertex[1] == end_vertex);
                members.extend(end_members(body, surface, minted.ends.get(&(patch.edge, slot)), patch_end_forward(patch, slot) == (patch.flipped != turned))?);
            }
            let spliced = corner.compound.as_ref().and_then(|compound| compound.splice.as_ref()).is_some_and(|(at, _)| *at == face);
            if let (true, Some(&fresh), Some(patch)) = (spliced, minted.splices.get(&end_vertex), patches.get(&coedge.edge)) {
                let mut member = blend_member(body, surface, fresh, true)?;
                let side = usize::from(patch.faces[1] == face);
                let arrival = patch.tangency(side).eval(corner.runs[&(coedge.edge, face)]);
                if body.vertices.get(walked(body, &member)?.0).is_none_or(|vertex| vertex.position.distance(arrival) > WELD) {
                    member.forward = !member.forward;
                }
                members.push(member);
            }
        }
    }
    Ok(members)
}

/// 🎨️ A p-curve's own sub-range for a shortened edge — the same affine `s` the same-parameter law
/// maps `range` onto `prange` with.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn remap_prange(prange: (f64, f64), original: (f64, f64), trimmed: (f64, f64)) -> (f64, f64) {
    let span = original.1 - original.0;
    if span.abs() <= 1e-15 {
        return prange;
    }
    let at = |t: f64| prange.0 + (prange.1 - prange.0) * (t - original.0) / span;
    (at(trimmed.0), at(trimmed.1))
}

/// 🎨️ How the patch itself traverses its own tangency curve `i`: the ring is
/// `[tangency 0, end@hi, tangency 1, end@lo]` when that walks `(u, v)` counter-clockwise and its
/// reverse otherwise. Every ADJACENT face traverses the same edge the other way round, which is
/// exactly what a closed, coherently oriented shell means — so no face outside the patch needs its
/// own winding derivation.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn patch_tangency_forward(patch: &Patch, i: usize) -> bool {
    patch.ring_is_ccw() == (i == 0)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn patch_end_forward(patch: &Patch, slot: usize) -> bool {
    patch.ring_is_ccw() == (slot == 1)
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn build_patch_face(body: &mut Body, edge: EdgeId, patch: &Patch, minted: &Minted, rec: &mut OpRecorder) -> Result<Option<FaceId>, KernelError> {
    let surface = patch.surface.clone();
    let tangency = |i: usize| (minted.tangency.get(&(edge, i)), patch_tangency_forward(patch, i));
    let end = |slot: usize| (minted.ends.get(&(edge, slot)), patch_end_forward(patch, slot));
    let tangent = |i: usize| {
        let (fresh, forward) = tangency(i);
        fresh.map(|&fresh| blend_member(body, &surface, fresh, forward)).into_iter().collect::<Result<Vec<_>, _>>()
    };
    let across = |slot: usize| {
        let (fresh, forward) = end(slot);
        end_members(body, &surface, fresh, forward)
    };
    let entries = if patch.ring_is_ccw() { [tangent(0), across(1), tangent(1), across(0)] } else { [across(0), tangent(1), across(1), tangent(0)] };
    let mut members = Vec::with_capacity(5);
    for entry in entries {
        members.extend(entry?);
    }
    if vanished(&members) {
        return Ok(None);
    }
    let surface_id = body.surfaces.insert(surface);
    Ok(Some(attach_with_pcurves(body, surface_id, &mut members, &mut [], patch.flipped, rec)))
}

/// 🎨️ Builds the corner face from the three end curves meeting at a fully blended vertex, chaining
/// them into a ring by their shared vertices — the traversal sense is forced by shell closure (the
/// opposite of each patch's own), so the ring's winding needs no independent derivation.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn build_corner_face(body: &mut Body, vertex: VertexId, corner: &Corner, patches: &BTreeMap<EdgeId, Patch>, minted: &Minted, rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    let surface = corner.corner_surface.clone().expect("corner face has a surface");
    let surface_id = body.surfaces.insert(surface.clone());
    let mut pending: Vec<(Member, VertexId, VertexId)> = Vec::new();
    for &edge in &corner.corner_edges {
        let patch = &patches[&edge];
        let slot = usize::from(patch.end_vertex[1] == vertex);
        for member in end_members(body, &surface, minted.ends.get(&(edge, slot)), !patch_end_forward(patch, slot))? {
            let (from, to) = walked(body, &member)?;
            pending.push((member, from, to));
        }
    }
    let mut ordered = vec![pending.remove(0)];
    while !pending.is_empty() {
        let tail = ordered.last().unwrap().2;
        let index = pending.iter().position(|entry| entry.1 == tail).ok_or_else(|| KernelError::Operation("blend: the corner's end curves do not form a ring".into()))?;
        ordered.push(pending.remove(index));
    }
    if ordered.first().unwrap().1 != ordered.last().unwrap().2 {
        return Err(KernelError::Operation("blend: the corner ring does not close".into()));
    }
    let mut members: Vec<Member> = ordered.into_iter().map(|(member, _, _)| member).collect();
    let flipped = corner.corner_edges.first().is_some_and(|edge| patches[edge].flipped);
    Ok(attach_with_pcurves(body, surface_id, &mut members, &mut [], flipped, rec))
}

/// 🧭️ The vertices a member runs from and to.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn walked(body: &Body, member: &Member) -> Result<(VertexId, VertexId), KernelError> {
    let entity = body.edges.get(member.edge).ok_or_else(|| KernelError::MissingEntity("edge".into()))?;
    Ok(if member.forward { (entity.v0, entity.v1) } else { (entity.v1, entity.v0) })
}

/// 🧵️ A face's use of a patch end's stretches, walked from the patch's first face to its second when
/// `forward`, and the other way round otherwise.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn end_members(body: &Body, surface: &Surface, stretches: Option<&Vec<(EdgeId, bool)>>, forward: bool) -> Result<Vec<Member>, KernelError> {
    let mut members = stretches.into_iter().flatten().map(|&fresh| blend_member(body, surface, fresh, forward)).collect::<Result<Vec<_>, _>>()?;
    if !forward {
        members.reverse();
    }
    Ok(members)
}

/// 🎭️ One face of a compound corner from its ring of minted edges, already in order.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn build_ring_face(body: &mut Body, surface: &Surface, ring: &[(EdgeId, bool)], rec: &mut OpRecorder) -> Result<FaceId, KernelError> {
    let mut members = ring.iter().map(|&fresh| blend_member(body, surface, fresh, true)).collect::<Result<Vec<_>, _>>()?;
    let surface_id = body.surfaces.insert(surface.clone());
    Ok(attach_with_pcurves(body, surface_id, &mut members, &mut [], false, rec))
}
// #endregion 🔖️Surgery
