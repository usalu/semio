use semio_framework_3d::mesh::*;
use std::collections::{BTreeMap,HashMap,HashSet};
use semio_framework_value::{ToValue,FromValue};

/// 🏁️ Drives a surface job to its output through public steps; the kernel's own cold driver is private.
trait FinishDrained{fn finish_drained(self)->MeshResult<HalfedgeMesh>;}
impl FinishDrained for MeshSurfaceJob{fn finish_drained(mut self)->MeshResult<HalfedgeMesh>{
    loop{match self.step(1024)?{MeshModelingStep::Working(_)=>{},MeshModelingStep::Done(mesh)=>return Ok(mesh),MeshModelingStep::Cancelled(_)=>return Err(MeshKernelError::InvalidInput("operation cancelled".into()))}}
}}

fn drain(mut job: MeshSurfaceJob, budget: usize) -> (HalfedgeMesh, Vec<usize>) {
    let mut done = Vec::new();
    loop {
        match job.step(budget).unwrap() {
            MeshModelingStep::Working(progress) => {
                assert!(progress.units_done <= progress.units_total);
                done.push(progress.units_done);
            }
            MeshModelingStep::Done(mesh) => return (mesh, done),
            MeshModelingStep::Cancelled(_) => panic!("cancelled"),
        }
    }
}

fn grid(cells: usize, size: f32) -> HalfedgeMesh {
    let side = cells + 1;
    let positions: Vec<[f32; 3]> = (0..side * side).map(|index| [(index % side) as f32 * size, (index / side) as f32 * size, 0.0]).collect();
    let faces: Vec<Vec<u32>> = (0..cells * cells)
        .map(|index| {
            let (column, row) = (index % cells, index / cells);
            let origin = (row * side + column) as u32;
            vec![origin, origin + 1, origin + side as u32 + 1, origin + side as u32]
        })
        .collect();
    HalfedgeMesh::from_faces(&positions, &faces).unwrap()
}

fn corner_uvs(mesh: &HalfedgeMesh) -> Vec<Vec<(u32, [f32; 2])>> {
    (0..mesh.face_count())
        .map(|face| mesh.face_halfedge_ids(FaceId(face as u32)).unwrap().into_iter().map(|halfedge| (mesh.halfedges[halfedge as usize].vertex, mesh.corner_uv(EdgeId(halfedge)).unwrap())).collect())
        .collect()
}

#[test]
fn shading_job_marks_faces_and_rebuilds_vertex_normals_in_bounded_units() {
    let icosahedron = HalfedgeMesh::ico_sphere_prim(1.0, 0).unwrap();
    let all: Vec<FaceId> = (0..icosahedron.face_count() as u32).map(FaceId).collect();
    let (smooth, progress) = drain(icosahedron.set_shading_job(&all, true).unwrap(), 1);
    assert!(progress.windows(2).all(|pair| pair[0] < pair[1]));
    for vertex in 0..smooth.vertex_count() {
        let position = smooth.vertex_position(VertexId(vertex as u32)).unwrap().normalize();
        assert!(smooth.vertex_normal(VertexId(vertex as u32)).unwrap().dot(position) > 0.9999);
    }
    let (flat, _) = drain(smooth.set_shading_job(&all, false).unwrap(), 1024);
    for face in 0..flat.face_count() {
        let normal = flat.face_normal(FaceId(face as u32)).unwrap();
        let first = flat.face_vertex_ids(FaceId(face as u32)).unwrap()[0];
        let owner = (0..flat.face_count()).find(|candidate| flat.face_vertex_ids(FaceId(*candidate as u32)).unwrap().contains(&first)).unwrap();
        let expected = flat.face_normal(FaceId(owner as u32)).unwrap();
        assert!(flat.vertex_normal(first).unwrap().dot(expected) > 0.9999);
        assert!(normal.length() > 0.99);
    }
    assert!(matches!(icosahedron.set_shading_job(&[], true), Err(MeshKernelError::EmptySelection)));
    assert_eq!(icosahedron.set_shading_job(&[FaceId(9999)], true).unwrap().finish_drained().unwrap_err(), MeshKernelError::InvalidHandle);
}

