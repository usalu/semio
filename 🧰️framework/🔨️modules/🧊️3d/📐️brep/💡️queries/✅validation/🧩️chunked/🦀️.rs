//! 🧩️ The unfunded path's shell, winding and self-intersection checks, one shell, face or face pair per unit, and the stepped release of the job.

use super::*;

/// 🧷️ Where the chunked checks stand: the arena slot, and the faces, bounds, samples and pair of the solid being probed.
#[derive(Default)]
pub(super) struct ChunkCursor {
    slot: usize,
    faces: Vec<FaceId>,
    bounds: Vec<Option<[[f64; 3]; 2]>>,
    samples: Vec<Option<Vec<Pnt3>>>,
    left: usize,
    right: usize,
}
semio_framework_value::artifact_retire_struct!(ChunkCursor {slot,faces,bounds,samples,left,right});

/// 🐚️ Every edge of one shell must be used by exactly two coedges of opposite sense; findings follow ascending edge ids.
fn check_shell(body: &Body, shell: u32, faces: &[FaceId], issues: &mut impl ValidationIssueSink) {
    let mut edge_uses: std::collections::BTreeMap<EdgeId, Vec<bool>> = std::collections::BTreeMap::new();
    for &face in faces {
        let flipped = body.faces.get(face).is_some_and(|f| f.flipped);
        for coedge_id in body.face_coedges(face) {
            if let Some(co) = body.coedges.get(coedge_id) {
                edge_uses.entry(co.edge).or_default().push(co.forward != flipped);
            }
        }
    }
    for (edge_id, uses) in edge_uses {
        if is_point_edge(body, edge_id) {
            continue;
        }
        if uses.len() != 2 {
            issues.push_issue(ValidationIssue {
                entity: format!("shell-{shell}-edge-{}", edge_id.raw_index()),
                code: "shell-not-closed",
                message: format!("edge is used {} time(s) within this shell (a closed shell needs exactly 2)", uses.len()),
            });
            continue;
        }
        if uses[0] == uses[1] {
            issues.push_issue(ValidationIssue {
                entity: format!("shell-{shell}-edge-{}", edge_id.raw_index()),
                code: "orientation-inconsistent",
                message: "both faces sharing this edge traverse it in the same direction — adjacent face orientations disagree".to_string(),
            });
        }
    }
}

/// 🔄️ One face's outer loop must be counter-clockwise in its own `(u, v)` and every hole loop clockwise, independently of `flipped`, which only decides the normal.
fn check_face_winding(body: &Body, face_id: FaceId, issues: &mut impl ValidationIssueSink) {
    const PROBE_TOL: f64 = 1e-3;
    let Some(face) = body.faces.get(face_id) else { return };
    let Some(surface) = body.surfaces.get(face.surface) else { return };
    if let Some(outer) = face.outer {
        if let Ok(area) = mass_properties::loop_uv_signed_area(body, outer, surface, PROBE_TOL) {
            if area < 0.0 {
                issues.push_issue(ValidationIssue { entity: format!("face-{}", face_id.raw_index()), code: "outer-loop-winding-inverted", message: format!("outer loop's (u, v) signed area is negative ({area}) — the loop is clockwise in its own surface, so the face trims to the COMPLEMENT of its region") });
            }
        }
    }
    for &inner in &face.inners {
        if let Ok(area) = mass_properties::loop_uv_signed_area(body, inner, surface, PROBE_TOL) {
            if area > 0.0 {
                issues.push_issue(ValidationIssue { entity: format!("face-{}-loop-{}", face_id.raw_index(), inner.raw_index()), code: "hole-loop-winding-inverted", message: format!("hole loop's (u, v) signed area is positive ({area}) — a hole must run counter to its outer loop") });
            }
        }
    }
}

