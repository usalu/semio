//! 🧪️ Laws of the selection transform: the neutral rows Sharp checks, the identity and the empty selection.

use super::*;
use crate::controls::{filter, RasterTransformControls};
use serde_json::Value;

fn controls(row: &Value) -> RasterTransformControls {
    semio_framework_pack_json::from_json_str(&row["controls"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the controls decode")
}

#[test]
fn the_lift_and_drop_answers_the_rows_sharp_checks() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).expect("the fixture parses");
    let side = |name: &str| fixture[name].as_u64().expect("a side") as u32;
    let (width, height) = (side("width"), side("height"));
    for row in fixture["cases"].as_array().expect("rows") {
        let name = row["name"].as_str().expect("a name");
        let number = |key: &str| row["region"][key].as_u64().expect("a region") as u32;
        let (left, top, across, down) = (number("x"), number("y"), number("width"), number("height"));
        let pixels: Vec<u8> = (0..height).flat_map(|y| (0..width).flat_map(move |x| [(x * 30) as u8, (y * 30) as u8, ((x + y) * 10) as u8, 255])).collect();
        let covered = |x: u32, y: u32| x >= left && y >= top && x < left + across && y < top + down;
        let coverage: Vec<u8> = (0..height).flat_map(|y| (0..width).map(move |x| if covered(x, y) { 255 } else { 0 })).collect();
        let matrix = controls(row).matrix().expect("an invertible matrix");
        let mut lift = LiftedTransform::new(pixels, width, height, coverage, matrix, filter(row["filter"].as_str().expect("a filter")).expect("a known filter"), false).expect("the lift starts");
        let mut steps = 0;
        while !lift.step(5).expect("a step") {
            steps += 1;
            assert!(steps < 1_000, "{name} never finishes");
        }
        let (result, whole, moved) = lift.finish().expect("the drop");
        assert_eq!(result.len(), whole.width as usize * whole.height as usize * 4, "{name}");
        let turned = |x: u32, y: u32| -> (u32, u32) {
            let flags = controls(row);
            let (mut u, mut v) = (x, y);
            if flags.flip_horizontal {
                u = across - 1 - u;
            }
            if flags.flip_vertical {
                v = down - 1 - v;
            }
            if flags.rotation_degrees == 90.0 {
                (u, v) = (down - 1 - v, u);
            }
            (u, v)
        };
        let mut expected = vec![0u8; result.len()];
        let mut selected = vec![0u8; moved.len()];
        let mut put = |x: i64, y: i64, pixel: [u8; 4]| {
            let at = ((y - i64::from(whole.y)) * i64::from(whole.width) + x - i64::from(whole.x)) as usize * 4;
            expected[at..at + 4].copy_from_slice(&pixel);
        };
        let source = |x: u32, y: u32| [(x * 30) as u8, (y * 30) as u8, ((x + y) * 10) as u8, 255];
        for y in 0..height {
            for x in 0..width {
                if !covered(x, y) {
                    put(i64::from(x), i64::from(y), source(x, y));
                }
            }
        }
        let flags = controls(row);
        let scale = flags.scale_x as u32;
        for y in 0..down {
            for x in 0..across {
                let (u, v) = turned(x, y);
                for down_step in 0..scale {
                    for across_step in 0..scale {
                        let (to_x, to_y) = (i64::from(left) + flags.translate_x as i64 + i64::from(u * scale + across_step), i64::from(top) + flags.translate_y as i64 + i64::from(v * scale + down_step));
                        put(to_x, to_y, source(left + x, top + y));
                        selected[((to_y - i64::from(whole.y)) * i64::from(whole.width) + to_x - i64::from(whole.x)) as usize] = 255;
                    }
                }
            }
        }
        assert_eq!(result, expected, "{name}");
        assert_eq!(moved, selected, "{name}: the selection follows the pixels");
    }
}

#[test]
fn a_transform_that_moves_nothing_and_a_selection_that_holds_nothing_do_not_start() {
    let command = TransformSelection { layer_id: "ink".into(), target: "pixels".into(), controls: RasterTransformControls::default(), filter: "bilinear".into() };
    assert!(SelectionTransform::from_command(&command).expect("the identity is accepted").is_none());
    assert!(SelectionTransform::from_command(&TransformSelection { filter: "cubic".into(), ..command }).is_err());
    let nearest = filter("nearest").expect("a known filter");
    assert_eq!(LiftedTransform::new(vec![0; 16], 2, 2, vec![0; 4], [1.0, 0.0, 0.0, 1.0, 1.0, 0.0], nearest, false).err(), Some("raster.selection.empty"));
}

#[test]
fn coverage_becomes_runs_of_equal_value_across_rows() {
    let runs: Vec<(u32, u32, u32)> = coverage_spans(&[0, 255, 255, 128, 128, 0, 0, 255]).iter().map(|span| (span.start, span.length, span.coverage)).collect();
    assert_eq!(runs, [(1, 2, 255), (3, 2, 128), (7, 1, 255)]);
}
