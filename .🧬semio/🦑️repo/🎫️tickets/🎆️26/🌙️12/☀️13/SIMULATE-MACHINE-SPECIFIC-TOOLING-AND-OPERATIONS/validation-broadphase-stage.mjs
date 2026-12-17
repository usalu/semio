import { readFile, writeFile } from "node:fs/promises";
const path = "\u{1f9f0}\uFE0Fframework/\u{1f528}\uFE0Fmodules/\u{1f9ca}\uFE0F3d/\u{1f4d0}\uFE0Fbrep/\u{1f4a1}\uFE0Fqueries/\u2705validation/\u{1f980}\uFE0F.rs";
let source = await readFile(path, "utf8");
const start = source.indexOf("fn check_self_intersection_probe(body: &Body, issues: &mut impl ValidationIssueSink) {");
const end = source.indexOf("\n}\n\n// #endregion \u{1f516}\uFE0FGeometry", start) + 2;
if (start < 0 || end < start || source.includes("fn overlap_candidates(")) throw Error("validation broad-phase anchors changed");
const original = source.slice(start,end);
const replacement = `fn overlap_candidates(tree: &semio_framework_3d_brep_queries::bounding_volume::spatial::Bvh<usize>, bounds: &[Option<Aabb>], fallback: &[usize], i: usize) -> Vec<usize> {
    if fallback.contains(&i) { return (i+1..bounds.len()).collect(); }
    let Some(bounds) = &bounds[i] else { return Vec::new(); };
    let mut candidates: Vec<usize> = tree.query_aabb_overlap(bounds).into_iter().copied().chain(fallback.iter().copied()).filter(|&j|j>i).collect();
    candidates.sort_unstable();
    candidates.dedup();
    candidates
}

fn usable_aabb(bounds: &Aabb) -> bool {
    (0..3).all(|axis| bounds.min[axis].is_finite() && bounds.max[axis].is_finite() && bounds.min[axis] <= bounds.max[axis])
}

fn check_self_intersection_probe(body: &Body, issues: &mut impl ValidationIssueSink) {
    use semio_framework_3d_brep_queries::bounding_volume::spatial::Bvh;
    const PROBE_TOL: f64 = 1e-6;
    for (solid_id, _) in body.solids.iter() {
        let faces = body.solid_faces(solid_id);
        let aabbs: Vec<Option<Aabb>> = faces.iter().map(|&face| face_aabb(body, face).ok()).collect();
        let samples: Vec<Option<Vec<Pnt3>>> = faces.iter().map(|&face| mass_properties::face_sample_points(body, face).ok()).collect();
        let triangles: Vec<_> = faces.iter().map(|&face| triangular_intersection::triangle(body,face)).collect();
        let mut fallback = Vec::new();
        let mut bounds = Vec::with_capacity(faces.len());
        for (i,(legacy,triangle)) in aabbs.iter().zip(&triangles).enumerate() {
            if legacy.as_ref().is_some_and(|a|!usable_aabb(a)) { fallback.push(i); bounds.push(None); continue; }
            let exact = match triangle {
                Some(points) if points.iter().flat_map(|p|p.to_array()).all(f64::is_finite) => {
                    let points=points.map(|p|p.to_array());
                    Some(Aabb { min:std::array::from_fn(|axis|points[0][axis].min(points[1][axis]).min(points[2][axis])), max:std::array::from_fn(|axis|points[0][axis].max(points[1][axis]).max(points[2][axis])) })
                }
                Some(_) => { fallback.push(i); bounds.push(None); continue; }
                None => None,
            };
            bounds.push(match (legacy,exact) {
                (Some(a),Some(b)) => Some(Aabb {min:std::array::from_fn(|axis|a.min[axis].min(b.min[axis])),max:std::array::from_fn(|axis|a.max[axis].max(b.max[axis]))}),
                (Some(a),None) => Some(a.clone()),
                (None,Some(b)) => Some(b),
                (None,None) => None,
            });
        }
        let tree=Bvh::build(bounds.iter().enumerate().filter_map(|(i,b)|b.clone().map(|a|(a,i))).collect());
        for i in 0..faces.len() {
            for j in overlap_candidates(&tree,&bounds,&fallback,i) {
                let (fa, fb) = (faces[i], faces[j]);
                if let Some((a,b))=triangles[i].zip(triangles[j]){
                    if triangular_intersection::triangles_intersect(a,b){
                        issues.push_issue(ValidationIssue {
                            entity:format!("face-{}-face-{}",fa.raw_index(),fb.raw_index()),
                            code:"face-self-intersection",
                            message:"planar triangular faces intersect through their interiors".into(),
                        });
                    }
                    continue;
                }
                let (Some(aabb_a), Some(aabb_b)) = (&aabbs[i], &aabbs[j]) else { continue };
                if !aabb_overlaps(aabb_a, aabb_b) || faces_share_edge(body, fa, fb) { continue; }
                let (Some(pa), Some(pb)) = (&samples[i], &samples[j]) else { continue };
                let shared = shared_vertex_positions(body, fa, fb);
                let on_shared_vertex = |point: &Pnt3| shared.iter().any(|vertex| vertex.distance(*point) < PROBE_TOL);
                let mut best = f64::INFINITY;
                for p in pa.iter().filter(|p| !on_shared_vertex(p)) {
                    for q in pb.iter().filter(|q| !on_shared_vertex(q)) { best = best.min(p.distance(*q)); }
                }
                if best < PROBE_TOL {
                    issues.push_issue(ValidationIssue {
                        entity: format!("face-{}-face-{}", fa.raw_index(), fb.raw_index()),
                        code: "warning-possible-self-intersection",
                        message: format!("non-adjacent faces {fa} and {fb} come within {best} of each other away from any shared edge"),
                    });
                }
            }
        }
    }
}
`;
source = source.slice(0,start) + replacement + "\n#[cfg(test)]\n" + original.replace("fn check_self_intersection_probe(","fn check_self_intersection_probe_brute(") + source.slice(end);
const marker = "#[path=\"\u2716\uFE0Ftriangular-intersection/\u{1f980}\uFE0F.rs\"]";
if (!source.includes(marker)) throw Error("test mount anchor changed");
source = source.replace(marker, "#[cfg(test)]\n#[path = \"\u{1f9ea}\uFE0Ftests/\u{1f333}\uFE0Fbroadphase/\u{1f980}\uFE0F.rs\"]\nmod broadphase_tests;\n\n" + marker);
const {spawnSync} = await import("node:child_process");
const rustfmt = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
const tests = await readFile("🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✅validation/🧪️tests/🌳️broadphase/🦀️.rs", "utf8");
for (const [label, text] of [["validator", source], ["tests", tests]]) {
  const parsed = spawnSync(rustfmt, ["--edition", "2021", "--emit", "stdout", "--config", "skip_children=true"], {input:text, encoding:"utf8", maxBuffer:16*1024*1024});
  if (parsed.status !== 0) throw Error(label + " rustfmt parse failed: " + parsed.stderr);
}
await writeFile(path,source);
