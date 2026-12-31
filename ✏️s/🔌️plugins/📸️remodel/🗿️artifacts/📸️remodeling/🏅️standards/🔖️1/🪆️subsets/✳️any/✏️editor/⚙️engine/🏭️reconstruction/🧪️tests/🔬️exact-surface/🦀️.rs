//! 🧊️ Surface laws of the volume and extraction steps: exact depth maps of a sphere and a cube seen
//! with exact poses give a closed surface within half a voxel of the smooth parts of the shape. A dual
//! vertex averages the crossings of one cell, so where two faces meet at a right angle it lies inside
//! the solid by up to half a voxel per face plus the projective distance's own error there: the sharp
//! edges of the cube are bounded by one cell instead. Where a mask keeps few pixels, voxels read their
//! depth from the samples around them, so the law holds for 99 vertices in 100. See [`super`].

use semio_s_artifact_remodel_remodeling_camera::editor::remodeling::engine::camera as remodeling_camera;
use semio_s_artifact_remodel_remodeling_dense::editor::remodeling::engine::dense as remodeling_dense;
use semio_s_artifact_remodel_remodeling_reconstruct::editor::remodeling::engine::reconstruction::EngineParams;
use semio_s_artifact_remodel_remodeling_lie::standards::v1::subsets::any::schema::lie_internals::{Se3, So3};

const FIXTURE: &str = include_str!("../🧫️fixtures/🧊️exact-surface.json");

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 🎥️ A camera `distance` out along `direction`, looking at the origin.
fn looking_at_origin(direction: [f64; 3], distance: f64) -> remodeling_camera::CameraPose {
    let unit = direction.map(|c| c / dot(direction, direction).sqrt());
    let axis = [-unit[1], unit[0], 0.0];
    let length = dot(axis, axis).sqrt();
    let angle = (-unit[2]).clamp(-1.0, 1.0).acos();
    let axis = if length > 1e-9 { axis.map(|c| c / length) } else { [1.0, 0.0, 0.0] };
    let mut pose = Se3::identity();
    pose.r = So3::exp(axis.map(|c| c * angle));
    pose.t = [0.0, 0.0, distance];
    remodeling_camera::CameraPose(pose)
}

/// 📏️ Distance from `point` to the surface of the shape.
fn surface_distance(shape: &str, half: f64, point: [f64; 3]) -> f64 {
    if shape == "sphere" {
        return (dot(point, point).sqrt() - half).abs();
    }
    let outside = point.map(|c| (c.abs() - half).max(0.0));
    let inside = point.iter().map(|c| c.abs() - half).fold(f64::MIN, f64::max).min(0.0);
    (dot(outside, outside).sqrt() + inside).abs()
}

/// 📐️ Whether `point` lies within `zone` of a sharp edge of the shape: near two faces of the cube.
fn at_sharp_edge(shape: &str, half: f64, zone: f64, point: [f64; 3]) -> bool {
    shape == "cube" && point.iter().filter(|c| (c.abs() - half).abs() <= zone).count() >= 2
}

/// 🔦️ Ray parameter of the first hit of the shape, the ray starting outside it.
fn hit(shape: &str, half: f64, origin: [f64; 3], direction: [f64; 3]) -> Option<f64> {
    if shape == "sphere" {
        let (a, b, c) = (dot(direction, direction), dot(origin, direction), dot(origin, origin) - half * half);
        let discriminant = b * b - a * c;
        return (discriminant >= 0.0).then(|| (-b - discriminant.sqrt()) / a);
    }
    let (mut enter, mut leave) = (f64::MIN, f64::MAX);
    for axis in 0..3 {
        let (low, high) = ((-half - origin[axis]) / direction[axis], (half - origin[axis]) / direction[axis]);
        enter = enter.max(low.min(high));
        leave = leave.min(low.max(high));
    }
    (enter <= leave).then_some(enter)
}

/// 🕳️ Edges used by one triangle only, vertices at one position counted as one (atlas seams repeat them).
fn boundary_edges(positions: &[[f64; 3]], triangles: &[[u32; 3]]) -> usize {
    let mut welded = std::collections::BTreeMap::new();
    let ids: Vec<usize> = positions.iter().map(|point| {
        let next = welded.len();
        *welded.entry(point.map(f64::to_bits)).or_insert(next)
    }).collect();
    let mut edges = std::collections::BTreeMap::new();
    for triangle in triangles {
        for side in 0..3 {
            let (a, b) = (ids[triangle[side] as usize], ids[triangle[(side + 1) % 3] as usize]);
            *edges.entry((a.min(b), a.max(b))).or_insert(0usize) += 1;
        }
    }
    edges.values().filter(|&&count| count == 1).count()
}