/// 🪞️ Probes one pair of faces of a solid: an exact test for planar triangles, otherwise the closest pair of boundary and interior samples of overlapping, non-adjacent faces, shared vertices exempt.
fn check_face_pair(body: &Body, (fa, aabb_a, pa): (FaceId, Option<[[f64; 3]; 2]>, Option<&[Pnt3]>), (fb, aabb_b, pb): (FaceId, Option<[[f64; 3]; 2]>, Option<&[Pnt3]>), issues: &mut impl ValidationIssueSink) {
    const PROBE_TOL: f64 = 1e-6;
    if let Some((a,b))=triangular_intersection::triangle(body,fa).zip(triangular_intersection::triangle(body,fb)){
        if triangular_intersection::triangles_intersect(a,b){
            issues.push_issue(ValidationIssue {
                entity:format!("face-{}-face-{}",fa.raw_index(),fb.raw_index()),
                code:"face-self-intersection",
                message:"planar triangular faces intersect through their interiors".into(),
            });
        }
        return;
    }
    let (Some(aabb_a), Some(aabb_b)) = (aabb_a.map(|[min, max]| Aabb { min, max }), aabb_b.map(|[min, max]| Aabb { min, max })) else { return };
    if !aabb_overlaps(&aabb_a, &aabb_b) || faces_share_edge(body, fa, fb) {
        return;
    }
    let (Some(pa), Some(pb)) = (pa, pb) else { return };
    let shared = shared_vertex_positions(body, fa, fb);
    let on_shared_vertex = |point: &Pnt3| shared.iter().any(|vertex| vertex.distance(*point) < PROBE_TOL);
    let mut best = f64::INFINITY;
    for p in pa.iter().filter(|p| !on_shared_vertex(p)) {
        for q in pb.iter().filter(|q| !on_shared_vertex(q)) {
            best = best.min(p.distance(*q));
        }
    }
    if best < PROBE_TOL {
        issues.push_issue(ValidationIssue {
            entity: format!("face-{}-face-{}", fa.raw_index(), fb.raw_index()),
            code: "warning-possible-self-intersection",
            message: format!("non-adjacent faces {fa} and {fb} come within {best} of each other away from any shared edge"),
        });
    }
}

impl BodyValidationJob {
    pub(super) fn check_next_shell(&mut self, body: &Body, scope: Option<&ReachSet>) {
        if self.chunk.slot >= scoped_count!(body,scope,shells) {
            self.chunk.slot = 0;
            self.phase = BodyValidationPhase::FaceLoopWinding;
            return;
        }
        if let Some((id, shell)) = scoped_slot!(body,scope,shells,self.chunk.slot) {
            check_shell(body, id.raw_index(), &shell.faces, &mut self.issues);
        }
        self.chunk.slot += 1;
    }

    pub(super) fn check_next_winding(&mut self, body: &Body, scope: Option<&ReachSet>) {
        if self.chunk.slot >= scoped_count!(body,scope,faces) {
            self.chunk.slot = 0;
            self.phase = BodyValidationPhase::SolidOrientation;
            return;
        }
        if let Some((id, _)) = scoped_slot!(body,scope,faces,self.chunk.slot) {
            check_face_winding(body, id, &mut self.issues);
        }
        self.chunk.slot += 1;
    }

    /// 🪞️ One unit of the probe: admit a solid's faces, bound and sample one face, probe one pair, or release the solid.
    pub(super) fn probe_next_face_pair(&mut self, body: &Body, scope: Option<&ReachSet>) {
        let cursor = &mut self.chunk;
        if cursor.faces.is_empty() {
            if cursor.slot >= scoped_count!(body,scope,solids) {
                self.phase = BodyValidationPhase::Complete;
                return;
            }
            if let Some((id, _)) = scoped_slot!(body,scope,solids,cursor.slot) {
                cursor.faces = body.solid_faces(id);
            }
            if cursor.faces.is_empty() {
                cursor.slot += 1;
            } else {
                cursor.left = 0;
                cursor.right = 1;
            }
        } else if let Some(&face) = cursor.faces.get(cursor.samples.len()) {
            cursor.bounds.push(face_aabb(body, face).ok().map(|bounds| [bounds.min, bounds.max]));
            cursor.samples.push(mass_properties::face_sample_points(body, face).ok());
        } else if cursor.right < cursor.faces.len() {
            let (i, j) = (cursor.left, cursor.right);
            check_face_pair(body, (cursor.faces[i], cursor.bounds[i], cursor.samples[i].as_deref()), (cursor.faces[j], cursor.bounds[j], cursor.samples[j].as_deref()), &mut self.issues);
            cursor.right += 1;
            if cursor.right == cursor.faces.len() {
                cursor.left += 1;
                cursor.right = cursor.left + 1;
            }
        } else {
            cursor.faces = Vec::new();
            cursor.bounds = Vec::new();
            cursor.samples = Vec::new();
            cursor.slot += 1;
        }
    }

    /// 🧹️ Ends the job and releases one owned buffer per call; `true` once nothing is held. A closed job performs no work and passes nothing.
    pub fn close(&mut self) -> bool {
        self.closed = true;
        self.phase = BodyValidationPhase::Complete;
        if !self.issues.close() || self.shells.pop().is_some() || self.chunk.samples.pop().is_some() || self.loop_output.take().is_some() {
            return false;
        }
        macro_rules! release {
            ($($buffer:expr),+) => {$(
                if $buffer.capacity() != 0 {
                    $buffer = Vec::new();
                    return false;
                }
            )+};
        }
        release!(self.shells, self.chunk.samples, self.chunk.faces, self.chunk.bounds, self.edges, self.faces, self.ring, self.valence_counts, self.same_samples, self.same_midpoints, self.closure.uses, self.winding.face_areas);
        true
    }
}
