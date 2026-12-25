//! 🎨️ What translucent paint mixes in, read back from a real frame: interface chrome in linear light, document content in sRGB as a web canvas does.

use super::*;
use semio_ui_draw_contract::{CompositeScope, DrawList, PaintSpace, ScopeBlend};
use semio_ui_prepared::{testing, PreparedRasterKeepCursorV1, PreparedRasterKeepStepV1, PreparedRenderGate, PreparedRenderInput, PreparedRenderJob, PreparedRenderPacket};
use semio_ui_theme::{geometry::Rect, Rgba};

const CELL: f32 = 8.0;

#[derive(Clone, Copy, PartialEq)]
enum Primitive {
    Quad,
    Triangles,
}

fn colour(value: &serde_json::Value, alpha: f64) -> Rgba {
    let [r, g, b] = std::array::from_fn(|channel| value[channel].as_u64().unwrap() as u8);
    Rgba::from_srgb8(r, g, b, 255).with_alpha(alpha as f32)
}

fn fill(draw: &mut DrawList, primitive: Primitive, [x, y, w, h]: [f32; 4], color: Rgba) {
    match primitive {
        Primitive::Quad => draw.push_solid([x, y, w, h], color),
        Primitive::Triangles => draw.push_triangle_fan(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]], color),
    }
}

fn prepared(draw: DrawList) -> PreparedRenderPacket {
    let input = PreparedRenderInput::try_new_offscreen_scene(7, 3, draw).unwrap_or_else(|rejected| panic!("{}", rejected.fault()));
    let mut job = PreparedRenderJob::try_new(input).unwrap_or_else(|rejected| panic!("{}", rejected.fault()));
    assert_eq!(testing::drive_preparation_until_terminal(&mut job), Some(semio_framework_job::JobOutcomeKind::Complete));
    job.take_packet().expect("prepared packet")
}

fn rendered(gpu: &mut GpuContext, packet: &PreparedRenderPacket) -> Vec<u8> {
    gpu.begin_prepared(&semio_ui_prepared::UiPresentToken::mint_for_current_thread(), &PreparedRenderGate::default(), packet, packet.scene_revision(), packet.preview_generation()).unwrap();
    let witness = RasterTextureWitness { scene_revision: packet.scene_revision(), preview_generation: packet.preview_generation(), operation: 1 };
    gpu.begin_raster_ownership(witness).unwrap();
    let mut keep = PreparedRasterKeepCursorV1::default();
    loop {
        match packet.raster_keep_step(&mut keep) {
            PreparedRasterKeepStepV1::Pending => {}
            PreparedRasterKeepStepV1::Key(key) => gpu.publish_raster_ownership(witness, key).unwrap(),
            PreparedRasterKeepStepV1::Complete => break,
        }
    }
    gpu.seal_raster_ownership(witness).unwrap();
    for upload in 0..packet.uploads().len() {
        while !gpu.apply_prepared_upload_step(packet, upload, witness, witness).unwrap() {}
    }
    let mut cursor = gpu.begin_prepared_present(packet, witness).unwrap();
    while !gpu.prepared_present_step(packet, &mut cursor).unwrap() {}
    let mut readback = gpu.begin_prepared_readback(&cursor).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while !gpu.prepared_readback_step(&mut readback).unwrap() {
        assert!(std::time::Instant::now() < deadline, "readback completes");
        std::thread::yield_now();
    }
    let pixels = readback.take_rgba().unwrap();
    cursor.begin_close();
    while !cursor.close_step() {}
    pixels
}

/// 🧱️ Layers carry the space they were painted in, and closing returns to the enclosing one.
#[test]
fn layers_carry_the_space_they_were_painted_in() {
    let mut draw = DrawList::default();
    draw.begin_srgb_paint();
    draw.push_scissor(Rect::new(0.0, 0.0, CELL, CELL));
    draw.push_raster_quad("preview", [0.0, 0.0, CELL, CELL], [0.0, 0.0, 1.0, 1.0], 1.0);
    draw.pop_scissor();
    draw.end_srgb_paint();
    draw.push_solid([0.0, 0.0, CELL, CELL], Rgba::new(1.0, 1.0, 1.0, 1.0));
    let spaces: Vec<_> = draw.layers.iter().map(|layer| layer.space).collect();
    assert_eq!(spaces, [PaintSpace::Linear, PaintSpace::Srgb, PaintSpace::Srgb, PaintSpace::Srgb, PaintSpace::Linear]);
    assert_eq!(draw.layers[2].raster_instances.len(), 1);
    assert_eq!(draw.paint_space(), PaintSpace::Linear);
}

#[test]
fn translucent_paint_mixes_in_the_space_it_was_painted_in() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let (width, height) = ((cases.len() * 2) as f32 * CELL, 2.0 * CELL);
    let source = match semio_framework_async::block_on(GpuContext::headless(1, 1)) {
        Ok(gpu) => gpu,
        Err(error) => return assert!(error.starts_with("offscreen adapter:"), "{error}"),
    };
    let mut draw = DrawList::default();
    draw.set_screen_height(height);
    let mut probes = Vec::new();
    for (row, primitive) in [Primitive::Quad, Primitive::Triangles].into_iter().enumerate() {
        for (index, case) in cases.iter().enumerate() {
            for (side, key) in ["srgb", "linear"].into_iter().enumerate() {
                let Some(expected) = case[key].as_array() else { continue };
                let cell = [(index * 2 + side) as f32 * CELL, row as f32 * CELL, CELL, CELL];
                if key == "srgb" {
                    draw.begin_srgb_paint();
                }
                fill(&mut draw, primitive, cell, colour(&fixture["backdrop"], 1.0));
                let mark = case["group"].as_f64().map(|opacity| {
                    let bounds = Rect::new(cell[0], cell[1], cell[2], cell[3]);
                    draw.begin_scope(bounds, opacity as f32, CompositeScope { region: cell, blend: ScopeBlend::Normal, effect: None, revision: 0, settling: false })
                });
                for paint in case["paints"].as_array().unwrap() {
                    fill(&mut draw, primitive, cell, colour(&paint["color"], paint["alpha"].as_f64().unwrap()));
                }
                if let Some(mark) = mark {
                    draw.end_scope(mark);
                }
                if key == "srgb" {
                    draw.end_srgb_paint();
                }
                probes.push((format!("{} in {key}, row {row}", case["name"]), (cell[0] + CELL / 2.0) as usize, (cell[1] + CELL / 2.0) as usize, expected.clone()));
            }
        }
    }
    let packet = prepared(draw);
    let mut gpu = source.offscreen(width as u32, height as u32).unwrap();
    let pixels = rendered(&mut gpu, &packet);
    let tolerance = fixture["tolerance"].as_i64().unwrap();
    for (name, x, y, expected) in probes {
        let at = (y * width as usize + x) * 4;
        for channel in 0..3 {
            let (actual, wanted) = (i64::from(pixels[at + channel]), expected[channel].as_i64().unwrap());
            assert!((actual - wanted).abs() <= tolerance, "{name}: channel {channel} is {actual}, expected {wanted}");
        }
    }
}