/// 🧊️ The extraction step's own mesh of the volume that exact depth maps of `shape` from `views` fill;
/// `speckled` keeps the fixture's share of each map's pixels, as a consistency mask does.
fn extracted(fixture: &serde_json::Value, shape: &str, views: &[[f64; 3]], speckled: bool) -> semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline {
    let number = |name: &str| fixture[name].as_f64().expect("number");
    let (half, distance, focal, voxel) = (number("halfExtent"), number("cameraDistance"), number("focalPx"), number("voxelSize"));
    let size = number("imageSize") as u32;
    let intrinsics = remodeling_camera::Intrinsics { fx: focal, fy: focal, cx: f64::from(size) / 2.0, cy: f64::from(size) / 2.0, skew: 0.0, distortion: remodeling_camera::Distortion::None };
    let kept = number("speckledKeptPercent") as u64;
    let reach = ((half * 1.5) / voxel).ceil() as i32;
    let views: Vec<(remodeling_camera::CameraPose, remodeling_camera::Intrinsics)> = views.iter().map(|&view| (looking_at_origin(view, distance), intrinsics)).collect();
    let maps: Vec<(remodeling_dense::DepthMap, Option<Vec<u64>>)> = views.iter().enumerate().map(|(view, (pose, _))| {
        let to_world = pose.0.inverse();
        let origin = to_world.act([0.0; 3]);
        let mut map = remodeling_dense::DepthMap::new(size, size);
        for index in 0..map.depth.len() {
            let ray = intrinsics.unproject_ray([(index as u32 % size) as f64, (index as u32 / size) as f64]);
            let end = to_world.act(ray);
            if let Some(depth) = hit(shape, half, origin, std::array::from_fn(|axis| end[axis] - origin[axis])) {
                map.depth[index] = depth as f32;
                map.confidence[index] = 255;
            }
        }
        let mask = speckled.then(|| {
            let mut bits = vec![0u64; map.depth.len().div_ceil(64)];
            for index in 0..map.depth.len() {
                if ((index * 31 + view) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) % 100 < kept {
                    bits[index / 64] |= 1 << (index % 64);
                }
            }
            bits
        });
        (map, mask)
    }).collect();
    let mut volume = remodeling_dense::TsdfVolume::new(voxel, number("truncation")).with_voxel_bounds([-reach - 2; 3], [reach + 2; 3]);
    for ((map, mask), view) in maps.iter().zip(&views) {
        let mut preparation = remodeling_dense::TsdfIntegrationPreparation::new();
        while !preparation.reserve(&mut volume, map, mask.as_deref(), view, 4_096) {}
    }
    for ((map, mask), view) in maps.iter().zip(&views) {
        let mut preparation = remodeling_dense::TsdfIntegrationPreparation::observing();
        while !preparation.advance_masked(&mut volume, map, mask.as_deref(), view, false, 4_096) {}
    }
    let mut params = EngineParams::default().mesh;
    params.hole_fill_max_boundary_verts = number("holeFillMaxBoundaryVerts") as usize;
    let mut pipeline = semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline::new_bounded(volume, 0.0, [-reach; 3], [reach; 3], params).with_observed_only_surface();
    while pipeline.mesh().triangles.is_empty() {
        let status = semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::mesh_pipeline_step(&mut pipeline, 1);
        assert!(matches!(status, semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipelineStatus::Working { .. }), "{shape}: no surface was extracted");
    }
    pipeline
}

fn finish(pipeline: &mut semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipeline) {
    loop {
        match semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::mesh_pipeline_step(pipeline, 1) {
            semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipelineStatus::Working { .. } => {}
            semio_s_artifact_remodel_remodeling_mesh::editor::remodeling::engine::mesh::MeshPipelineStatus::Done => break,
            status => panic!("{status:?}"),
        }
    }
}

fn views_of(fixture: &serde_json::Value) -> Vec<[f64; 3]> {
    fixture["views"].as_array().expect("views").iter().map(|view| std::array::from_fn(|axis| view[axis].as_f64().expect("direction"))).collect()
}

