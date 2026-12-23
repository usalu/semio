//! 🧪️ The adjust fixture, window independence, parity with the pixel editor and a timed 4000×4000 run.
use super::*;
use semio_framework_pixels::editing::{source_over, PixelEditJob, PixelOperation};
use semio_framework_pixels::RasterImage;
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn bytes(value: &Value) -> Vec<u8> {
    let text = value.as_str().unwrap();
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap()).collect()
}

fn int(value: &Value) -> i64 {
    value.as_i64().unwrap()
}

fn pair(value: &Value) -> [i32; 2] {
    [int(&value[0]) as i32, int(&value[1]) as i32]
}

fn triple(value: &Value) -> [i32; 3] {
    [int(&value[0]) as i32, int(&value[1]) as i32, int(&value[2]) as i32]
}

fn channel(value: &Value) -> Channel {
    match value.as_str().unwrap() {
        "rgb" => Channel::Rgb,
        "red" => Channel::Red,
        "green" => Channel::Green,
        "blue" => Channel::Blue,
        other => panic!("channel {other}"),
    }
}

fn effect(value: &Value) -> Effect {
    match value["kind"].as_str().unwrap() {
        "levels" => Effect::Levels { channel: channel(&value["channel"]), input_black: int(&value["inputBlack"]) as u8, input_white: int(&value["inputWhite"]) as u8, gamma: int(&value["gamma"]) as u32, output_black: int(&value["outputBlack"]) as u8, output_white: int(&value["outputWhite"]) as u8 },
        "curves" => Effect::Curves { channel: channel(&value["channel"]), points: value["points"].as_array().unwrap().iter().map(|point| [int(&point[0]) as u8, int(&point[1]) as u8]).collect() },
        "hueSaturation" => Effect::HueSaturation { hue: int(&value["hue"]) as i32, saturation: int(&value["saturation"]) as i32, lightness: int(&value["lightness"]) as i32 },
        "colorBalance" => Effect::ColorBalance { shadows: triple(&value["shadows"]), midtones: triple(&value["midtones"]), highlights: triple(&value["highlights"]), preserve_luminosity: value["preserveLuminosity"].as_bool().unwrap() },
        "threshold" => Effect::Threshold { level: int(&value["level"]) as u8 },
        "posterize" => Effect::Posterize { levels: int(&value["levels"]) as u32 },
        "noise" => Effect::Noise { seed: int(&value["seed"]) as u32, amount: int(&value["amount"]) as u8, distribution: if value["distribution"] == "gaussian" { Distribution::Gaussian } else { Distribution::Uniform }, monochrome: value["monochrome"].as_bool().unwrap() },
        "gradient" => Effect::Gradient {
            shape: if value["shape"] == "radial" { Shape::Radial } else { Shape::Linear },
            start: pair(&value["start"]),
            end: pair(&value["end"]),
            stops: value["stops"].as_array().unwrap().iter().map(|stop| GradientStop { at: int(&stop["at"]) as u32, color: std::array::from_fn(|c| int(&stop["color"][c]) as u8) }).collect(),
            dither: value["dither"].as_bool().unwrap(),
            opacity: int(&value["opacity"]) as u8,
        },
        other => panic!("effect {other}"),
    }
}

fn retouch(value: &Value) -> Retouch {
    let range = || match value["range"].as_str().unwrap() {
        "shadows" => TonalRange::Shadows,
        "midtones" => TonalRange::Midtones,
        "highlights" => TonalRange::Highlights,
        _ => TonalRange::All,
    };
    match value["kind"].as_str().unwrap() {
        "clone" => Retouch::Clone { offset: pair(&value["offset"]) },
        "heal" => Retouch::Heal { offset: pair(&value["offset"]) },
        "smudge" => Retouch::Smudge,
        "dodge" => Retouch::Dodge { range: range() },
        "burn" => Retouch::Burn { range: range() },
        other => panic!("retouch {other}"),
    }
}

fn stroke(value: &Value) -> Stroke {
    Stroke { points: value["points"].as_array().unwrap().iter().map(pair).collect(), size: int(&value["size"]) as u32, hardness: int(&value["hardness"]) as u8, strength: int(&value["strength"]) as u8 }
}

fn cut<const N: usize>(pixels: &[u8], stride: u32, rect: Rect) -> Vec<u8> {
    (rect.y..rect.y + rect.height).flat_map(|y| pixels[(y * stride + rect.x) as usize * N..(y * stride + rect.x + rect.width) as usize * N].iter().copied()).collect()
}

