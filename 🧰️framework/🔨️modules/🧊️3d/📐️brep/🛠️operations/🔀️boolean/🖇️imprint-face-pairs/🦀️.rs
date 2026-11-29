//! 🖇️ Imprint face pairs: the pending imprint record, the face pair imprint through the surface intersection and the range splitting. See [`super`].

use super::*;

// #region 🔖️ExactImprintEngine
/// 🔀 One clipped piece of an intersection curve queued for imprint on one original face: `edge_id` is shared verbatim between the
/// two originating faces' queues (built once, used twice), so the two resulting halves share topology, not just geometry.
/// `pcurve_id` over `prange` is this face's own p-curve of that edge, in the edge's own order.
#[derive(Clone, Copy)]
pub(super) struct Pending {
    pub(super) edge_id: EdgeId,
    pub(super) pcurve_id: Curve2Id,
    pub(super) prange: (f64, f64),
    /// ✂️ A marker, not a piece: the imprint runs along this seam edge of the face, so the face must be cut open there instead of merged across it.
    pub(super) cut_only: bool,
}

semio_framework_value::artifact_retire_leaf!(Pending);

/// 🔀 One (face-of-A, face-of-B) imprint unit: intersect the two supports, clip every resulting
/// curve to both trims, and queue the imprint each side owes. The atomic unit of
/// [`BooleanPhase::Imprint`] — extracted verbatim out of the former `exact_imprint_boolean`'s inner
/// loop so the budgeted walk and the unbudgeted one run the SAME code (ticket
/// `26/09/09/PROCEDURAL-3D-END-TO-END`). A pair with nothing to imprint returns `Ok(())`.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
#[allow(clippy::too_many_arguments)]
pub(super) fn imprint_face_pair(
    body: &mut Body,
    (fa, fb): (FaceId, FaceId),
    (sa, bb_a): (&Surface, &semio_framework_3d_brep_representation::contract::Aabb),
    tol: f64,
    weld: &mut Vec<(Pnt3, VertexId)>,
    (pending_a, pending_b): (&mut HashMap<FaceId, Vec<Pending>>, &mut HashMap<FaceId, Vec<Pending>>),
    rec: &mut OpRecorder,
) -> Result<(), KernelError> {
    let Ok(bb_b) = face_aabb(body, fb) else { return Ok(()) };
    if !aabb_overlap(bb_a, &bb_b, tol) {
        return Ok(());
    }
    let Some(face_b) = body.faces.get(fb).cloned() else { return Ok(()) };
    let Some(sb) = body.surfaces.get(face_b.surface).cloned() else { return Ok(()) };
    let Ok(curves) = intersect_surface_surface(sa, &sb, tol) else { return Ok(()) };
    for ic in &curves {
        let bracket = intcurve_finite_bracket(body, ic, fa, fb);
        if curve3_extent(&ic.curve3, bracket) <= tol {
            continue;
        }
        let runs = clip_intcurve_to_faces(body, ic, fa, fb, tol);
        let runs = snap_runs_to_vertices(body, ic, (fa, fb), runs, tol);
        let runs = split_coincident_runs_at_vertices(body, ic, (fa, fb), runs, tol);
        for (t0, t1, full_period, touches) in runs {
            if (t1 - t0).abs() < 1e-9 {
                continue;
            }
            let p0 = ic.curve3.eval(t0);
            let p1 = ic.curve3.eval(t1);
            if !full_period && p0.distance(p1) <= tol.max(1e-9) {
                continue;
            }
            let along_a = coincident_boundary_edge(body, fa, ic, (t0, t1), tol);
            let along_b = coincident_boundary_edge(body, fb, ic, (t0, t1), tol);
            let (t0, t1) = if full_period {
                if let Some(edge) = along_a.or(along_b).and_then(|id| body.edges.get(id)) {
                    let point = body.vertices.get(edge.v0).ok_or_else(|| KernelError::MissingEntity(format!("vertex {}", edge.v0)))?.position;
                    let anchor = closest_parameter(&ic.curve3, (t0, t1), point, tol).t;
                    (anchor, anchor + (t1 - t0))
                } else { (t0, t1) }
            } else { (t0, t1) };
            let endpoints = (ic.curve3.eval(t0), ic.curve3.eval(t1));
            let middle = ic.curve3.eval(0.5 * (t0 + t1));
            for (face, along, pending) in [(fa, along_a, &mut *pending_a), (fb, along_b, &mut *pending_b)] {
                if let Some(edge_id) = along.filter(|&edge| edge_is_seam_of(body, face, edge)) {
                    let marker = body.curves2.insert(Curve2::Line { origin: Pnt2::new(0.0, 0.0), dir: Vec2::new(0.0, 0.0) });
                    pending.entry(face).or_default().push(Pending { edge_id, pcurve_id: marker, prange: (0.0, 0.0), cut_only: true });
                }
            }
            if let (Some(existing_a), Some(existing_b)) = (along_a, along_b) {
                let ea = if full_period { existing_a } else { boundary_subedge(body, fa, endpoints, middle, (tol, weld), rec)? };
                let eb = if full_period { existing_b } else { boundary_subedge(body, fb, endpoints, middle, (tol, weld), rec)? };
                if full_period { unify_closed_boundary_vertices(body, eb, ea, tol, weld)?; }
                if ea != eb {
                    unify_boundary_edges(body, eb, ea, tol, weld)?;
                }
                continue;
            }
            if along_a.is_some() || along_b.is_some() {
                let edge_id = match (along_a, along_b) {
                    (Some(existing), _) => if full_period { existing } else { boundary_subedge(body, fa, endpoints, middle, (tol, weld), rec)? },
                    (None, Some(existing)) => if full_period { existing } else { boundary_subedge(body, fb, endpoints, middle, (tol, weld), rec)? },
                    (None, None) => unreachable!("one operand runs along the segment"),
                };
                let reversed = if full_period {
                    let tangent = body.edges.get(edge_id).and_then(|edge| body.curves3.get(edge.curve).and_then(|curve| curve.tangent(edge.range.0)));
                    tangent.zip(ic.curve3.tangent(t0)).is_some_and(|(a, b)| a.dot(b) < 0.0)
                } else {
                    oriented_prange(body, edge_id, endpoints, (t0, t1)).0 != t0
                };
                let orient = |(s0, s1): (f64, f64)| if reversed { (s1, s0) } else { (s0, s1) };
                if along_a.is_none() {
                    let (curve, range) = pcurve_for_clip(sa, &ic.curve3, &ic.pcurve_a, (t0, t1), tol);
                    let (curve, prange) = pcurve_on_edge(body, sa, edge_id, (curve, orient(range)), tol);
                    pending_a.entry(fa).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve), prange, cut_only: false });
                }
                if along_b.is_none() {
                    let (curve, range) = pcurve_for_clip(&sb, &ic.curve3, &ic.pcurve_b, (t0, t1), tol);
                    let (curve, prange) = pcurve_on_edge(body, &sb, edge_id, (curve, orient(range)), tol);
                    pending_b.entry(fb).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve), prange, cut_only: false });
                }
                continue;
            }
            let marks = if full_period { touches } else { boundary_touch_parameters(body, ic, (fa, fb), (t0, t1), false, tol) };
            for (r0, r1, closed) in split_ranges((t0, t1), full_period, &marks) {
                let edge_id = build_imprint_edge(body, ic, (r0, r1), closed, (tol, weld), rec);
                let (curve_a, range_a) = pcurve_for_clip(sa, &ic.curve3, &ic.pcurve_a, (r0, r1), tol);
                let (curve_b, range_b) = pcurve_for_clip(&sb, &ic.curve3, &ic.pcurve_b, (r0, r1), tol);
                pending_a.entry(fa).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve_a), prange: range_a, cut_only: false });
                pending_b.entry(fb).or_default().push(Pending { edge_id, pcurve_id: body.curves2.insert(curve_b), prange: range_b, cut_only: false });
            }
        }
    }
    Ok(())
}

