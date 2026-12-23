//! 🧪️ Every fixture obeys the shared card laws; the areas are checked against their closed forms.

use super::*;
use laws::{check_case, check_entry, rasterize, svg, BoxServices};

#[test]
fn shapes_obey_the_card_laws() {
    check_entry(&ENTRY);
    for (name, content) in CardContent::parse(include_str!("../🧫️fixtures/🔣️cases.json").trim()).unwrap().iter() {
        let CardValue::Text(content) = content else { panic!("{name}") };
        let drawing = check_case(&ENTRY, [160.0, 120.0], content, None, &BoxServices, 0.0);
        if let Some(folder) = std::env::var_os("SEMIO_CARD_SVG") {
            std::fs::write(std::path::Path::new(&folder).join(format!("shape {name}.svg")), svg(&drawing)).unwrap();
        }
    }
}

#[test]
fn areas_match_their_closed_forms() {
    for (shape, expected) in [("ellipse", PI / 4.0), ("rectangle", 1.0), ("polygon", 6.0 * (TAU / 6.0).sin() / 8.0), ("star", 6.0 * 0.4 * (TAU / 12.0).sin() / 4.0)] {
        let content = format!("{{\"corners\":6,\"fill\":\"#000000ff\",\"shape\":\"{shape}\",\"strokeWidth\":0}}");
        let raster = rasterize(&check_case(&ENTRY, [100.0, 100.0], &content, None, &BoxServices, 0.0), 100);
        let area = 1.0 - f64::from(raster.iter().sum::<f32>()) / raster.len() as f64;
        assert!((area - expected).abs() < 0.004, "{shape}: {area} {expected}");
    }
}
