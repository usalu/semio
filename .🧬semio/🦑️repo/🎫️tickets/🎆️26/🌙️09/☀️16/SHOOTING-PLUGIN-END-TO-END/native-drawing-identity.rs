//! 🧬️ Draws every scene of a folder in many styles; appended to the harness of `native-svg-export-isolation.py`.
//! `DRAWING_SCENES` is the folder of `drawing-scenes-json.ts`, `DRAWING_OUT` receives the SVG files.

use crate::svg::tests::{mesh_asset, render};
use serde_json::{json, Value};

#[test]
#[ignore = "writes drawings"]
fn draw_scenes() {
    let folder = |name: &str| std::path::PathBuf::from(std::env::var(name).expect("folder"));
    let (scenes, out) = (folder("DRAWING_SCENES"), folder("DRAWING_OUT"));
    std::fs::create_dir_all(&out).expect("output folder");
    let mut names: Vec<_> = std::fs::read_dir(scenes).expect("scenes").map(|entry| entry.expect("scene").path()).collect();
    names.sort();
    let mut generation = 0x4944_0000;
    for path in names {
        let name = path.file_stem().expect("name").to_string_lossy().into_owned();
        let scene: Value = serde_json::from_slice(&std::fs::read(&path).expect("scene")).expect("scene JSON");
        let center: [f64; 3] = std::array::from_fn(|axis| scene["center"][axis].as_f64().expect("center"));
        let radius = scene["radius"].as_f64().expect("radius");
        let styles = [
            ("shaded", json!({}), None),
            ("flat", json!({"fillStyle": "flat", "hiddenLines": true, "outlineLines": true}), None),
            ("tones", json!({"fillStyle": "tones", "fillTones": 4, "visibleLines": false}), None),
            ("eased", json!({"lineEasing": 3, "intersectionLines": false, "creaseAngle": 60, "outlineLines": true, "fill": false}), None),
            ("cut-solid", json!({}), Some("solid")),
            ("cut-cross", json!({}), Some("cross")),
        ];
        for projection in ["orthographic", "perspective"] {
            for (style, drawing, hatch) in &styles {
                if name.ends_with("100000") && (projection == "perspective") != (*style == "flat") {
                    continue;
                }
                let away = [1.0, 0.7, 0.5].map(|value: f64| value / (1.0_f64 + 0.49 + 0.25).sqrt() * radius * if projection == "perspective" { 1.9 } else { 3.0 });
                let mut request = json!({
                    "assetUrl": "x.glb", "format": "svg", "width": 800, "height": 600, "background": "#ffffff",
                    "camera": {"projection": projection, "position": [center[0] + away[0], center[1] + away[1], center[2] + away[2]], "target": center, "up": [0, 0, 1], "zoom": 300.0 / radius, "fov": 45},
                    "lights": {"ambientIntensity": 0.5, "ambientColor": "#ffffff", "sunAzimuth": 30, "sunElevation": 45, "sunIntensity": 0.8, "sunColor": "#ffffff"},
                    "drawing": drawing,
                });
                if let Some(hatch) = hatch {
                    request["section"] = json!({"origin": [center[0], center[1], center[2] + radius * 0.071], "normal": [0.02, 0.01, 1], "hatch": hatch});
                }
                generation += 1;
                std::fs::write(out.join(format!("{name}-{projection}-{style}.svg")), render(&request.to_string(), mesh_asset(generation, &scene["mesh"], 0))).expect("drawing");
            }
        }
    }
}
