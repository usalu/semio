//! 🧩️ The chunked checks report what the former whole-body checks reported, on a large body, under any budget, and release it step by step.

use super::*;
use semio_framework_3d_brep_construction::{euler::{add_shell, add_solid}, primitives::make_box};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;

const CODES: [&str; 6] = ["shell-not-closed", "orientation-inconsistent", "outer-loop-winding-inverted", "hole-loop-winding-inverted", "face-self-intersection", "warning-possible-self-intersection"];

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧩️chunked/🔣️.json")).unwrap()
}

/// 🧱️ Many boxes, one of them open, one with a flipped face, and one solid whose shell holds two coincident boxes.
fn large_body(law: &serde_json::Value) -> Body {
    let mut body = Body::new();
    let mut rec = OpRecorder::new();
    let count = |key: &str| law[key].as_u64().unwrap() as usize;
    let solids: Vec<_> = (0..count("boxes")).map(|_| make_box(&mut body, 1.0, 1.0, 1.0, &mut rec).unwrap()).collect();
    let open = body.solids.get(solids[count("openSolid")]).unwrap().outer;
    body.shells.get_mut(open).unwrap().faces.pop();
    let flipped = body.solid_faces(solids[count("flippedSolid")])[0];
    let face = body.faces.get_mut(flipped).unwrap();
    face.flipped = !face.flipped;
    let mut doubled = body.solid_faces(solids[0]);
    doubled.extend(body.solid_faces(solids[1]));
    let shell = add_shell(&mut body, doubled, &mut rec);
    add_solid(&mut body, shell, vec![], &mut rec);
    body
}

/// 🏛️ The former whole-body passes, kept as the reference.
fn whole_body_reference(body: &Body) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    for (shell_id, shell) in body.shells.iter() {
        let mut edge_uses: std::collections::HashMap<EdgeId, Vec<bool>> = std::collections::HashMap::new();
        for &face in &shell.faces {
            let flipped = body.faces.get(face).is_some_and(|f| f.flipped);
            for coedge_id in body.face_coedges(face) {
                if let Some(co) = body.coedges.get(coedge_id) {
                    edge_uses.entry(co.edge).or_default().push(co.forward != flipped);
                }
            }
        }
        let mut edge_uses: Vec<_> = edge_uses.into_iter().collect();
        edge_uses.sort_by_key(|(edge, _)| *edge);
        for (edge_id, uses) in edge_uses {
            if is_point_edge(body, edge_id) {
                continue;
            }
            let entity = format!("shell-{}-edge-{}", shell_id.raw_index(), edge_id.raw_index());
            if uses.len() != 2 {
                issues.push(ValidationIssue { entity, code: "shell-not-closed", message: format!("edge is used {} time(s) within this shell (a closed shell needs exactly 2)", uses.len()) });
            } else if uses[0] == uses[1] {
                issues.push(ValidationIssue { entity, code: "orientation-inconsistent", message: "both faces sharing this edge traverse it in the same direction — adjacent face orientations disagree".to_string() });
            }
        }
    }
    for (face_id, face) in body.faces.iter() {
        let Some(surface) = body.surfaces.get(face.surface) else { continue };
        if let Some(outer) = face.outer {
            if let Ok(area) = mass_properties::loop_uv_signed_area(body, outer, surface, 1e-3) {
                if area < 0.0 {
                    issues.push(ValidationIssue { entity: format!("face-{}", face_id.raw_index()), code: "outer-loop-winding-inverted", message: format!("outer loop's (u, v) signed area is negative ({area}) — the loop is clockwise in its own surface, so the face trims to the COMPLEMENT of its region") });
                }
            }
        }
        for &inner in &face.inners {
            if let Ok(area) = mass_properties::loop_uv_signed_area(body, inner, surface, 1e-3) {
                if area > 0.0 {
                    issues.push(ValidationIssue { entity: format!("face-{}-loop-{}", face_id.raw_index(), inner.raw_index()), code: "hole-loop-winding-inverted", message: format!("hole loop's (u, v) signed area is positive ({area}) — a hole must run counter to its outer loop") });
                }
            }
        }
    }
    for (solid_id, _) in body.solids.iter() {
        let faces = body.solid_faces(solid_id);
        for i in 0..faces.len() {
            for j in (i + 1)..faces.len() {
                let (fa, fb) = (faces[i], faces[j]);
                let entity = format!("face-{}-face-{}", fa.raw_index(), fb.raw_index());
                if let Some((a, b)) = triangular_intersection::triangle(body, fa).zip(triangular_intersection::triangle(body, fb)) {
                    if triangular_intersection::triangles_intersect(a, b) {
                        issues.push(ValidationIssue { entity, code: "face-self-intersection", message: "planar triangular faces intersect through their interiors".into() });
                    }
                    continue;
                }
                let (Ok(aabb_a), Ok(aabb_b)) = (face_aabb(body, fa), face_aabb(body, fb)) else { continue };
                if !aabb_overlaps(&aabb_a, &aabb_b) || faces_share_edge(body, fa, fb) {
                    continue;
                }
                let (Ok(pa), Ok(pb)) = (mass_properties::face_sample_points(body, fa), mass_properties::face_sample_points(body, fb)) else { continue };
                let shared = shared_vertex_positions(body, fa, fb);
                let on_shared_vertex = |point: &Pnt3| shared.iter().any(|vertex| vertex.distance(*point) < 1e-6);
                let mut best = f64::INFINITY;
                for p in pa.iter().filter(|p| !on_shared_vertex(p)) {
                    for q in pb.iter().filter(|q| !on_shared_vertex(q)) {
                        best = best.min(p.distance(*q));
                    }
                }
                if best < 1e-6 {
                    issues.push(ValidationIssue { entity, code: "warning-possible-self-intersection", message: format!("non-adjacent faces {fa} and {fb} come within {best} of each other away from any shared edge") });
                }
            }
        }
    }
    issues
}

