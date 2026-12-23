//! 🔀️ Files in and out of `s.wfc.grid3d`: the collapsed grid as one mesh per placed cell, and the whole problem as `json` or `txt`.
//! Geometry keeps the document's coordinates (`+y` up, as glTF expects). A tile mesh is not importable: it carries no grid, cell or rule.

use crate::standards::v1::subsets::any::schema::snapshot::{axis_offset, axis_size, cell_key, Grid3dColor, Grid3dSnapshot, Grid3dTile, Grid3dTileMedia};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive};
use std::collections::{BTreeMap, HashMap};

#[path = "."]
pub mod import {
    #[path = "."]
    pub mod deserializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📥️import/🧩️deserializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}

#[path = "."]
pub mod export {
    #[path = "."]
    pub mod serializers {
        #[path = "."]
        pub mod artifacts {
            #[path = "."]
            pub mod txt {
                #[path = "."]
                pub mod v_utf_8 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod json {
                #[path = "."]
                pub mod v_rfc8259 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod gltf {
                #[path = "."]
                pub mod v2_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🧊️gltf/🔖️2.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod obj {
                #[path = "."]
                pub mod v3_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🗿️obj/🔖️3.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod stl {
                #[path = "."]
                pub mod v_ascii {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🔺️stl/🔖️ascii/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod ply {
                #[path = "."]
                pub mod v1_0 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/🧱️ply/🔖️1.0/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
            #[path = "."]
            pub mod png {
                #[path = "."]
                pub mod v1_2 {
                    #[path = "."]
                    pub mod any {
                        #[path = "../📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}

/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 8] = ["glb", "gltf", "obj", "stl", "ply", "png", "json", "txt"];
/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 2] = [".json", ".txt"];

/// 📄️ One file ready to save and what it could not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid3dExport {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub losses: Vec<Grid3dLoss>,
}

/// 🕳️ What an exported file leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid3dLoss {
    Unsolved(usize),
    Placeholder(usize),
    Colours,
    Names,
    Picture,
}

impl Grid3dLoss {
    /// 🗣️ The notice in the view's language.
    pub fn message(&self, locale: &str) -> String {
        let german = locale.starts_with("de");
        match (*self, german) {
            (Self::Unsolved(count), false) => format!("Unsolved cells left out: {count}."),
            (Self::Unsolved(count), true) => format!("Ungelöste Zellen ausgelassen: {count}."),
            (Self::Placeholder(count), false) => format!("Cells whose tile has no usable geometry, exported as a box: {count}."),
            (Self::Placeholder(count), true) => format!("Zellen, deren Kachel keine nutzbare Geometrie hat, als Quader exportiert: {count}."),
            (Self::Colours, false) => "This format holds no tile colours.".into(),
            (Self::Colours, true) => "Dieses Format enthält keine Kachelfarben.".into(),
            (Self::Names, false) => "This format merges all tiles into one body without their names.".into(),
            (Self::Names, true) => "Dieses Format verschmilzt alle Kacheln zu einem Körper ohne ihre Namen.".into(),
            (Self::Picture, false) => "A PNG is one fixed view, not geometry.".into(),
            (Self::Picture, true) => "Ein PNG ist eine feste Ansicht, keine Geometrie.".into(),
        }
    }
}

/// 🚨️ Why a file could not be written or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Grid3dExchangeError {
    Format(String),
    NothingPlaced,
    Unreadable(String),
}

impl std::fmt::Display for Grid3dExchangeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Format(format) => write!(f, "unsupported format {format}"),
            Self::NothingPlaced => write!(f, "no cell holds a tile"),
            Self::Unreadable(detail) => write!(f, "{detail}"),
        }
    }
}

/// 🧊️ The placed tiles as one mesh each, with the number of cells left out and of boxes standing in for missing geometry.
#[derive(Clone, Debug, Default)]
pub struct Grid3dScene {
    pub mesh: SemioMeshSnapshot,
    pub unsolved: usize,
    pub placeholders: usize,
}

const NEUTRAL: SemioRgba = SemioRgba { r: 0.72, g: 0.74, b: 0.78, a: 1.0 };

/// 📐️ Triangles in the unit tile box.
type Geometry = (Vec<[f64; 3]>, Vec<u32>, SemioRgba);

fn usable(positions: &[[f64; 3]], indices: &[u32]) -> bool {
    !indices.is_empty() && indices.len() % 3 == 0 && indices.iter().all(|index| (*index as usize) < positions.len()) && positions.iter().flatten().all(|value| value.is_finite())
}

fn rgba(color: Grid3dColor) -> SemioRgba {
    let channel = |value: u32| value.min(255) as f32 / 255.0;
    SemioRgba { r: channel(color.r), g: channel(color.g), b: channel(color.b), a: channel(color.a) }
}

fn geometry_of(tile: &Grid3dTile) -> Option<Geometry> {
    let corners = |positions: &[f64]| positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>();
    let (positions, indices, color) = match &tile.media {
        Grid3dTileMedia::Mesh { mesh } => (corners(&mesh.positions), mesh.indices.clone(), mesh.color.map_or(NEUTRAL, rgba)),
        Grid3dTileMedia::MeshChild { child } => {
            let owner = child.local_owner::<SemioMeshSnapshot>()?;
            let (mut positions, mut indices) = (Vec::new(), Vec::new());
            for primitive in owner.meshes.iter().flat_map(|mesh| &mesh.primitives) {
                let base = u32::try_from(positions.len()).ok()?;
                positions.extend(primitive.positions.iter().map(|p| [p.x, p.y, p.z]));
                indices.extend(primitive.indices.iter().map(|index| base + index));
            }
            (positions, indices, NEUTRAL)
        }
    };
    usable(&positions, &indices).then_some((positions, indices, color))
}

/// 📦️ The box every tile without geometry is drawn as, wound outward.
fn unit_box(tile: &Grid3dTile) -> Geometry {
    const CORNERS: [[f64; 3]; 8] = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0]];
    const TRIANGLES: [u32; 36] = [0, 2, 1, 0, 3, 2, 4, 5, 6, 4, 6, 7, 0, 1, 5, 0, 5, 4, 3, 7, 6, 3, 6, 2, 0, 4, 7, 0, 7, 3, 1, 2, 6, 1, 6, 5];
    let color = match &tile.media {
        Grid3dTileMedia::Mesh { mesh } => mesh.color.map_or(NEUTRAL, rgba),
        Grid3dTileMedia::MeshChild { .. } => NEUTRAL,
    };
    (CORNERS.to_vec(), TRIANGLES.to_vec(), color)
}

/// 🧱️ Places each unmasked cell's tile (collapsed in `assigned` by cell key, else pinned) into the cell box, in `z, y, x` order.
pub fn scene(snapshot: &Grid3dSnapshot, assigned: &BTreeMap<String, String>) -> Grid3dScene {
    let tiles: HashMap<&str, (&Grid3dTile, Option<Geometry>)> = snapshot.tiles.iter().map(|tile| (tile.id.as_str(), (tile, geometry_of(tile)))).collect();
    let pinned: HashMap<(u32, u32, u32), &String> = snapshot.pinned.iter().map(|cell| ((cell.x, cell.y, cell.z), &cell.tile_id)).collect();
    let masked: std::collections::HashSet<(u32, u32, u32)> = snapshot.masked.iter().map(|cell| (cell.x, cell.y, cell.z)).collect();
    let mut scene = Grid3dScene::default();
    let cells = (0..snapshot.depth).flat_map(|z| (0..snapshot.height).flat_map(move |y| (0..snapshot.width).map(move |x| (x, y, z))));
    for (x, y, z) in cells.filter(|cell| !masked.contains(cell)) {
        let key = cell_key(x, y, z);
        let Some((tile, geometry)) = assigned.get(&key).or_else(|| pinned.get(&(x, y, z)).copied()).and_then(|id| tiles.get(id.as_str())) else {
            scene.unsolved += 1;
            continue;
        };
        scene.placeholders += usize::from(geometry.is_none());
        let (positions, indices, color) = geometry.clone().unwrap_or_else(|| unit_box(tile));
        let id: String = format!("{key}:{}", tile.id).chars().map(|c| if c.is_whitespace() { '_' } else { c }).collect();
        let axes = [(&snapshot.cell_sizes_x, x as usize), (&snapshot.cell_sizes_y, y as usize), (&snapshot.cell_sizes_z, z as usize)];
        let [origin, extent] = [axis_offset as fn(&[f64], usize) -> f64, axis_size].map(|measure| axes.map(|(sizes, index)| measure(sizes, index)));
        let positions: Vec<SemioPoint3> = positions.iter().map(|p| SemioPoint3 { x: origin[0] + p[0] * extent[0], y: origin[1] + p[1] * extent[1], z: origin[2] + p[2] * extent[2] }).collect();
        let colors = vec![color; positions.len()];
        scene.mesh.meshes.push(SemioMesh { id: id.clone(), primitives: vec![SemioPrimitive { id, positions, colors, indices, ..SemioPrimitive::default() }] });
    }
    scene
}

/// 🏷️ A portable file stem.
const STEM: &str = "grid3d";

/// 📤️ The document in `format`; mesh and picture formats draw what `assigned` and the pins place.
pub fn export_file(snapshot: &Grid3dSnapshot, assigned: &BTreeMap<String, String>, format: &str) -> Result<Grid3dExport, Grid3dExchangeError> {
    use export::serializers::artifacts as leaf;
    let file = |extension: &str, mime: &'static str, bytes: Result<Vec<u8>, String>, losses: Vec<Grid3dLoss>| Ok(Grid3dExport { name: format!("{STEM}.{extension}"), mime, bytes: bytes.map_err(Grid3dExchangeError::Unreadable)?, losses });
    match format {
        "json" => return file("json", "application/json", leaf::json::v_rfc8259::any::serialize_bytes(snapshot), Vec::new()),
        "txt" => return file("txt", "text/plain", leaf::txt::v_utf_8::any::serialize_bytes(snapshot).map_err(|error| error.to_string()), Vec::new()),
        format if !EXPORT_FORMATS.contains(&format) => return Err(Grid3dExchangeError::Format(format.into())),
        _ => {}
    }
    let scene = scene(snapshot, assigned);
    if scene.mesh.meshes.is_empty() {
        return Err(Grid3dExchangeError::NothingPlaced);
    }
    let mut losses: Vec<Grid3dLoss> = [(scene.unsolved, Grid3dLoss::Unsolved(scene.unsolved)), (scene.placeholders, Grid3dLoss::Placeholder(scene.placeholders))].into_iter().filter_map(|(count, loss)| (count > 0).then_some(loss)).collect();
    losses.extend_from_slice(match format {
        "obj" => &[Grid3dLoss::Colours],
        "stl" => &[Grid3dLoss::Colours, Grid3dLoss::Names],
        "ply" => &[Grid3dLoss::Names],
        "png" => &[Grid3dLoss::Picture],
        _ => &[],
    });
    let mesh = &scene.mesh;
    match format {
        "glb" => file("glb", "model/gltf-binary", leaf::gltf::v2_0::any::serialize_glb_bytes(mesh), losses),
        "gltf" => file("gltf", "model/gltf+json", leaf::gltf::v2_0::any::serialize_bytes(mesh), losses),
        "obj" => file("obj", "model/obj", leaf::obj::v3_0::any::serialize_bytes(mesh), losses),
        "stl" => file("stl", "model/stl", leaf::stl::v_ascii::any::serialize_bytes(mesh), losses),
        "ply" => file("ply", "application/x-ply", leaf::ply::v1_0::any::serialize_bytes(mesh), losses),
        _ => file("png", "image/png", leaf::png::v1_2::any::serialize_bytes(mesh), losses),
    }
}

/// 📥️ The problem a picked or dropped file states; `name` supplies the format.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Grid3dSnapshot, Grid3dExchangeError> {
    let extension = name.rsplit_once('.').map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase());
    match extension.as_str() {
        "json" => import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(bytes),
        "txt" => import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(bytes),
        _ => return Err(Grid3dExchangeError::Format(format!(".{extension}"))),
    }
    .map_err(|error| Grid3dExchangeError::Unreadable(error.to_string()))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