/// 🧭️ The sub-ranges a fresh imprint over `(t0, t1)` is built from when it must be cut at `marks`: an open run splits at every
/// interior mark; a closed one is re-anchored at its first mark and splits at the rest (a single mark leaves one closed edge
/// whose vertex sits on the boundary, none leaves the plain closed hole).
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn split_ranges((t0, t1): (f64, f64), closed: bool, marks: &[f64]) -> Vec<(f64, f64, bool)> {
    let period = t1 - t0;
    let mut cuts: Vec<f64> = marks.iter().map(|&m| if closed { t0 + (m - t0).rem_euclid(period) } else { m }).filter(|&m| closed || (m > t0 + 1e-9 && m < t1 - 1e-9)).collect();
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    if closed {
        match cuts.len() {
            0 => vec![(t0, t1, true)],
            1 => vec![(cuts[0], cuts[0] + period, true)],
            n => (0..n).map(|i| (cuts[i], if i + 1 < n { cuts[i + 1] } else { cuts[0] + period }, false)).collect(),
        }
    } else {
        let mut bounds = vec![t0];
        bounds.extend(cuts);
        bounds.push(t1);
        bounds.windows(2).map(|w| (w[0], w[1], false)).collect()
    }
}
// #endregion 🔖️Imprint

/// ✂️ Whether `edge` is a seam of `face`: used by two of its coedges in opposite senses, so the face lies on both sides of it.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn edge_is_seam_of(body: &Body, face: FaceId, edge: EdgeId) -> bool {
    let senses: Vec<bool> = body.face_coedges(face).into_iter().filter_map(|c| body.coedges.get(c)).filter(|c| c.edge == edge).map(|c| c.forward).collect();
    senses.len() >= 2 && senses.contains(&true) && senses.contains(&false)
}