#[test]
fn normals_job_equals_the_synchronous_rebuild() {
    let mut mesh = HalfedgeMesh::ico_sphere_prim(2.0, 2).unwrap();
    mesh.set_shading(&[FaceId(0), FaceId(3), FaceId(7)], true).unwrap();
    let (job, _) = drain(mesh.recompute_normals_job().unwrap(), 3);
    let mut sync = mesh.clone();
    sync.recompute_normals().unwrap();
    for vertex in 0..mesh.vertex_count() {
        assert_eq!(job.vertex_normal(VertexId(vertex as u32)).unwrap(), sync.vertex_normal(VertexId(vertex as u32)).unwrap());
    }
}

#[test]
fn seam_job_marks_an_edge_and_its_twin_as_one_seam() {
    let mesh = HalfedgeMesh::box_prim(1.0, 1.0, 1.0).unwrap();
    let twin = mesh.halfedges[0].twin.unwrap();
    let (marked, _) = drain(mesh.set_uv_seams_job(&[EdgeId(twin)], true).unwrap(), 1);
    assert!(marked.is_uv_seam(EdgeId(0)) && marked.is_uv_seam(EdgeId(twin)));
    let (cleared, _) = drain(marked.set_uv_seams_job(&[EdgeId(0)], false).unwrap(), 5);
    assert!(!cleared.is_uv_seam(EdgeId(0)) && !cleared.is_uv_seam(EdgeId(twin)));
    assert!(matches!(mesh.set_uv_seams_job(&[], true), Err(MeshKernelError::EmptySelection)));
    assert_eq!(mesh.set_uv_seams_job(&[EdgeId(10_000)], true).unwrap().finish_drained().unwrap_err(), MeshKernelError::InvalidHandle);
}

#[test]
fn unwrapping_a_flat_grid_is_a_similarity_of_the_surface() {
    let mesh = grid(3, 2.0);
    let (unwrapped, _) = drain(mesh.unwrap_uv_job().unwrap(), 7);
    let mut uv = BTreeMap::new();
    for face in corner_uvs(&unwrapped) {
        for (vertex, coordinate) in face {
            assert_eq!(*uv.entry(vertex).or_insert(coordinate), coordinate);
        }
    }
    assert_eq!(uv.len(), 16);
    let mut ratios = Vec::new();
    for a in 0..16u32 {
        for b in a + 1..16 {
            let world = mesh.vertex_position(VertexId(a)).unwrap().sub(mesh.vertex_position(VertexId(b)).unwrap()).length();
            let texture = ((uv[&a][0] - uv[&b][0]).powi(2) + (uv[&a][1] - uv[&b][1]).powi(2)).sqrt();
            ratios.push(texture / world);
        }
    }
    let mean = ratios.iter().sum::<f32>() / ratios.len() as f32;
    assert!(ratios.iter().all(|ratio| (ratio - mean).abs() < 2e-3 * mean), "{ratios:?}");
    let high = uv.values().fold([0.0f32; 2], |high, uv| [high[0].max(uv[0]), high[1].max(uv[1])]);
    assert!((high[0].max(high[1]) - 1.0).abs() < 1e-5);
    assert!(uv.values().all(|uv| uv[0] >= 0.0 && uv[1] >= 0.0));
}

