//! 🖨️ Example `additive-build-volume` — irregular powder-bed parts as inline meshes: an L bracket, a hexagonal spacer, a
//! pyramid, a star and a wedge. No gravity; parts may nest into each other's cavities with 2 mm between them.

use crate::schema::snapshot::{Color, Container3d, ContainerShape3d, LoadingSide, Nest3dSnapshot, Objective3d, Orientation3d, Part3d, Placement3d, Pose3d, Rules3d, Shape3d};
use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "additive-build-volume";
pub const ICON: &str = "printer";
pub const SEED: u64 = 23;

pub fn label() -> LocalizedLabel {
    LocalizedLabel::native("Additive Build Volume", "Bauraum für additive Fertigung")
}

pub const PRIMARY_TEXT: &str = include_str!("🖼️assets/🖨️additive-build-volume/🗣️.dsl.semio");

pub fn source() -> ExampleSource {
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}

/// 🧊️ A closed prism over a counter-clockwise outline whose floor is triangulated by `cap`.
fn prism(outline: &[[f64; 2]], cap: &[[u32; 3]], height: f64) -> Shape3d {
    let n = outline.len() as u32;
    let positions = [0.0, height].iter().flat_map(|z| outline.iter().flat_map(move |p| [p[0], p[1], *z])).collect();
    let floor = cap.iter().flat_map(|t| [t[0], t[2], t[1]]);
    let roof = cap.iter().flat_map(|t| t.map(|i| i + n));
    let sides = (0..n).flat_map(|i| {
        let j = (i + 1) % n;
        [i, j, n + j, i, n + j, n + i]
    });
    Shape3d::Mesh { positions, indices: floor.chain(roof).chain(sides).collect() }
}

fn pyramid(side: f64, height: f64) -> Shape3d {
    let half = side / 2.0;
    Shape3d::Mesh { positions: vec![0.0, 0.0, 0.0, side, 0.0, 0.0, side, side, 0.0, 0.0, side, 0.0, half, half, height], indices: vec![0, 2, 1, 0, 3, 2, 0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4] }
}

fn printed(id: &str, label: &str, shape: Shape3d, quantity: u32, mass: f64, orientation: Orientation3d, color: [u8; 3]) -> Part3d {
    Part3d { id: id.into(), label: Some(label.into()), shape, quantity, mass, orientation, stackable: true, material: Some("PA12".into()), color: Some(Color { r: color[0], g: color[1], b: color[2], a: 255 }), ..Default::default() }
}

/// 📦️ The authored problem with one copy of each part already placed.
pub fn snapshot() -> Nest3dSnapshot {
    let fan: &[[u32; 3]] = &[[0, 1, 2], [0, 2, 3], [0, 3, 4], [0, 4, 5]];
    let flip = Orientation3d::List { quaternions: vec![vec![0.0, 0.0, 0.0, 1.0], vec![1.0, 0.0, 0.0, 0.0]] };
    Nest3dSnapshot {
        parts: vec![
            printed("bracket", "Angle bracket", prism(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0], [10.0, 10.0], [10.0, 30.0], [0.0, 30.0]], fan, 12.0), 6, 0.011, Orientation3d::Free, [120, 130, 150]),
            printed("hex-spacer", "Hexagonal spacer", prism(&[[5.0, 0.0], [15.0, 0.0], [20.0, 9.0], [15.0, 18.0], [5.0, 18.0], [0.0, 9.0]], fan, 8.0), 10, 0.0022, Orientation3d::Quarter, [230, 170, 60]),
            printed("pyramid", "Pyramid", pyramid(20.0, 25.0), 4, 0.0034, flip, [90, 170, 150]),
            printed("star", "Four-point star", prism(&[[15.0, 0.0], [20.0, 10.0], [30.0, 15.0], [20.0, 20.0], [15.0, 30.0], [10.0, 20.0], [0.0, 15.0], [10.0, 10.0]], &[[7, 0, 1], [1, 2, 3], [3, 4, 5], [5, 6, 7], [7, 1, 3], [7, 3, 5]], 6.0), 5, 0.0018, Orientation3d::Free, [200, 90, 150]),
            printed("wedge", "Wedge", prism(&[[0.0, 0.0], [30.0, 0.0], [0.0, 20.0]], &[[0, 1, 2]], 15.0), 8, 0.0046, Orientation3d::Free, [100, 160, 90]),
        ],
        containers: vec![Container3d { id: "build-volume".into(), label: Some("Build volume 220 x 220 x 250".into()), shape: ContainerShape3d::Box { width: 220.0, depth: 220.0, height: 250.0 }, quantity: 1, wall_clearance: 5.0, loading_side: LoadingSide::Top, ..Default::default() }],
        rules: Rules3d { clearance: 2.0, objective: Objective3d::MinimiseExtent, min_support_ratio: 0.0, gravity: false, no_interlocking: true, cavity_nesting: true, seed: SEED, ..Default::default() },
        waiting_reservations: Vec::new(),
        placements: [("bracket", 5.0), ("hex-spacer", 55.0), ("pyramid", 85.0), ("star", 115.0), ("wedge", 155.0)]
            .into_iter()
            .map(|(part_id, x)| Placement3d { part_id: part_id.into(), copy: 0, container_id: "build-volume".into(), container_copy: 0, pose: Pose3d { x, y: 5.0, z: 5.0, ..Default::default() }, pinned: false })
            .collect(),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🧩️example/🦀️.rs"]
mod tests;
