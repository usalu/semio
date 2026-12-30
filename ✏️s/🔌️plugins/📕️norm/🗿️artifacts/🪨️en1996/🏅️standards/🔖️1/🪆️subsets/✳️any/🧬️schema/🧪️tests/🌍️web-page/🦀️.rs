//! 🌍️ The example the web page opens and the three edits of its check list, shared by the tests of the report and of the scene.

use semio_s_artifact_norm_en1996_model::{ChaseKind, En1996Snapshot, WallChase, WallOpening};

/// ✏️ What a visitor enters, as a field path, and the edit itself.
pub type Edit = (&'static str, fn(&mut En1996Snapshot));

/// ✏️ A thinner wall, a load further from the wall axis and the opening the row "Add an opening" inserts.
pub const EDITS: [Edit; 3] = [
    ("walls[id=wall-north].thicknessM = 0.115", |d| d.walls[0].thickness_m = 0.115),
    ("walls[id=wall-north].eccentricityTopM = 0.15", |d| d.walls[0].eccentricity_top_m = 0.15),
    ("walls[id=wall-north].openings + o1", |d| d.walls[0].openings.push(WallOpening { id: "o1".into(), width_m: 0.9, height_m: 2.1, sill_height_m: 0.0, position_m: 0.5 })),
];

/// 📂️ The stored example `loadbearing-wall`: the clay wall with one chase and no design case.
pub fn opened() -> En1996Snapshot {
    let chase = WallChase { id: "chase-1".into(), wall_id: "wall-north".into(), kind: ChaseKind::Vertical, x_m: 3.0, y_m: 0.4, width_m: 0.05, length_m: 1.2, depth_m: 0.02 };
    En1996Snapshot { cases: vec![], chases: vec![chase], ..En1996Snapshot::compliant_clay_wall() }
}

pub fn edited(edit: usize) -> En1996Snapshot {
    let mut document = opened();
    EDITS[edit].1(&mut document);
    document
}
