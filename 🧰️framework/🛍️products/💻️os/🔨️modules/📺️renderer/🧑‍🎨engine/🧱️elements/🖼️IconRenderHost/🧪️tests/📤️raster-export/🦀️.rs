use super::{raster_plan, without_mesh_edges, IconRasterComposite, IconRasterPlan, SAMPLE_OFFSETS};
use serde_json::{json, Value};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📤️raster-export/🔣️.json")).unwrap()
}

fn plan(surfaces: bool, background: Option<[u8; 4]>, ellipse: bool) -> IconRasterPlan {
    IconRasterPlan { vector_request: String::new(), surfaces, surface_opacity: 1.0, background, ellipse }
}

fn composite(plan: &IconRasterPlan, svg: &str, width: u32, height: u32, samples: &[Vec<u8>]) -> Vec<u8> {
    let mut composite = IconRasterComposite::new(plan, svg.as_bytes().to_vec(), width, height);
    let empty = vec![0; width as usize * height as usize * 4];
    let mut sample = 0;
    while composite.needs_sample() {
        while !composite.accumulate(samples.get(sample).unwrap_or(&empty)).unwrap() {}
        sample += 1;
    }
    while !composite.composite().unwrap() {}
    let rgba = composite.take_rgba().unwrap();
    while !composite.close_step() {}
    assert_eq!(rgba.len(), width as usize * height as usize * 4);
    rgba
}

fn pixel(rgba: &[u8], width: u32, x: u64, y: u64) -> &[u8] {
    let offset = (y as usize * width as usize + x as usize) * 4;
    &rgba[offset..offset + 4]
}

fn blank(width: u32, height: u32) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\"/>")
}

#[test]
fn raster_plans_split_vector_and_surface_layers() {
    let fixture = fixture();
    assert_eq!(json!(SAMPLE_OFFSETS), fixture["sampleOffsets"]);
    for row in fixture["plans"].as_array().unwrap() {
        let name = row["name"].as_str().unwrap();
        let plan = raster_plan(&row["request"].to_string()).unwrap();
        assert_eq!(plan.surfaces, row["surfaces"].as_bool().unwrap(), "{name}");
        assert_eq!(f64::from(plan.surface_opacity), row["opacity"].as_f64().unwrap(), "{name}");
        assert_eq!(json!(plan.background), row["background"], "{name}");
        assert_eq!(plan.ellipse, row["ellipse"].as_bool().unwrap(), "{name}");
        let vector: Value = serde_json::from_str(&plan.vector_request).unwrap();
        assert_eq!(vector["format"], "svg", "{name}");
        assert_eq!(vector["drawing"]["background"], false, "{name}");
        assert_eq!(vector["drawing"]["fill"].as_bool().unwrap_or(true), row["vectorFill"].as_bool().unwrap(), "{name}");
        assert!(vector.get("shape").is_none(), "{name}");
    }
}

#[test]
fn raster_lines_land_on_their_projected_pixels_at_odd_and_even_sizes() {
    for row in fixture()["drawings"].as_array().unwrap() {
        let (width, height) = (row["width"].as_u64().unwrap() as u32, row["height"].as_u64().unwrap() as u32);
        let rgba = composite(&plan(false, None, false), row["svg"].as_str().unwrap(), width, height, &[]);
        for probe in row["probes"].as_array().unwrap() {
            let found = pixel(&rgba, width, probe["at"][0].as_u64().unwrap(), probe["at"][1].as_u64().unwrap());
            assert!(found[3].abs_diff(probe["alpha"].as_u64().unwrap() as u8) <= 1, "{} {probe} {found:?}", row["name"]);
        }
        let region: Vec<u64> = row["diagonal"]["region"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()).collect();
        let ink: f64 = (region[1]..region[3].min(u64::from(height))).flat_map(|y| (region[0]..region[2]).map(move |x| (x, y))).map(|(x, y)| f64::from(pixel(&rgba, width, x, y)[3]) / 255.0).sum();
        assert!((ink - row["diagonal"]["ink"].as_f64().unwrap()).abs() <= row["diagonal"]["tolerance"].as_f64().unwrap(), "{} diagonal ink {ink}", row["name"]);
    }
}

#[test]
fn raster_surface_samples_average_in_linear_light() {
    for row in fixture()["surfaces"].as_array().unwrap() {
        let samples: Vec<Vec<u8>> = row["samples"].as_array().unwrap().iter().map(|sample| sample.as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as u8).collect()).collect();
        let rgba = composite(&plan(true, None, false), &blank(1, 1), 1, 1, &samples);
        for (found, expected) in rgba.iter().zip(row["rgba"].as_array().unwrap()) {
            assert!(found.abs_diff(expected.as_u64().unwrap() as u8) <= 1, "{} {rgba:?}", row["name"]);
        }
    }
}

#[test]
fn raster_background_ellipse_and_transparency_cover_every_band() {
    let (width, height) = (301, 1001);
    let transparent = composite(&plan(false, None, false), &blank(width, height), width, height, &[]);
    assert!(transparent.iter().all(|byte| *byte == 0));
    let filled = composite(&plan(false, Some([16, 32, 48, 255]), true), &blank(width, height), width, height, &[]);
    assert_eq!(pixel(&filled, width, 0, 0), [0, 0, 0, 0]);
    assert_eq!(pixel(&filled, width, 150, 500), [16, 32, 48, 255]);
    assert_eq!(pixel(&filled, width, 150, 0)[..3], [16, 32, 48]);
    let covered = filled.chunks_exact(4).map(|pixel| f64::from(pixel[3]) / 255.0).sum::<f64>();
    let area = std::f64::consts::PI * f64::from(width) * f64::from(height) / 4.0;
    assert!((covered - area).abs() / area < 0.001, "{covered} {area}");
}

#[test]
fn raster_surface_pass_draws_no_mesh_edges() {
    let environment = without_mesh_edges(&json!({ "material": { "color": "#fff", "stroke": "#000000" }, "sun": {} }).to_string());
    assert_eq!(serde_json::from_str::<Value>(&environment).unwrap(), json!({ "material": { "color": "#fff", "stroke": "none" }, "sun": {} }));
}