#[test]
fn unwrapping_a_box_cut_along_every_edge_packs_six_equal_disjoint_squares() {
    let mut mesh = HalfedgeMesh::box_prim(1.0, 2.0, 3.0).unwrap();
    let all: Vec<EdgeId> = (0..mesh.halfedge_count() as u32).map(EdgeId).collect();
    mesh.mark_uv_seam(&all, true);
    let (unwrapped, _) = drain(mesh.unwrap_uv_job().unwrap(), 11);
    let faces = corner_uvs(&unwrapped);
    let boxes: Vec<([f32; 2], [f32; 2])> = faces
        .iter()
        .map(|face| face.iter().fold(([f32::MAX; 2], [f32::MIN; 2]), |(low, high), (_, uv)| ([low[0].min(uv[0]), low[1].min(uv[1])], [high[0].max(uv[0]), high[1].max(uv[1])])))
        .collect();
    let mut ratios = Vec::new();
    for (face, (low, high)) in boxes.iter().enumerate() {
        assert!(high[0] > low[0] && high[1] > low[1] && high[0] <= 1.0 + 1e-6 && high[1] <= 1.0 + 1e-6);
        let world: Vec<Vec3> = unwrapped.face_vertex_ids(FaceId(face as u32)).unwrap().iter().map(|vertex| unwrapped.vertex_position(*vertex).unwrap()).collect();
        for corner in 0..4 {
            let next = (corner + 1) % 4;
            let texture = ((faces[face][corner].1[0] - faces[face][next].1[0]).powi(2) + (faces[face][corner].1[1] - faces[face][next].1[1]).powi(2)).sqrt();
            ratios.push(texture / world[corner].sub(world[next]).length());
        }
    }
    let mean = ratios.iter().sum::<f32>() / ratios.len() as f32;
    assert!(ratios.iter().all(|ratio| (ratio - mean).abs() < 2e-3 * mean), "{ratios:?}");
    for a in 0..boxes.len() {
        for b in a + 1..boxes.len() {
            let apart = boxes[a].1[0] <= boxes[b].0[0] || boxes[b].1[0] <= boxes[a].0[0] || boxes[a].1[1] <= boxes[b].0[1] || boxes[b].1[1] <= boxes[a].0[1];
            assert!(apart, "faces {a} and {b} overlap in texture space");
        }
    }
}

