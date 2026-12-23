//! 🧱️ The low-poly examples: each is a small language-neutral scene description (shapes, colours, transforms) built into a painted document when it is opened.

use semio_plugin::ExampleSource;
use semio_s_artifact_lowpoly_lowpoly_io::scene::{face_normal, snapshot_from_scene, Face, Scene, SceneError, SceneObject, Texture, PAINT_SIDE};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{LowpolySnapshot, LowpolyTransform};
use semio_s_artifact_lowpoly_lowpoly_model::standards::v1::subsets::any::io::text::snapshot::print_dsl;
use semio_ui_locale::LocalizedLabel;

/// 📚️ Id, English name, German name, icon, scene description.
pub const SCENES: [(&str, &str, &str, &str, &str); 5] = [
    ("tree", "Tree", "Baum", "shapes", include_str!("../🌳️tree/🖼️assets/🎬️scene.json")),
    ("house", "House", "Haus", "box", include_str!("../🏠️house/🖼️assets/🎬️scene.json")),
    ("car", "Car", "Auto", "box", include_str!("../🚗️car/🖼️assets/🎬️scene.json")),
    ("character", "Character", "Figur", "shapes", include_str!("../🤖️character/🖼️assets/🎬️scene.json")),
    ("crate", "Painted Crates", "Bemalte Kisten", "box", include_str!("../📦️crate/🖼️assets/🎬️scene.json")),
];

fn numbers<const N: usize>(value: &serde_json::Value, fallback: [f32; N]) -> [f32; N] {
    std::array::from_fn(|i| value.get(i).and_then(serde_json::Value::as_f64).map_or(fallback[i], |v| v as f32))
}

/// 📦️ A box of `size` whose top face is scaled by `taper` in x and z.
fn box_shape(size: [f32; 3], taper: [f32; 2]) -> (Vec<[f32; 3]>, Vec<Vec<u32>>) {
    let [w, h, d] = size.map(|v| v / 2.0);
    let ring = |y: f32, sx: f32, sz: f32| [[-w * sx, y, -d * sz], [w * sx, y, -d * sz], [w * sx, y, d * sz], [-w * sx, y, d * sz]];
    let positions = [ring(-h, 1.0, 1.0), ring(h, taper[0], taper[1])].concat();
    let faces = [[0, 1, 2, 3], [4, 7, 6, 5], [1, 0, 4, 5], [2, 1, 5, 6], [3, 2, 6, 7], [0, 3, 7, 4]].map(|face| face.to_vec()).to_vec();
    (positions, faces)
}

/// 🌰️ An upright prism, frustum or (with `top` zero) cone.
fn frustum_shape(sides: u32, bottom: f32, top: f32, height: f32) -> (Vec<[f32; 3]>, Vec<Vec<u32>>) {
    let ring = |radius: f32, y: f32| (0..sides).map(move |i| {
        let angle = std::f32::consts::TAU * i as f32 / sides as f32;
        [radius * angle.cos(), y, -radius * angle.sin()]
    });
    let mut positions: Vec<[f32; 3]> = ring(bottom, -height / 2.0).collect();
    let mut faces = vec![(0..sides).rev().collect::<Vec<u32>>()];
    if top > 0.0 {
        positions.extend(ring(top, height / 2.0));
        faces.push((sides..sides * 2).collect());
        faces.extend((0..sides).map(|i| vec![i, (i + 1) % sides, sides + (i + 1) % sides, sides + i]));
    } else {
        positions.push([0.0, height / 2.0, 0.0]);
        faces.extend((0..sides).map(|i| vec![i, (i + 1) % sides, sides]));
    }
    (positions, faces)
}

