//! ⏱️ Timings of a render, a pointer move and an edit on a mesh of 100,000 faces and on a painted scene of 20 objects,
//! each once with an empty render cache (every render rebuilt everything before the cache) and once warm. Run with
//! `test -p semio-s-artifact-lowpoly-lowpoly-view -- --ignored --nocapture`.

use super::*;
use semio_framework_3d::mesh::{HalfedgeMesh, MeshModelingOps};
use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_engine::{clear_render_cache, render_cache_stats, world_meshes_json};
use semio_s_artifact_lowpoly_lowpoly_model::{managed_mesh::LowpolyMeshState, snapshot::managed_mesh_child_handle, snapshot::LowpolyPaintLayer, snapshot::LowpolyTransform};
use std::time::Instant;

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn size(key: &str) -> usize {
    fixture()[key].as_u64().unwrap() as usize
}

fn object(id: &str, mesh: HalfedgeMesh, painted: bool) -> LowpolyObject {
    let state = LowpolyMeshState::from_mesh(mesh);
    let mut layer = LowpolyPaintLayer::new("Base");
    if painted {
        let mut pixels = layer.materialized_pixels(256).unwrap();
        for (index, byte) in pixels.iter_mut().enumerate() {
            *byte = (index * 31 % 251) as u8;
        }
        layer.pixels = pixels;
    }
    LowpolyObject { texture_size: None, id: id.into(), name: id.into(), transform: LowpolyTransform::default(), smooth_shading: false, mesh: Some(managed_mesh_child_handle(id, &state)), paint_layers: vec![layer], mesh_content: String::new(), mesh_state: Some(state) }
}

fn grid(columns: usize, rows: usize) -> HalfedgeMesh {
    let positions: Vec<[f32; 3]> = (0..=rows).flat_map(|row| (0..=columns).map(move |column| [column as f32 * 0.01, 0.0, row as f32 * 0.01])).collect();
    let at = |column: usize, row: usize| (row * (columns + 1) + column) as u32;
    let faces: Vec<Vec<u32>> = (0..rows).flat_map(|row| (0..columns).map(move |column| vec![at(column, row), at(column, row + 1), at(column + 1, row + 1), at(column + 1, row)])).collect();
    HalfedgeMesh::from_faces(&positions, &faces).unwrap()
}

fn large() -> LowpolySnapshot {
    LowpolySnapshot { objects: vec![object("obj-large", grid(size("largeMeshColumns"), size("largeMeshRows")), false)], ..Default::default() }
}

fn scene() -> LowpolySnapshot {
    let sphere = HalfedgeMesh::ico_sphere_prim(0.5, size("sceneSphereSubdivisions") as u32).unwrap();
    LowpolySnapshot { objects: (0..size("sceneObjects")).map(|index| object(&format!("obj-{index}"), sphere.clone(), true)).collect(), ..Default::default() }
}

fn timed<R>(label: &str, run: impl FnOnce() -> R) -> R {
    let start = Instant::now();
    let result = run();
    println!("BENCH {label}: {:.2} ms", start.elapsed().as_secs_f64() * 1000.0);
    result
}

fn stroke(object_id: &str, points: Vec<[f32; 2]>) -> LowpolyMutation {
    LowpolyMutation::ApplyPaintStroke(semio_s_artifact_lowpoly_lowpoly_mut_paint::apply_paint_stroke::ApplyPaintStroke { layer_id: None, object_id: object_id.into(), layer_index: 0, eraser: false, color: [0.8, 0.1, 0.1], radius: 12.0, hardness: 0.5, opacity: 1.0, spacing: 0.1, square: false, surface: false, points })
}