#[test]
fn unwrapping_is_deterministic_and_independent_of_the_step_budget() {
    let mut mesh = HalfedgeMesh::cylinder_prim(1.0, 2.0, 12).unwrap();
    mesh.mark_uv_seam(&[EdgeId(0)], true);
    let bits = |mesh: &HalfedgeMesh| corner_uvs(mesh).into_iter().flatten().flat_map(|(_, uv)| [uv[0].to_bits(), uv[1].to_bits()]).collect::<Vec<_>>();
    let (small, progress) = drain(mesh.unwrap_uv_job().unwrap(), 1);
    let (large, _) = drain(mesh.unwrap_uv_job().unwrap(), 1_000_000);
    let (again, _) = drain(mesh.unwrap_uv_job().unwrap(), 5);
    assert_eq!(bits(&small), bits(&large));
    assert_eq!(bits(&small), bits(&again));
    assert!(progress.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(bits(&small).iter().all(|bits| f32::from_bits(*bits).is_finite()));
}

#[test]
fn unwrapping_a_closed_mesh_without_seams_stays_finite_and_bounded() {
    let (sphere, _) = drain(HalfedgeMesh::ico_sphere_prim(1.0, 2).unwrap().unwrap_uv_job().unwrap(), 64);
    for (_, uv) in corner_uvs(&sphere).into_iter().flatten() {
        assert!(uv[0].is_finite() && uv[1].is_finite() && (0.0..=1.0).contains(&uv[0]) && (0.0..=1.0).contains(&uv[1]));
    }
}

#[test]
fn a_cancelled_job_retires_and_a_finished_job_cannot_run_again() {
    let mut job = HalfedgeMesh::box_prim(1.0, 1.0, 1.0).unwrap().unwrap_uv_job().unwrap();
    assert!(matches!(job.step(1).unwrap(), MeshModelingStep::Working(_)));
    job.cancel();
    assert!(matches!(job.step(1).unwrap(), MeshModelingStep::Cancelled(_)));
    assert!(job.step(1).is_err());
}

#[test]
fn unwrapping_replaces_only_the_active_named_uv_channel() {
    use semio_framework_value::DslValue;
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🛠️modeling/🗺️authored-unwrap.json")).unwrap();
    let positions:Vec<[f32;3]>=serde_json::from_value(fixture["positions"].clone()).unwrap();
    let faces:Vec<Vec<u32>>=serde_json::from_value(fixture["faces"].clone()).unwrap();
    let [a,b]:[u32;2]=serde_json::from_value(fixture["seam"].clone()).unwrap();
    let normal:[f32;3]=serde_json::from_value(fixture["normal"].clone()).unwrap();
    let mut mesh=HalfedgeMesh::from_faces(&positions,&faces).unwrap();
    for point in &mut mesh.vertices {point.normal=Some(normal);}
    mesh.faces[0].smooth=true;
    let seam=(0..mesh.halfedge_count()).map(|id|EdgeId(id as u32))
        .find(|&id|mesh.edge_endpoints(id).unwrap()==(VertexId(a),VertexId(b))).unwrap();
    mesh.mark_uv_seam(&[seam],true);
    let sample=|value:&serde_json::Value|DslValue::Array(value.as_array().unwrap().iter()
        .map(|number|DslValue::float(number.as_f64().unwrap())).collect());
    let active=fixture["active"]["name"].as_str().unwrap();
    let secondary=fixture["secondary"]["name"].as_str().unwrap();
    mesh.set_attribute(secondary.into(),MeshAttribute{domain:MeshAttributeDomain::Face,
        semantic:MeshAttributeSemantic::Uv,interpolation:MeshAttributeInterpolation::Nearest,
        values:vec![sample(&fixture["secondary"]["value"])],indices:Some(vec![0;faces.len()])}).unwrap();
    mesh.set_attribute(active.into(),MeshAttribute{domain:MeshAttributeDomain::Vertex,
        semantic:MeshAttributeSemantic::Uv,interpolation:MeshAttributeInterpolation::Nearest,
        values:fixture["active"]["values"].as_array().unwrap().iter().map(sample).collect(),
        indices:Some(serde_json::from_value(fixture["active"]["indices"].clone()).unwrap())}).unwrap();
    let before=mesh.to_json().unwrap();
    let mut cancelled=mesh.unwrap_uv_job().unwrap();
    while cancelled.progress().phase!="unwrap-apply" {assert!(matches!(cancelled.step(1).unwrap(),MeshModelingStep::Working(_)));}
    cancelled.cancel();
    assert!(matches!(cancelled.step(1).unwrap(),MeshModelingStep::Cancelled(_)));
    assert_eq!(mesh.to_json().unwrap(),before);

    let (output,_)=drain(mesh.unwrap_uv_job().unwrap(),1);
    let (fast,_)=drain(mesh.unwrap_uv_job().unwrap(),1024);
    assert_eq!(output.to_json().unwrap(),fast.to_json().unwrap());
    let attribute=&output.attributes()[active];
    assert_eq!(attribute.domain,MeshAttributeDomain::Corner);
    assert_eq!(attribute.interpolation,MeshAttributeInterpolation::Linear);
    assert_eq!(attribute.domain_len() as u64,fixture["expected"]["corners"].as_u64().unwrap());
    let secondary_out=&output.attributes()[secondary];
    assert_eq!(secondary_out.domain,MeshAttributeDomain::Face);
    assert_eq!(secondary_out.indices,mesh.attributes()[secondary].indices);
    assert_eq!(secondary_out.values,mesh.attributes()[secondary].values);
    assert_eq!(output.polygon_soup(),mesh.polygon_soup());
    assert!(output.is_uv_seam(seam));
    assert!(output.faces[0].smooth && !output.faces[1].smooth);
    assert!(output.vertices.iter().all(|point|point.normal==Some(normal)));
    for (corner,edge) in output.halfedges.iter().enumerate() {
        assert_eq!(attribute.value_at(corner).unwrap().as_array().unwrap().iter().map(|v|v.as_f64().unwrap() as f32).collect::<Vec<_>>(),edge.uv);
        assert!(edge.uv.iter().all(|value|(0.0..=1.0).contains(value)));
    }
    let target_ratio=(fixture["expected"]["longSide"].as_f64().unwrap()/fixture["expected"]["shortSide"].as_f64().unwrap()) as f32;
    for face in corner_uvs(&output) {
        let points=face.iter().map(|(_,uv)|*uv).collect::<Vec<_>>();
        let mut sides=[0,1,2].map(|i|(points[i][0]-points[(i+1)%3][0]).hypot(points[i][1]-points[(i+1)%3][1]));
        sides.sort_by(f32::total_cmp);
        assert!((sides[1]/sides[0]-1.0).abs()<1e-5);
        assert!((sides[2]/sides[0]-target_ratio).abs()<1e-5);
    }
    let twin=output.halfedges[seam.0 as usize].twin.unwrap();
    let a=output.halfedges[seam.0 as usize].uv;
    let b=output.halfedges[output.halfedges[twin as usize].next as usize].uv;
    assert_ne!(a,b);
    let preview=output.tessellate().unwrap();
    assert_eq!(preview.uvs.len(),output.halfedge_count()*2);
    assert_eq!(preview.attributes[secondary].indices,secondary_out.indices);
    for (&vertex,uv) in preview.vertex_ids.iter().zip(preview.uvs.chunks_exact(2)) {
        assert!(output.halfedges.iter().any(|edge|edge.vertex==vertex && edge.uv.as_slice()==uv));
    }
}

#[test]
fn unwrapping_refuses_an_empty_mesh() {
    assert!(matches!(HalfedgeMesh::empty().unwrap_uv_job(),Err(MeshKernelError::EmptySelection)));
}

fn uv_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../🧪️tests/🧫️fixtures/🛠️modeling/🧰️uv-tools.json")).unwrap()
}

