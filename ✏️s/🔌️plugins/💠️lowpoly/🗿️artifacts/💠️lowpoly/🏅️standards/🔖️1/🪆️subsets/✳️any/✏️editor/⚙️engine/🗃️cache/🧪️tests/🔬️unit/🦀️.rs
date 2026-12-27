use super::*;
use crate::LowpolyDocument;
use semio_framework_3d::mesh::{Vec3, VertexId};

fn scene(kinds: &[serde_json::Value]) -> LowpolySnapshot {
    let empty = LowpolySnapshot::default();
    let mut doc = LowpolyDocument::new(empty).unwrap();
    for kind in kinds {
        doc.add_primitive(kind.as_str().unwrap()).unwrap();
    }
    doc.snapshot().clone()
}

fn render(snapshot: &LowpolySnapshot) -> Vec<serde_json::Value> {
    serde_json::from_str(&world_meshes_json(snapshot).unwrap()).unwrap()
}

#[test]
fn a_render_rebuilds_only_what_changed() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let mut snapshot = scene(fixture["objects"].as_array().unwrap());
    clear_render_cache();
    for step in fixture["steps"].as_array().unwrap() {
        let index = step["object"].as_u64().unwrap_or_default() as usize;
        match step["step"].as_str().unwrap() {
            "move-vertex" => {
                let id = snapshot.objects[index].id.clone();
                let mut doc = LowpolyDocument::with_context(snapshot.clone(), id, Default::default()).unwrap();
                doc.active_mesh_mut().unwrap().set_vertex_position(VertexId(0), Vec3::new(4.0, 0.0, 0.0)).unwrap();
                doc.sync_meshes_to_snapshot().unwrap();
                snapshot = doc.snapshot().clone();
            }
            "paint-pixel" => {
                let mut pixels = snapshot.objects[index].paint_layers[0].materialized_pixels(256).unwrap();
                pixels[0] = 1;
                snapshot.objects[index].paint_layers[0].pixels = pixels;
            }
            _ => {}
        }
        let before = render_cache_stats();
        render(&snapshot);
        let after = render_cache_stats();
        let rebuilt = &step["rebuilt"];
        let name = step["step"].as_str().unwrap();
        assert_eq!(after.mesh_builds - before.mesh_builds, rebuilt["meshes"].as_u64().unwrap(), "{name}: mesh builds");
        assert_eq!(after.tessellations - before.tessellations, rebuilt["tessellations"].as_u64().unwrap(), "{name}: tessellations");
        assert_eq!(after.mesh_encodes - before.mesh_encodes, rebuilt["tessellations"].as_u64().unwrap(), "{name}: mesh encodes");
        assert_eq!(after.texture_composites - before.texture_composites, rebuilt["textures"].as_u64().unwrap(), "{name}: composites");
    }
}

#[test]
fn the_cached_world_json_carries_the_kernel_tessellation_and_a_png() {
    let snapshot = scene(&[serde_json::json!("box")]);
    clear_render_cache();
    let items = render(&snapshot);
    let object = &snapshot.objects[0];
    let mesh = object.mesh_state.clone().unwrap().into_mesh().unwrap();
    let transfer = mesh.tessellate().unwrap();
    assert_eq!(items[0]["id"], object.id.as_str());
    let positions: Vec<f32> = items[0]["data"]["positions"].as_array().unwrap().iter().map(|value| value.as_f64().unwrap() as f32).collect();
    assert_eq!(positions, transfer.positions);
    assert!(items[0]["data"]["paintTextureBase64"].as_str().unwrap().starts_with("iVBORw0KGgo"), "base64 PNG signature");
}