fn paste(pixels: &mut [u8], stride: u32, rect: Rect, part: &[u8]) {
    for (row, y) in (rect.y..rect.y + rect.height).enumerate() {
        let (from, to) = (row * rect.width as usize * 4, (y * stride + rect.x) as usize * 4);
        pixels[to..to + rect.width as usize * 4].copy_from_slice(&part[from..from + rect.width as usize * 4]);
    }
}

fn windows(width: u32, height: u32, step: u32) -> Vec<Rect> {
    (0..height).step_by(step as usize).flat_map(|y| (0..width).step_by(step as usize).map(move |x| Rect { x, y, width: step.min(width - x), height: step.min(height - y) })).collect()
}

fn paint(retouch: Retouch, stroke: &Stroke, (width, height): (u32, u32), image: &[u8], step: u32) -> Vec<u8> {
    let mut out = image.to_vec();
    if retouch == Retouch::Smudge {
        let smudge = SmudgeStroke::new(stroke, (width, height)).unwrap();
        for index in 0..smudge.steps() {
            let Some(window) = smudge.window(index) else { continue };
            let mut part = cut::<4>(&out, width, window);
            smudge.apply(index, &mut part, None).unwrap();
            paste(&mut out, width, window, &part);
        }
        return out;
    }
    for rect in windows(width, height, step) {
        let reach = brush_reach(retouch, stroke.size, (width, height), rect);
        let source = match retouch {
            Retouch::Clone { offset } | Retouch::Heal { offset } => {
                let rect = reach;
                let [left, top, ..] = clone_source(rect, offset);
                let mut part = vec![0; (rect.width * rect.height * 4) as usize];
                for y in 0..i64::from(rect.height) {
                    for x in 0..i64::from(rect.width) {
                        let (sx, sy) = (left + x, top + y);
                        if sx >= 0 && sy >= 0 && sx < i64::from(width) && sy < i64::from(height) {
                            let (to, from) = ((y * i64::from(rect.width) + x) as usize * 4, (sy * i64::from(width) + sx) as usize * 4);
                            part[to..to + 4].copy_from_slice(&image[from..from + 4]);
                        }
                    }
                }
                Some(part)
            }
            _ => None,
        };
        let mut job = BrushJob::new(retouch, stroke, (width, height), BrushWindow { rect, pixels: cut::<4>(image, width, reach), source, selection: None }).unwrap();
        while !job.advance(31).done {}
        paste(&mut out, width, rect, &job.into_result().unwrap());
    }
    out
}

#[test]
fn effects_reproduce_the_fixture_window_by_window() {
    let fixture = fixture();
    let (width, height) = (int(&fixture["image"]["width"]) as u32, int(&fixture["image"]["height"]) as u32);
    let image = bytes(&fixture["image"]["pixels"]);
    let selection = bytes(&fixture["selection"]);
    let full = Rect { x: 0, y: 0, width, height };
    for item in fixture["effects"].as_array().unwrap() {
        let value = effect(&item["effect"]);
        let expected = bytes(&item["expected"]);
        assert_eq!(apply_effect(&value, full, image.clone(), None).unwrap(), expected, "{}", item["name"]);
        assert_eq!(apply_effect(&value, full, image.clone(), Some(selection.clone())).unwrap(), bytes(&item["selected"]), "{}", item["name"]);
        for step in [1, 5, 8] {
            let mut out = vec![0; image.len()];
            for rect in windows(width, height, step) {
                let mut job = EffectJob::new(&value, rect, cut::<4>(&image, width, rect), None).unwrap();
                while !job.advance(3).done {}
                paste(&mut out, width, rect, &job.into_result().unwrap());
            }
            assert_eq!(out, expected, "{} in windows of {step}", item["name"]);
        }
    }
}

#[test]
fn strokes_reproduce_the_fixture_window_by_window() {
    let fixture = fixture();
    let size = (int(&fixture["image"]["width"]) as u32, int(&fixture["image"]["height"]) as u32);
    let image = bytes(&fixture["image"]["pixels"]);
    for item in fixture["strokes"].as_array().unwrap() {
        for step in [64, 7, 3] {
            assert_eq!(paint(retouch(&item["retouch"]), &stroke(&item["stroke"]), size, &image, step), bytes(&item["expected"]), "{} in windows of {step}", item["name"]);
        }
    }
}