/// ✂️ The p-curve of an EXISTING `edge` on `surface`, in the edge's own parameter: the candidate (built over the intersection curve's parameter, which differs from the edge's by a phase or a direction when the edge is another operand's boundary) is kept only when it lands on the edge curve at the same fractional parameter, otherwise it is refit against the edge itself so the same-parameter law holds.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn pcurve_on_edge(body: &Body, surface: &Surface, edge: EdgeId, (candidate, (p0, p1)): (Curve2, (f64, f64)), tol: f64) -> (Curve2, (f64, f64)) {
    let (Some(data), edge_tol) = (body.edges.get(edge), tol.min(Tol::DEFAULT.value()) * 0.5) else { return (candidate, (p0, p1)) };
    let Some(curve) = body.curves3.get(data.curve) else { return (candidate, (p0, p1)) };
    let lands = (0..=8).all(|i| {
        let fraction = i as f64 / 8.0;
        let uv = candidate.eval(p0 + (p1 - p0) * fraction);
        surface.eval(uv.x, uv.y).distance(curve.eval(data.range.0 + (data.range.1 - data.range.0) * fraction)) <= edge_tol
    });
    if lands {
        (candidate, (p0, p1))
    } else {
        arrangement::fitted_pcurve(surface, curve, data.range, edge_tol)
    }
}

/// ✂️ Splits every open run that lies along a boundary edge of either face at the boundary vertices it passes through, so each piece spans exactly one boundary edge: a run along a closed circle whose seam vertex sits inside it otherwise has no single edge to reuse and would bind to the complementary arc.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn split_coincident_runs_at_vertices(body: &Body, ic: &IntCurve, (fa, fb): (FaceId, FaceId), runs: Vec<(f64, f64, bool, Vec<f64>)>, tol: f64) -> Vec<(f64, f64, bool, Vec<f64>)> {
    let linear = tol.max(1e-9);
    let positions: Vec<Pnt3> = [fa, fb]
        .into_iter()
        .flat_map(|face| body.face_coedges(face))
        .filter_map(|c| body.coedge_endpoints(c))
        .filter_map(|(v, _)| body.vertices.get(v).map(|x| x.position))
        .collect();
    let mut out = Vec::with_capacity(runs.len());
    for (t0, t1, full_period, touches) in runs {
        if full_period || (coincident_boundary_edge(body, fa, ic, (t0, t1), tol).is_none() && coincident_boundary_edge(body, fb, ic, (t0, t1), tol).is_none()) {
            out.push((t0, t1, full_period, touches));
            continue;
        }
        let span = t1 - t0;
        let mut cuts: Vec<f64> = positions
            .iter()
            .map(|&p| closest_parameter(&ic.curve3, (t0, t1), p, linear))
            .filter(|hit| hit.distance <= linear * 10.0 && hit.t > t0 + 1e-6 * span.abs() && hit.t < t1 - 1e-6 * span.abs())
            .map(|hit| hit.t)
            .collect();
        cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * span.abs().max(1.0));
        let mut start = t0;
        for cut in cuts {
            out.push((start, cut, false, Vec::new()));
            start = cut;
        }
        out.push((start, t1, false, Vec::new()));
    }
    out
}