#[test]
fn an_incremental_stroke_equals_the_whole_stroke_painted_at_once() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🔣️.json")).unwrap();
    let case = &fixture["stroke"];
    let snapshot = scene(&[serde_json::json!("box")]);
    let object = &snapshot.objects[0];
    clear_render_cache();
    let number = |key: &str| case[key].as_f64().unwrap() as f32;
    let color: [u8; 3] = std::array::from_fn(|channel| case["color"][channel].as_u64().unwrap() as u8);
    let mut points: Vec<[f32; 2]> = Vec::new();
    for tick in case["ticks"].as_array().unwrap() {
        let added: Vec<[f32; 2]> = tick.as_array().unwrap().iter().map(|point| std::array::from_fn(|axis| point[axis].as_f64().unwrap() as f32)).collect();
        points.extend(&added);
        let stroke = BrushStroke { color, radius: number("radius"), hardness: number("hardness"), opacity: number("opacity"), spacing: number("spacing"), square: false, eraser: false, points: &points, chart: None };
        let before = render_cache_stats().stroke_points;
        let live = stroke_texture("window", object, 0, &stroke).unwrap();
        assert_eq!(render_cache_stats().stroke_points - before, added.len() as u64, "a tick covers its own points alone");
        let mut layers = object.paint_layers.clone();
        let mut pixels = layers[0].materialized_pixels(256).unwrap();
        semio_s_artifact_lowpoly_lowpoly_model::paint_texture::paint_brush_stroke(&mut pixels, 256usize, &stroke);
        layers[0].pixels = pixels;
        let whole = semio_s_artifact_lowpoly_lowpoly_model::composite_layer_pixels(&layers, 256).unwrap();
        assert!(CACHE.with(|cache| cache.borrow().strokes["window"].composite == whole), "after {} points", points.len());
        let png = base64_codec::base64_standard_decode(live.png_base64().unwrap().as_bytes()).unwrap();
        assert!(semio_framework_pixels::decode_png(&png).unwrap().pixels == whole, "PNG after {} points", points.len());
    }
}

/// 📊️ A later tick of one dab checksums and encodes bytes by the brush, whatever the stroke already holds.
#[test]
fn a_later_tick_encodes_only_around_the_brush() {
    let snapshot = scene(&[serde_json::json!("box")]);
    let object = &snapshot.objects[0];
    let spent = |held: usize| {
        clear_render_cache();
        let mut points: Vec<[f32; 2]> = (0..held).map(|index| [0.1 + 0.3 * index as f32 / held as f32, 0.5]).collect();
        let stroke = |points: &[[f32; 2]]| {
            let brush = BrushStroke { color: [200, 30, 30], radius: 4.0, hardness: 1.0, opacity: 1.0, spacing: 0.1, square: false, eraser: false, points, chart: None };
            stroke_texture("window", object, 0, &brush).unwrap()
        };
        stroke(&points);
        points.push([0.4, 0.5]);
        let before = render_cache_stats().png_bytes;
        stroke(&points);
        render_cache_stats().png_bytes - before
    };
    let (short, long) = (spent(4), spent(400));
    assert!(short < 16 * 1024 && long < 16 * 1024, "{short} {long}");
}

/// 📊️ A render's read session over a warm cache builds no mesh and copies no geometry.
#[test]
fn a_view_session_copies_no_geometry() {
    let snapshot = scene(&[serde_json::json!("box"), serde_json::json!("cone")]);
    clear_render_cache();
    render(&snapshot);
    let before = render_cache_stats();
    let view = LowpolyDocument::view(&snapshot, snapshot.objects[0].id.clone(), Default::default()).unwrap();
    render(&snapshot);
    let after = render_cache_stats();
    assert_eq!((after.mesh_builds, after.tessellations, after.mesh_encodes, after.png_bytes), (before.mesh_builds, before.tessellations, before.mesh_encodes, before.png_bytes));
    assert!(view.snapshot().objects.iter().all(|object| object.mesh_state.is_none()));
}

#[test]
fn world_buffers_publish_source_ids_for_each_position_and_edge_endpoint() {
    let snapshot = scene(&[serde_json::json!("box")]);
    let mesh = snapshot.objects[0].mesh_state.clone().unwrap().into_mesh().unwrap();
    let items = render(&snapshot);
    let data = &items[0]["data"];
    for (positions, ids) in [("positions", "vertexIds"), ("edgePositions", "edgeVertexIds")] {
        let values = data[positions].as_array().unwrap();
        let vertex_ids = data[ids].as_array().unwrap();
        assert_eq!(values.len(), vertex_ids.len() * 3);
        for (point, id) in values.chunks_exact(3).zip(vertex_ids) {
            let vertex = mesh.vertex_position(VertexId(id.as_u64().unwrap() as u32)).unwrap().0;
            for axis in 0..3 { assert!((point[axis].as_f64().unwrap() - f64::from(vertex[axis])).abs() < 1e-6); }
        }
    }
}