#[test]
fn chunked_checks_report_what_the_whole_body_passes_reported_one_entity_per_unit() {
    let law = fixture();
    let body = large_body(&law);
    let mut job = BodyValidationJob::new(&body);
    let mut units = std::collections::HashMap::new();
    while !job.is_complete() {
        let before = job.progress();
        let after = job.step(&body, 1);
        assert_eq!(after.units_done, before.units_done + 1);
        assert!(after.units_done <= after.units_total);
        *units.entry(before.phase.tag()).or_insert(0usize) += 1;
    }
    let expected = &law["expected"];
    let number = |key: &str| expected[key].as_u64().unwrap() as usize;
    assert_eq!(units["shellClosure"], number("shells") + 1);
    assert_eq!(units["faceLoopWinding"], number("faces") + 1);
    let probe: usize = expected["solidFaceCounts"].as_object().unwrap().iter().map(|(faces, solids)| {
        let faces: usize = faces.parse().unwrap();
        solids.as_u64().unwrap() as usize * (faces + faces * (faces - 1) / 2 + 2)
    }).sum();
    assert_eq!(units["selfIntersection"], probe);
    let issues = job.into_issues();
    let chunked: Vec<_> = issues.iter().filter(|issue| CODES.contains(&issue.code)).cloned().collect();
    assert_eq!(chunked, whole_body_reference(&body));
    let count = |code: &str| issues.iter().filter(|issue| issue.code == code).count();
    assert_eq!(count("shell-not-closed"), number("shellNotClosed"));
    assert_eq!(count("orientation-inconsistent"), number("orientationInconsistent"));
    assert!(count("warning-possible-self-intersection") >= number("coincidentFacePairs"));
    assert_eq!(issues, validate_body(&body));
}

#[test]
fn a_cancelled_job_closes_in_steps_and_does_no_further_work() {
    let law = fixture();
    let body = large_body(&law);
    let mut total = BodyValidationJob::new(&body);
    total.step(&body, usize::MAX);
    let total = total.progress().units_done;
    for part in [total / 4, total / 2, total - 2] {
        let mut job = BodyValidationJob::new(&body);
        job.step(&body, part);
        assert!(!job.is_complete());
        let mut calls = 0;
        while !job.close() {
            calls += 1;
            assert!(calls <= total, "close does not end");
        }
        assert!(calls > 1, "one call released every buffer");
        assert!(job.close());
        assert_eq!(job.issue_count(), 0);
        assert!(!job.passed());
        let closed = job.progress();
        assert_eq!(job.step(&body, usize::MAX), closed);
    }
}