/// ✂️ Pulls a run's ends onto a vertex of either face that lies on the intersection curve a hair beyond the end: a clip that must stop where the trim test flips cannot reach a degenerate corner (a cone apex has no interior near it), so a ruling ending a few thousandths short of the apex would leave a dangling imprint instead of meeting the apex vertex.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn snap_runs_to_vertices(body: &Body, ic: &IntCurve, (fa, fb): (FaceId, FaceId), runs: Vec<(f64, f64, bool, Vec<f64>)>, tol: f64) -> Vec<(f64, f64, bool, Vec<f64>)> {
    let linear = tol.max(1e-9);
    let positions: Vec<Pnt3> = [fa, fb]
        .into_iter()
        .flat_map(|face| body.face_coedges(face))
        .filter_map(|c| body.coedge_endpoints(c))
        .filter_map(|(v, _)| body.vertices.get(v).map(|x| x.position))
        .collect();
    runs.into_iter()
        .map(|(mut t0, mut t1, full_period, touches)| {
            if !full_period {
                let reach = 5e-3 * (t1 - t0).abs();
                for position in &positions {
                    let hit = closest_parameter(&ic.curve3, (t0 - reach, t1 + reach), *position, linear);
                    if hit.distance > linear * 10.0 {
                        continue;
                    }
                    if hit.t < t0 && t0 - hit.t <= reach {
                        t0 = hit.t;
                    } else if hit.t > t1 && hit.t - t1 <= reach {
                        t1 = hit.t;
                    }
                }
            }
            (t0, t1, full_period, touches)
        })
        .collect()
}

