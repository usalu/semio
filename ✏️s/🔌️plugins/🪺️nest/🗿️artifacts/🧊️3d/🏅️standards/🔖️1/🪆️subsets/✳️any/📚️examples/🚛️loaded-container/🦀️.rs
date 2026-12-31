//! 🚛️ Example `loaded-container-unload-order` — a 20 ft container loaded for three stops and opened at +x. What is
//! unloaded first stands next to the door, so the plan keeps last-in first-out order.

use crate::schema::snapshot::{Color, Container3d, ContainerShape3d, LoadingSide, Nest3dSnapshot, Objective3d, Part3d, Placement3d, Pose3d, Rules3d, Shape3d};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "loaded-container-unload-order";
pub const ICON: &str = "truck";
pub const SEED: u64 = 11;

pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Loaded Container With Unload Order", "Beladener Container mit Entladereihenfolge")
}

pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/🚛️loaded-container/🗣️.dsl.semio");

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}

fn cargo(stop: u32, kind: &str, label: &str, size: [f64; 3], quantity: u32, mass: f64, max_load: f64, color: [u8; 3]) -> Part3d {
    Part3d { id: format!("stop-{stop}-{kind}"), label: Some(label.into()), shape: Shape3d::Box { width: size[0], depth: size[1], height: size[2] }, quantity, mass, stackable: true, max_load: Some(max_load), group: Some(format!("stop-{stop}")), unload_order: Some(stop), color: Some(Color { r: color[0], g: color[1], b: color[2], a: 255 }), ..Default::default() }
}

/// 🧱️ A block of copies at `x`, filled along y and then z.
fn block(part_id: &str, quantity: u32, x: f64, across: u32, width: f64, height: f64) -> impl Iterator<Item = Placement3d> + '_ {
    (0..quantity).map(move |copy| Placement3d { part_id: part_id.into(), copy, container_id: "container-20ft".into(), container_copy: 0, pose: Pose3d { x, y: width * f64::from(copy % across), z: height * f64::from(copy / across), ..Default::default() }, pinned: false })
}

/// 📦️ The authored problem and its complete loading plan.
pub fn snapshot() -> Nest3dSnapshot {
    Nest3dSnapshot {
        parts: vec![
            cargo(1, "parcel", "Parcels for the first stop", [600.0, 500.0, 400.0], 8, 18.0, 40.0, [76, 140, 196]),
            cargo(2, "pallet", "Pallets for the second stop", [1200.0, 1000.0, 1100.0], 4, 420.0, 600.0, [110, 170, 96]),
            cargo(3, "crate", "Crates for the third stop", [1200.0, 800.0, 1000.0], 4, 550.0, 800.0, [180, 132, 84]),
        ],
        containers: vec![Container3d { id: "container-20ft".into(), label: Some("20 ft container".into()), shape: ContainerShape3d::Box { width: 5898.0, depth: 2352.0, height: 2393.0 }, quantity: 1, cost: 950.0, max_mass: Some(21700.0), loading_side: LoadingSide::PlusX, ..Default::default() }],
        rules: Rules3d { objective: Objective3d::MinimiseCount, min_support_ratio: 0.75, lifo_unload: true, seed: SEED, ..Default::default() },
        waiting_reservations: Vec::new(),
        placements: block("stop-1-parcel", 8, 2400.0, 4, 500.0, 400.0).chain(block("stop-2-pallet", 4, 1200.0, 2, 1000.0, 1100.0)).chain(block("stop-3-crate", 4, 0.0, 2, 800.0, 1000.0)).collect(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod tests;