fn measure(name: &str, snapshot: &LowpolySnapshot) {
    let faces: usize = snapshot.objects.iter().map(|object| object.mesh_state.as_ref().map_or(0, |state| state.faces.len())).sum();
    println!("BENCH {name}: {} objects, {faces} faces", snapshot.objects.len());
    clear_render_cache();
    timed(&format!("{name} render, empty cache"), || world_meshes_json(snapshot).unwrap());
    timed(&format!("{name} render, warm cache"), || world_meshes_json(snapshot).unwrap());
    let id = snapshot.objects[0].id.clone();
    let dabs = size("strokeDabs");
    let points: Vec<[f32; 2]> = (0..dabs).map(|index| [index as f32 / dabs as f32, 0.5]).collect();
    let phase = GesturePhase::Stream;
    let transient = LowpolyTransient::default();
    let next = timed(&format!("{name} pointer move, gesture"), || lowpoly_paint_drive(snapshot, &transient, "lowpoly-main", phase, Some(stroke(&id, points.clone())), "bench", "00").unwrap().transient.unwrap());
    let show = |transient: &LowpolyTransient| LowpolyScratch::from_transient(transient, LowpolySelection::default()).refresh_texture_cache(snapshot);
    timed(&format!("{name} pointer move, first tick of {dabs} dabs"), || show(&next));
    let tick = stroke(&id, vec![[1.0, 0.5]]);
    let later = lowpoly_paint_drive(snapshot, &next, "lowpoly-main", phase, Some(tick), "bench", "00").unwrap().transient.unwrap();
    timed(&format!("{name} pointer move, next tick of 1 dab"), || show(&later));
    let config = LowpolyConfig { active_object_id: id, ..Default::default() };
    let mut scratch = LowpolyScratch::default();
    scratch.set_current_selection(LowpolySelection { mode: "vertex".into(), ids: vec![0], ..Default::default() });
    timed(&format!("{name} edit, move one vertex"), || {
        mesh_edit(snapshot, &config, &mut scratch, |doc| {
            doc.active_mesh_mut().map_err(|error| error.to_string())?.translate(semio_framework_3d::mesh::Vec3::new(0.0, 0.1, 0.0)).map_err(|error| format!("{error:?}"))
        })
        .unwrap()
    });
}

#[test]
fn a_warm_render_of_the_scene_rebuilds_nothing() {
    let snapshot = LowpolySnapshot { objects: scene().objects.into_iter().take(3).collect(), ..Default::default() };
    clear_render_cache();
    let first = world_meshes_json(&snapshot).unwrap();
    let before = render_cache_stats();
    assert_eq!(world_meshes_json(&snapshot).unwrap(), first);
    let after = render_cache_stats();
    assert_eq!((after.mesh_builds, after.tessellations, after.mesh_encodes, after.texture_composites, after.texture_encodes), (before.mesh_builds, before.tessellations, before.mesh_encodes, before.texture_composites, before.texture_encodes));
}

#[test]
#[ignore = "benchmark: minutes in a debug build"]
fn timings_of_a_large_mesh() {
    measure("100k", &large());
}

#[test]
#[ignore = "benchmark"]
fn timings_of_a_painted_scene() {
    measure("scene", &scene());
}

#[test]
fn a_topology_edit_of_a_large_mesh_travels_as_bounded_sparse_leaves() {
    let snapshot = LowpolySnapshot { objects: vec![object("obj-large", grid(60, 50), false)], ..Default::default() };
    let config = LowpolyConfig { active_object_id: "obj-large".into(), ..Default::default() };
    let mut scratch = LowpolyScratch::default();
    scratch.set_current_selection(LowpolySelection { mode: "face".into(), ids: vec![0], ..Default::default() });
    let emit = mesh_edit(&snapshot, &config, &mut scratch, |doc| {
        doc.active_mesh_mut().map_err(|error| error.to_string())?.extrude_faces(&[semio_framework_3d::mesh::FaceId(0)], 0.2).map(|_| ()).map_err(|error| format!("{error:?}"))
    })
    .unwrap();
    let mut applied = snapshot.clone();
    for leaf in &emit.artifact_mutations {
        let LowpolyMutation::SpliceMesh(splice) = leaf else { panic!("sparse leaf, got {leaf:?}") };
        assert!(splice.delta.estimated_bytes() <= LOWPOLY_PAINT_LEAF_BYTES);
        applied = protocol::apply_mutation(&applied, leaf).unwrap().0;
    }
    let whole = applied.objects[0].mesh_state.as_ref().unwrap();
    assert_eq!(whole.faces.len(), 60 * 50 + 4);
    assert!(whole.clone().into_mesh().is_ok(), "the spliced mesh is walkable");
    assert_eq!(applied.objects[0].mesh, Some(managed_mesh_child_handle("obj-large", whole)));
}
