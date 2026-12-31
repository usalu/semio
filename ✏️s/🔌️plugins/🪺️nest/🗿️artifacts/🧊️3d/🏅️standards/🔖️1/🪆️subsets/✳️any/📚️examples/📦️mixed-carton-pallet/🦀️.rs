//! 📦️ Example `mixed-carton-pallet` — 26 cartons of four sizes on a euro pallet. The four large cartons are pinned as the
//! first layer; the rest is left for the solver. Glassware cartons carry nothing.

use crate::schema::snapshot::{Balance, Color, Container3d, ContainerShape3d, LoadingSide, Nest3dSnapshot, Objective3d, Part3d, Placement3d, Pose3d, Rules3d, Shape3d};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "mixed-carton-pallet";
pub const ICON: &str = "package";
pub const SEED: u64 = 7;

pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Mixed Carton Pallet", "Mischpalette mit Kartons")
}

pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/📦️mixed-carton-pallet/🗣️.dsl.semio");

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}

fn carton(id: &str, label: &str, size: [f64; 3], quantity: u32, mass: f64, max_load: Option<f64>, color: [u8; 3]) -> Part3d {
    Part3d { id: id.into(), label: Some(label.into()), shape: Shape3d::Box { width: size[0], depth: size[1], height: size[2] }, quantity, mass, stackable: max_load.is_some(), max_load, fragile: max_load.is_none(), color: Some(Color { r: color[0], g: color[1], b: color[2], a: 255 }), ..Default::default() }
}

/// 📦️ The authored problem.
pub fn snapshot() -> Nest3dSnapshot {
    Nest3dSnapshot {
        parts: vec![
            carton("carton-fragile", "Glassware carton", [400.0, 400.0, 200.0], 2, 3.0, None, [214, 92, 76]),
            carton("carton-large", "Large carton", [600.0, 400.0, 300.0], 4, 12.0, Some(60.0), [166, 124, 82]),
            carton("carton-medium", "Medium carton", [400.0, 300.0, 250.0], 8, 6.0, Some(30.0), [196, 160, 110]),
            carton("carton-small", "Small carton", [300.0, 200.0, 150.0], 12, 2.5, Some(12.0), [222, 196, 150]),
        ],
        containers: vec![Container3d { id: "euro-pallet".into(), label: Some("Euro pallet 1200 x 800".into()), shape: ContainerShape3d::Box { width: 1200.0, depth: 800.0, height: 1500.0 }, quantity: 1, max_mass: Some(1000.0), loading_side: LoadingSide::Top, ..Default::default() }],
        rules: Rules3d { objective: Objective3d::MinimiseExtent, balance: Some(Balance { max_offset_x: 100.0, max_offset_y: 75.0 }), seed: SEED, ..Default::default() },
        waiting_reservations: Vec::new(),
        placements: (0..4u32).map(|copy| Placement3d { part_id: "carton-large".into(), copy, container_id: "euro-pallet".into(), container_copy: 0, pose: Pose3d { x: 600.0 * f64::from(copy % 2), y: 400.0 * f64::from(copy / 2), ..Default::default() }, pinned: true }).collect(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod tests;
