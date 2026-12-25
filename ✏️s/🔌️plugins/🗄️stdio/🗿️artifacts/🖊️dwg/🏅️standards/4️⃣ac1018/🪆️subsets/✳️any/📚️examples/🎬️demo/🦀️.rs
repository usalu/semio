//! 📚️ The teaching drawing of `stdio.dwg`: a one-room floor plan with a wall outline, a door swing, windows, a table and labels,
//! each family on its own layer.

use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::{DwgColor, DwgDrawing, DwgEntity, DwgGeometry, DwgLayer};
use semio_s_artifact_stdio_dwg_snapshot::standards::v_ac1024::subsets::any::schema::snapshot::DwgSnapshot;
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;
use store::snapshot::ArtifactDsl;

pub const ID: &str = "demo";
pub const ICON: &str = "file";

pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Teaching Plan", "Übungsgrundriss")
}

/// 🏠️ The room: walls, door, windows, furniture and labels.
pub fn drawing() -> DwgDrawing {
    let layers = [("0", 7), ("Walls", 7), ("Doors", 1), ("Windows", 5), ("Furniture", 3), ("Text", 2)];
    let mut drawing = DwgDrawing { layers: layers.map(|(name, color)| DwgLayer { name: name.into(), color }).to_vec(), ..DwgDrawing::default() };
    let mut add = |layer: usize, geometry: DwgGeometry| drawing.entities.push(DwgEntity { layer, color: DwgColor::ByLayer, geometry });
    let outline = |vertices: Vec<[f64; 2]>, closed: bool| DwgGeometry::LwPolyline { closed, elevation: 0.0, bulges: vec![0.0; vertices.len()], vertices };
    let line = |from: [f64; 2], to: [f64; 2]| DwgGeometry::Line { start: [from[0], from[1], 0.0], end: [to[0], to[1], 0.0] };
    add(1, outline(vec![[0.0, 0.0], [600.0, 0.0], [600.0, 400.0], [0.0, 400.0]], true));
    add(1, outline(vec![[24.0, 24.0], [576.0, 24.0], [576.0, 376.0], [24.0, 376.0]], true));
    add(2, line([80.0, 24.0], [80.0, 114.0]));
    add(2, DwgGeometry::Arc { center: [80.0, 24.0, 0.0], radius: 90.0, start_angle: 0.0, end_angle: std::f64::consts::FRAC_PI_2, normal: [0.0, 0.0, 1.0] });
    for x in [200.0, 380.0] {
        add(3, outline(vec![[x, 376.0], [x + 120.0, 376.0], [x + 120.0, 400.0], [x, 400.0]], true));
        add(3, line([x, 388.0], [x + 120.0, 388.0]));
    }
    add(4, outline(vec![[260.0, 150.0], [420.0, 150.0], [420.0, 250.0], [260.0, 250.0]], true));
    for center in [[300.0, 120.0], [380.0, 120.0], [300.0, 280.0], [380.0, 280.0]] {
        add(4, DwgGeometry::Circle { center: [center[0], center[1], 0.0], radius: 20.0, normal: [0.0, 0.0, 1.0] });
    }
    add(5, DwgGeometry::Text { at: [40.0, 340.0, 0.0], height: 22.0, rotation: 0.0, content: "Room 1".into() });
    add(5, DwgGeometry::Text { at: [40.0, 310.0, 0.0], height: 14.0, rotation: 0.0, content: "24.0 m2".into() });
    drawing.recompute_extents();
    drawing
}

/// 📸️ The teaching drawing as a new AC1024 document.
pub fn snapshot() -> DwgSnapshot {
    DwgSnapshot::from_drawing(&drawing()).expect("the teaching plan is a valid drawing")
}

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), snapshot().print_dsl(), ICON)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