/// ✂️ Splits imprint pieces where they cross one another on a face: two imprint curves that meet transversally (the two Steinmetz ellipses of equal crossing cylinders meet at two points) must share a vertex there, or the face's planar map has two edges crossing without a node. Each crossing found between two pieces queued on one face cuts the pieces it falls inside at a welded vertex; a freshly minted piece is replaced, on EVERY face that queued it, by its sub-pieces (their p-curve ranges are the matching fractions of the original), while an edge that already bounds a face is left alone.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub(super) fn split_crossing_pieces(body: &mut Body, (pending_a, pending_b): (&mut HashMap<FaceId, Vec<Pending>>, &mut HashMap<FaceId, Vec<Pending>>), (tol, weld): (f64, &mut Vec<(Pnt3, VertexId)>), rec: &mut OpRecorder) {
    let linear = tol.max(1e-9);
    let used: HashSet<EdgeId> = body.coedges.iter().map(|(_, c)| c.edge).collect();
    let mut cuts: HashMap<EdgeId, Vec<f64>> = HashMap::new();
    for pending in [&*pending_a, &*pending_b] {
        for pieces in pending.values() {
            let live: Vec<&Pending> = pieces.iter().filter(|p| !p.cut_only && !used.contains(&p.edge_id)).collect();
            for (i, p) in live.iter().enumerate() {
                for q in &live[i + 1..] {
                    if p.edge_id == q.edge_id {
                        continue;
                    }
                    let (Some(ep), Some(eq)) = (body.edges.get(p.edge_id), body.edges.get(q.edge_id)) else { continue };
                    let (Some(cp), Some(cq)) = (body.curves3.get(ep.curve), body.curves3.get(eq.curve)) else { continue };
                    for (tp, tq) in crossings(cp, ep.range, cq, eq.range, linear) {
                        let interior = |t: f64, (a, b): (f64, f64)| t > a.min(b) + 1e-7 * (b - a).abs() && t < a.max(b) - 1e-7 * (b - a).abs();
                        if interior(tp, ep.range) {
                            cuts.entry(p.edge_id).or_default().push(tp);
                        }
                        if interior(tq, eq.range) {
                            cuts.entry(q.edge_id).or_default().push(tq);
                        }
                    }
                }
            }
        }
    }
    for (edge_id, mut params) in cuts {
        let Some(edge) = body.edges.get(edge_id).cloned() else { continue };
        let Some(curve) = body.curves3.get(edge.curve).cloned() else { continue };
        let (lo, hi) = edge.range;
        params.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        params.dedup_by(|a, b| (*a - *b).abs() < 1e-9 * (hi - lo).abs().max(1.0));
        let mut bounds = vec![lo];
        bounds.extend(params);
        bounds.push(hi);
        let tol_v = Tol::new(tol.min(Tol::DEFAULT.value()));
        let mut vertices = vec![edge.v0];
        for &t in &bounds[1..bounds.len() - 1] {
            vertices.push(welded_imprint_vertex(body, weld, curve.eval(t), tol_v, tol, rec));
        }
        vertices.push(edge.v1);
        let subs: Vec<(EdgeId, f64, f64)> = bounds
            .windows(2)
            .zip(vertices.windows(2))
            .map(|(w, v)| (make_edge(body, edge.curve, (w[0], w[1]), v[0], v[1], edge.tol, rec), (w[0] - lo) / (hi - lo), (w[1] - lo) / (hi - lo)))
            .collect();
        for pending in [&mut *pending_a, &mut *pending_b] {
            for pieces in pending.values_mut() {
                let mut replaced = Vec::with_capacity(pieces.len() + subs.len());
                for piece in pieces.iter() {
                    if piece.edge_id != edge_id || piece.cut_only {
                        replaced.push(*piece);
                        continue;
                    }
                    let span = piece.prange.1 - piece.prange.0;
                    for &(sub, f0, f1) in &subs {
                        replaced.push(Pending { edge_id: sub, pcurve_id: piece.pcurve_id, prange: (piece.prange.0 + span * f0, piece.prange.0 + span * f1), cut_only: false });
                    }
                }
                *pieces = replaced;
            }
        }
    }
}

/// ✂️ The parameter pairs `(t, s)` at which `a` over `ra` crosses `b` over `rb` transversally: the sampled gap between the two curves is scanned for dips, and each dip is refined to the point where `b`'s closest point to `a(t)` closes the gap. Curves that run together over many samples (one carrier) yield nothing.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn crossings(a: &semio_framework_3d_brep_curve::Curve3, ra: (f64, f64), b: &semio_framework_3d_brep_curve::Curve3, rb: (f64, f64), tol: f64) -> Vec<(f64, f64)> {
    const N: usize = 96;
    let at = |i: usize| ra.0 + (ra.1 - ra.0) * i as f64 / N as f64;
    let gap = |t: f64| closest_parameter(b, rb, a.eval(t), tol).distance;
    let gaps: Vec<f64> = (0..=N).map(|i| gap(at(i))).collect();
    let extent = (0..=N).step_by(8).map(|i| a.eval(at(i)).distance(a.eval(ra.0))).fold(0.0f64, f64::max).max(1e-9);
    if gaps.iter().filter(|&&g| g <= tol * 10.0).count() > 3 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for i in 1..N {
        if !(gaps[i] <= gaps[i - 1] && gaps[i] < gaps[i + 1]) || gaps[i] > extent * 0.2 {
            continue;
        }
        let (mut lo, mut hi) = (at(i - 1), at(i + 1));
        for _ in 0..60 {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if gap(m1) < gap(m2) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let t = 0.5 * (lo + hi);
        let hit = closest_parameter(b, rb, a.eval(t), tol);
        if hit.distance <= tol * 10.0 {
            out.push((t, hit.t));
        }
    }
    out
}