#[test]
fn a_heal_respects_the_selection_and_its_region_undoes_it() {
    let fixture = fixture();
    let (width, height) = (int(&fixture["image"]["width"]) as u32, int(&fixture["image"]["height"]) as u32);
    let image = bytes(&fixture["image"]["pixels"]);
    let selection = bytes(&fixture["selection"]);
    let case = &fixture["heal"];
    let item = fixture["strokes"].as_array().unwrap().iter().find(|item| item["name"] == case["stroke"]).unwrap();
    let (brush, path) = (retouch(&item["retouch"]), stroke(&item["stroke"]));
    let healed = bytes(&item["expected"]);
    let region = stroke_region(&path, width, height).unwrap().unwrap();
    assert_eq!([region.x, region.y, region.width, region.height].map(i64::from).to_vec(), case["region"].as_array().unwrap().iter().map(int).collect::<Vec<_>>());
    let previous = bytes(&case["previous"]);
    assert_eq!(cut::<4>(&image, width, region), previous);
    let mut undone = healed.clone();
    paste(&mut undone, width, region, &previous);
    assert_eq!(undone, image);
    let Retouch::Heal { offset } = brush else { panic!("heal") };
    let full = Rect { x: 0, y: 0, width, height };
    let [left, top, ..] = clone_source(full, offset);
    let mut source = vec![0; image.len()];
    for y in 0..i64::from(height) {
        for x in 0..i64::from(width) {
            let (sx, sy) = (left + x, top + y);
            if sx >= 0 && sy >= 0 && sx < i64::from(width) && sy < i64::from(height) {
                let (to, from) = ((y * i64::from(width) + x) as usize * 4, (sy * i64::from(width) + sx) as usize * 4);
                source[to..to + 4].copy_from_slice(&image[from..from + 4]);
            }
        }
    }
    let mut job = BrushJob::new(brush, &path, (width, height), BrushWindow { rect: full, pixels: image.clone(), source: Some(source), selection: Some(selection) }).unwrap();
    while !job.advance(1).done {}
    assert_eq!(job.into_result().unwrap(), bytes(&case["selected"]));
}

#[test]
fn refusals_name_the_broken_value() {
    let full = Rect { x: 0, y: 0, width: 1, height: 1 };
    assert!(matches!(apply_effect(&Effect::Posterize { levels: 1 }, full, vec![0; 4], None), Err(AdjustError::Parameter(_))));
    assert_eq!(apply_effect(&Effect::Threshold { level: 1 }, full, vec![0; 3], None), Err(AdjustError::Samples));
    assert_eq!(EffectJob::new(&Effect::Threshold { level: 1 }, full, vec![0; 4], None).unwrap().into_result(), Err(AdjustError::Unfinished));
}

#[test]
fn posterize_and_gradient_compositing_give_the_pixel_editors_bytes() {
    let ramp: Vec<u8> = (0..1024).map(|at| if at % 4 == 3 { 255 } else { (at / 4) as u8 }).collect();
    for levels in 2..=256 {
        let mut job = PixelEditJob::new(RasterImage { width: 256, height: 1, pixels: ramp.clone() }, PixelOperation::Posterize(levels), None).unwrap();
        while !job.advance(256).unwrap().done {}
        assert_eq!(apply_effect(&Effect::Posterize { levels: levels.into() }, Rect { x: 0, y: 0, width: 256, height: 1 }, ramp.clone(), None).unwrap(), job.into_result().unwrap().pixels);
    }
    for alpha in [0, 1, 127, 254, 255] {
        for under in [0, 3, 128, 255] {
            let color = [200, 40, 90, alpha];
            let effect = Effect::Gradient { shape: Shape::Linear, start: [0, 0], end: [1, 0], stops: vec![GradientStop { at: 0, color }, GradientStop { at: 65_536, color }], dither: false, opacity: 255 };
            let before = [10, 220, 30, under];
            let after = apply_effect(&effect, Rect { x: 0, y: 0, width: 1, height: 1 }, before.to_vec(), None).unwrap();
            assert_eq!(after, source_over(before, if alpha == 0 { [0; 4] } else { color }, 1.0));
        }
    }
}

#[test]
#[ignore = "timed: run with --ignored --nocapture in release"]
fn a_4000_by_4000_image_runs_every_effect_window_by_window() {
    let fixture = fixture();
    let rects = tile_windows(Rect { x: 0, y: 0, width: 4000, height: 4000 });
    let tile: Vec<u8> = (0..128 * 128 * 4).map(|at: u32| (at.wrapping_mul(0x9e37_79b1) >> 24) as u8).collect();
    for item in fixture["effects"].as_array().unwrap() {
        let value = effect(&item["effect"]);
        let started = std::time::Instant::now();
        let pixels: usize = rects.iter().map(|&rect| apply_effect(&value, rect, tile[..(rect.width * rect.height * 4) as usize].to_vec(), None).unwrap().len() / 4).sum();
        assert_eq!(pixels, 16_000_000);
        eprintln!("{}: {} ms", item["name"], started.elapsed().as_millis());
    }
}