/// 🗺️ Lays every face flat into its own cell of a square atlas.
fn atlas(positions: &[[f32; 3]], faces: Vec<Vec<u32>>) -> (Vec<Face>, usize) {
    let grid = (faces.len() as f32).sqrt().ceil() as usize;
    let faces = faces
        .into_iter()
        .enumerate()
        .map(|(index, loop_ids)| {
            let mut face = Face::flat(loop_ids);
            let n = face_normal(positions, &face);
            let axis = (0..3).max_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap_or(2);
            let (u, v) = match axis {
                0 => (2, 1),
                1 => (0, 2),
                _ => (0, 1),
            };
            let points: Vec<[f32; 2]> = face.corners.iter().map(|c| [positions[c.vertex as usize][u], positions[c.vertex as usize][v]]).collect();
            let low: [f32; 2] = std::array::from_fn(|i| points.iter().map(|p| p[i]).fold(f32::INFINITY, f32::min));
            let span: [f32; 2] = std::array::from_fn(|i| (points.iter().map(|p| p[i]).fold(f32::NEG_INFINITY, f32::max) - low[i]).max(1e-6));
            let cell = [(index % grid) as f32, (index / grid) as f32];
            for (corner, point) in face.corners.iter_mut().zip(points) {
                corner.uv = Some(std::array::from_fn(|i| (cell[i] + 0.04 + 0.92 * (point[i] - low[i]) / span[i]) / grid as f32));
            }
            face
        })
        .collect();
    (faces, grid)
}

fn texture(color: [u8; 3], planks: bool, grid: usize) -> Texture {
    let side = PAINT_SIDE;
    let mut pixels = Vec::with_capacity(side * side * 4);
    for y in 0..side {
        for x in 0..side {
            let local = |i: usize| (i as f32 / (side - 1) as f32 * grid as f32).fract();
            let (u, v) = (local(x), local(side - 1 - y));
            let shade = if !planks {
                1.0
            } else if !(0.14..=0.86).contains(&u) || !(0.14..=0.86).contains(&v) || (u - v).abs() < 0.07 {
                0.62
            } else if (v * 5.0).fract() < 0.08 {
                0.78
            } else {
                1.0
            };
            pixels.extend(color.map(|c| (f32::from(c) * shade) as u8));
            pixels.push(255);
        }
    }
    Texture { width: side as u32, height: side as u32, pixels }
}

/// 🎬️ The document a scene description names.
pub fn document(description: &str) -> Result<LowpolySnapshot, SceneError> {
    let value: serde_json::Value = serde_json::from_str(description).map_err(|error| SceneError::unreadable(error.to_string()))?;
    let mut objects = Vec::new();
    for spec in value["objects"].as_array().into_iter().flatten() {
        let shape = &spec["shape"];
        let number = |key: &str| shape[key].as_f64().unwrap_or(0.0) as f32;
        let (positions, loops) = match shape["kind"].as_str() {
            Some("box") => box_shape(numbers(&shape["size"], [1.0; 3]), numbers(&shape["taper"], [1.0; 2])),
            Some("frustum") => frustum_shape((number("sides") as u32).clamp(3, 64), number("bottom"), number("top"), number("height")),
            other => return Err(SceneError::unreadable(format!("unknown example shape {other:?}"))),
        };
        let (faces, grid) = atlas(&positions, loops);
        let hex = u32::from_str_radix(spec["color"].as_str().unwrap_or("#cccccc").trim_start_matches('#'), 16).map_err(|error| SceneError::unreadable(error.to_string()))?;
        let [_, r, g, b] = hex.to_be_bytes();
        objects.push(SceneObject {
            name: spec["name"].as_str().unwrap_or("Object").into(),
            transform: LowpolyTransform { position: numbers(&spec["position"], [0.0; 3]), rotation: numbers(&spec["rotation"], [0.0; 3]), scale: numbers(&spec["scale"], [1.0; 3]) },
            positions,
            faces,
            texture: Some(texture([r, g, b], spec["pattern"] == "planks", grid)),
        });
    }
    snapshot_from_scene(Scene { objects })
}

fn dsl<const INDEX: usize>() -> String {
    print_dsl(&document(SCENES[INDEX].4).unwrap_or_default())
}

/// 📚️ The examples in menu order; a document is built only when it is opened.
pub fn sources() -> Vec<ExampleSource> {
    let producers: [fn() -> String; 5] = [dsl::<0>, dsl::<1>, dsl::<2>, dsl::<3>, dsl::<4>];
    SCENES.iter().zip(producers).map(|((id, en, de, icon, description), produce)| ExampleSource::deferred(*id, LocalizedLabel::native(en, de), *icon, ".json", description.as_bytes(), produce)).collect()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