fn points(value: &serde_json::Value) -> Vec<[f32; 2]> {
    serde_json::from_value(value.clone()).unwrap()
}

fn close(found: &[(u32, [f32; 2])], expected: &[[f32; 2]]) {
    assert_eq!(found.len(), expected.len());
    for ((_, uv), want) in found.iter().zip(expected) {
        assert!((uv[0] - want[0]).abs() < 1e-5 && (uv[1] - want[1]).abs() < 1e-5, "{found:?} differs from {expected:?}");
    }
}

/// 🧱️ One quad face per outline, its corners carrying the outline as texture coordinates.
fn textured(outlines: &[Vec<[f32; 2]>]) -> (HalfedgeMesh, Vec<Vec<u32>>) {
    let positions: Vec<[f32; 3]> = outlines.iter().enumerate().flat_map(|(face, outline)| outline.iter().map(move |uv| [uv[0], uv[1], face as f32])).collect();
    let faces: Vec<Vec<u32>> = (0..outlines.len() as u32).map(|face| (face * 4..face * 4 + 4).collect()).collect();
    let mut mesh = HalfedgeMesh::from_faces(&positions, &faces).unwrap();
    let groups: Vec<Vec<u32>> = (0..outlines.len()).map(|face| mesh.face_halfedge_ids(FaceId(face as u32)).unwrap()).collect();
    for (face, group) in groups.iter().enumerate() {
        let rows: Vec<(u32, [f32; 2])> = group.iter().map(|&corner| (corner, outlines[face][mesh.halfedges[corner as usize].vertex as usize % 4])).collect();
        mesh.set_corner_uvs(&rows).unwrap();
    }
    let ordered = groups.iter().map(|group| {
        let mut group = group.clone();
        group.sort_by_key(|&corner| mesh.halfedges[corner as usize].vertex);
        group
    }).collect();
    (mesh, ordered)
}

#[test]
fn transforms_alignment_distribution_and_snapping_match_the_numpy_oracle() {
    let fixture = uv_fixture();
    let (mesh, groups) = textured(&[points(&fixture["quad"])]);
    for case in fixture["transforms"].as_array().unwrap() {
        let pair = |key: &str| -> [f32; 2] { serde_json::from_value(case[key].clone()).unwrap() };
        let transform = UvTransform { pivot: pair("pivot"), translate: pair("translate"), angle: case["angle"].as_f64().unwrap() as f32, scale: pair("scale") };
        close(&mesh.transform_uv_corners(&groups[0], &transform).unwrap(), &points(&case["expected"]));
    }
    let outlines: Vec<Vec<[f32; 2]>> = fixture["squares"].as_array().unwrap().iter().map(points).collect();
    let (mesh, groups) = textured(&outlines);
    let flat = |value: &serde_json::Value| -> Vec<[f32; 2]> { value.as_array().unwrap().iter().flat_map(points).collect() };
    for (name, align) in [("left", UvAlign::Left), ("right", UvAlign::Right), ("bottom", UvAlign::Bottom), ("top", UvAlign::Top), ("centerU", UvAlign::CenterU), ("centerV", UvAlign::CenterV)] {
        close(&mesh.align_uv_groups(&groups, align).unwrap(), &flat(&fixture["align"][name]));
    }
    for (name, horizontal) in [("u", true), ("v", false)] {
        let mut found = mesh.distribute_uv_groups(&groups, horizontal).unwrap();
        found.sort_by_key(|(corner, _)| mesh.halfedges[*corner as usize].vertex);
        close(&found, &flat(&fixture["distribute"][name]));
    }
    let (mesh, groups) = textured(&[{
        let mut outline = points(&fixture["snap"]["points"]);
        outline.extend([[0.75, 0.75], [0.25, 0.75]]);
        outline
    }]);
    close(&mesh.snap_uv_corners(&groups[0][..2], fixture["snap"]["texels"].as_u64().unwrap() as u32).unwrap(), &points(&fixture["snap"]["expected"]));
}