/// 📦️ Signed volume the triangles enclose.
fn enclosed_volume(positions: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    triangles.iter().map(|triangle| {
        let [a, b, c] = triangle.map(|corner| positions[corner as usize]);
        dot(a, [b[1] * c[2] - b[2] * c[1], b[2] * c[0] - b[0] * c[2], b[0] * c[1] - b[1] * c[0]]) / 6.0
    }).sum()
}

#[test]
fn exact_depth_maps_of_a_sphere_and_a_cube_give_a_closed_surface_within_half_a_voxel() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    let number = |name: &str| fixture[name].as_f64().expect("number");
    let (half, voxel) = (number("halfExtent"), number("voxelSize"));
    for shape in fixture["shapes"].as_array().expect("shapes").iter().map(|shape| shape.as_str().expect("shape")) {
        for speckled in [false, true] {
            let mut pipeline = extracted(&fixture, shape, &views_of(&fixture), speckled);
            let mesh = pipeline.mesh();
            let zone = number("sharpEdgeZoneInVoxels") * voxel;
            let worst = |sharp: bool| mesh.positions.iter().filter(|&&point| at_sharp_edge(shape, half, zone, point) == sharp).map(|&point| surface_distance(shape, half, point) / voxel).fold(0.0, f64::max);
            let (face, edge) = (worst(false), worst(true));
            let open = boundary_edges(&mesh.positions, &mesh.triangles);
            eprintln!("[SCALE] exact {shape} speckled={speckled}: {} vertices {} triangles, worst error in voxels on faces {face:.3}, at sharp edges {edge:.3}, boundary edges at extraction {open}", mesh.positions.len(), mesh.triangles.len());
            if speckled {
                let mut errors: Vec<f64> = mesh.positions.iter().map(|&point| surface_distance(shape, half, point) / voxel).collect();
                errors.sort_by(f64::total_cmp);
                let p99 = errors[(errors.len() - 1) * 99 / 100];
                eprintln!("[SCALE] exact {shape} speckled: 99 of 100 vertices within {p99:.3} voxels");
                assert!(p99 <= number("speckledP99ErrorInVoxels"), "{shape}: the 99th percentile is {p99} voxels off");
            } else {
                assert!(face <= number("faceErrorInVoxels"), "{shape}: a face vertex is {face} voxels off");
                assert!(edge <= number("sharpEdgeErrorInVoxels"), "{shape}: a sharp edge vertex is {edge} voxels off");
            }
            assert!(speckled || open as f64 <= number("maximumBoundaryEdges"), "{shape}: {open} boundary edges at extraction");
            finish(&mut pipeline);
            let boundary = boundary_edges(&pipeline.mesh().positions, &pipeline.mesh().triangles);
            eprintln!("[SCALE] exact {shape} speckled={speckled}: finished with {} triangles, boundary edges {boundary}", pipeline.mesh().triangles.len());
            assert!(boundary as f64 <= number("maximumBoundaryEdges"), "{shape}: {boundary} boundary edges");
        }
    }
}

#[test]
fn a_cube_face_no_camera_saw_is_closed_across_its_large_rim() {
    let fixture: serde_json::Value = serde_json::from_str(FIXTURE).expect("fixture json");
    let number = |name: &str| fixture[name].as_f64().expect("number");
    let half = number("halfExtent");
    let law = &fixture["unseenFace"];
    let face: [f64; 3] = std::array::from_fn(|axis| law["normal"][axis].as_f64().expect("normal"));
    let views: Vec<[f64; 3]> = views_of(&fixture).into_iter().filter(|&view| dot(view, face) <= 0.0).collect();
    let mut pipeline = extracted(&fixture, "cube", &views, false);
    let rim = boundary_edges(&pipeline.mesh().positions, &pipeline.mesh().triangles);
    finish(&mut pipeline);
    let mesh = pipeline.mesh();
    let boundary = boundary_edges(&mesh.positions, &mesh.triangles);
    let whole = (2.0 * half).powi(3);
    let volume = enclosed_volume(&mesh.positions, &mesh.triangles).abs();
    eprintln!("[SCALE] unseen cube face from {} views: rim of {rim} edges, finished boundary {boundary}, volume {volume:.3} of {whole}", views.len());
    assert!(rim as f64 >= law["minimumRimEdges"].as_f64().expect("rim"), "the unseen face leaves a rim of only {rim} edges");
    assert!(boundary as f64 <= number("maximumBoundaryEdges"), "{boundary} boundary edges");
    assert!((volume - whole).abs() / whole * 100.0 <= law["volumeErrorPercent"].as_f64().expect("volume"), "the closed cube encloses {volume} of {whole}");
}