#[test]
fn planar_and_camera_projections_match_the_numpy_oracle() {
    let fixture = uv_fixture();
    let projection = &fixture["projection"];
    let triple = |key: &str| -> [f32; 3] { serde_json::from_value(projection[key].clone()).unwrap() };
    let positions: Vec<[f32; 3]> = serde_json::from_value(projection["positions"].clone()).unwrap();
    let mesh = HalfedgeMesh::from_faces(&positions, &[vec![0, 1, 2, 3]]).unwrap();
    let ordered = |mut rows: Vec<(u32, [f32; 2])>| {
        rows.sort_by_key(|(corner, _)| mesh.halfedges[*corner as usize].vertex);
        rows
    };
    close(&ordered(mesh.project_uv(&[FaceId(0)], &UvProjection::Planar(UvView::along(UvAxis::Z))).unwrap()), &points(&projection["planar"]));
    let view = UvView::camera(triple("eye"), triple("target"), triple("up"), projection["fov"].as_f64().unwrap() as f32).unwrap();
    close(&ordered(mesh.project_uv(&[FaceId(0)], &UvProjection::Planar(view)).unwrap()), &points(&projection["camera"]));
}

fn triangles(mesh: &HalfedgeMesh) -> Vec<(usize, [[f64; 2]; 3], f64)> {
    let mut out = Vec::new();
    for face in 0..mesh.face_count() {
        let corners = mesh.face_halfedge_ids(FaceId(face as u32)).unwrap();
        let positions: Vec<Vec3> = corners.iter().map(|&corner| mesh.vertex_position(VertexId(mesh.halfedges[corner as usize].vertex)).unwrap()).collect();
        for triangle in triangulate_polygon(&positions).unwrap() {
            let uvs = triangle.map(|index| mesh.halfedges[corners[index] as usize].uv.map(f64::from));
            let world = positions[triangle[1]].sub(positions[triangle[0]]).cross(positions[triangle[2]].sub(positions[triangle[0]])).length();
            out.push((face, uvs, f64::from(world) * 0.5));
        }
    }
    out
}

fn inside(point: [f64; 2], triangle: &[[f64; 2]; 3]) -> bool {
    let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0]);
    let sides = [side(triangle[0], triangle[1]), side(triangle[1], triangle[2]), side(triangle[2], triangle[0])];
    sides.iter().all(|value| *value > 1e-9) || sides.iter().all(|value| *value < -1e-9)
}

#[test]
fn charts_never_overlap_keep_their_margin_and_share_one_texel_density() {
    for case in uv_fixture()["charts"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let margin = case["margin"].as_f64().unwrap();
        let mesh = match name {
            "box" => HalfedgeMesh::box_prim(1.0, 2.0, 3.0).unwrap(),
            "cylinder" => HalfedgeMesh::cylinder_prim(1.0, 2.0, 12).unwrap(),
            "sphere" => HalfedgeMesh::ico_sphere_prim(1.0, 2).unwrap(),
            _ => HalfedgeMesh::cone_prim(1.0, 2.0, 12).unwrap(),
        };
        let (unwrapped, _) = drain(mesh.unwrap_uv_job_with(UvPackOptions { margin: margin as f32, rotate: true }).unwrap(), 9);
        let islands = unwrapped.uv_islands().unwrap();
        if let Some(expected) = case["islands"].as_u64() {
            assert_eq!(islands.len() as u64, expected, "{name}");
        }
        let soup = triangles(&unwrapped);
        for (face, uvs, _) in &soup {
            for weights in [[1.0 / 3.0; 3], [0.8, 0.1, 0.1], [0.1, 0.8, 0.1], [0.1, 0.1, 0.8]] {
                let sample = std::array::from_fn(|axis| (0..3).map(|corner| uvs[corner][axis] * weights[corner]).sum::<f64>());
                assert!(!soup.iter().any(|(other, triangle, _)| other != face && inside(sample, triangle)), "{name}: faces overlap");
            }
            assert!(uvs.iter().flatten().all(|value| (-1e-6..=1.0 + 1e-6).contains(value)), "{name}: outside the unit square");
        }
        let of = |face: usize| islands.iter().position(|island| island.contains(&FaceId(face as u32))).unwrap();
        let mut boxes = vec![([f64::MAX; 2], [f64::MIN; 2]); islands.len()];
        let mut areas = vec![(0.0, 0.0); islands.len()];
        for (face, uvs, world) in &soup {
            let island = of(*face);
            for uv in uvs {
                for axis in 0..2 {
                    boxes[island].0[axis] = boxes[island].0[axis].min(uv[axis]);
                    boxes[island].1[axis] = boxes[island].1[axis].max(uv[axis]);
                }
            }
            areas[island].0 += ((uvs[1][0] - uvs[0][0]) * (uvs[2][1] - uvs[0][1]) - (uvs[1][1] - uvs[0][1]) * (uvs[2][0] - uvs[0][0])).abs() * 0.5;
            areas[island].1 += world;
        }
        for a in 0..boxes.len() {
            for b in a + 1..boxes.len() {
                let gap = (0..2).map(|axis| (boxes[a].0[axis] - boxes[b].1[axis]).max(boxes[b].0[axis] - boxes[a].1[axis])).fold(f64::MIN, f64::max);
                assert!(gap >= margin - 1e-5, "{name}: islands {a} and {b} are {gap} apart");
            }
        }
        let densities: Vec<f64> = areas.iter().map(|(textured, world)| textured / world).collect();
        let mean = densities.iter().sum::<f64>() / densities.len() as f64;
        assert!(densities.iter().all(|density| (density - mean).abs() < 0.02 * mean), "{name}: {densities:?}");
    }
}

#[test]
fn packing_and_average_scale_keep_topology_seams_and_shapes() {
    let mesh = HalfedgeMesh::box_prim(1.0, 2.0, 3.0).unwrap().unwrap_uv_job().unwrap().finish_drained().unwrap();
    let face = mesh.face_halfedge_ids(FaceId(0)).unwrap();
    let mut shrunk = mesh.clone();
    let rows = shrunk.transform_uv_corners(&face, &UvTransform { pivot: shrunk.uv_centre(&face).unwrap(), scale: [0.5, 0.5], ..Default::default() }).unwrap();
    shrunk.set_corner_uvs(&rows).unwrap();
    let even = shrunk.clone().average_uv_scale_job().unwrap().finish_drained().unwrap();
    assert!(even.uv_stretch().unwrap().iter().all(|ratio| (ratio - 1.0).abs() < 1e-3));
    assert_eq!(even.polygon_soup(), mesh.polygon_soup());
    let packed = even.pack_uv_job(UvPackOptions::default()).unwrap().finish_drained().unwrap();
    assert_eq!(packed.uv_islands().unwrap().len(), 6);
    assert!((0..mesh.halfedge_count() as u32).all(|edge| packed.is_uv_seam(EdgeId(edge)) == mesh.is_uv_seam(EdgeId(edge))));
    assert!(matches!(packed.clone().pack_uv_job(UvPackOptions { margin: 0.45, rotate: true }).unwrap().finish_drained(), Err(MeshKernelError::InvalidInput(_))));
}

#[test]
fn seams_by_angle_name_the_sharp_edges_only() {
    assert_eq!(HalfedgeMesh::box_prim(1.0, 1.0, 1.0).unwrap().seam_edges_by_angle(30.0).unwrap().len(), 12);
    assert!(HalfedgeMesh::ico_sphere_prim(1.0, 2).unwrap().seam_edges_by_angle(60.0).unwrap().is_empty());
}
