//! 🔀️ Files in and out of `s.wfc.wfc3d`: the solved slot graph as one mesh per placed tile, and the whole problem as `json` or `txt`.
//! Geometry keeps the document's coordinates (`+y` up, as glTF expects). A tile mesh is not importable: it carries no slot, edge or rule.

use crate::standards::v1::subsets::any::schema::snapshot::{Color, Tile, TileMedia3d, Wfc3dSnapshot};
use semio_s_artifact_stdio_semio_base::schema::geometry::{SemioPoint3, SemioRgba};
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::{SemioMesh, SemioMeshSnapshot, SemioPrimitive};
use semio_framework_diagnostic::notice::{notices_value, Notice};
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
pub struct Wfc3dExport {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    pub losses: Vec<Wfc3dLoss>,
}

/// 🕳️ What an exported file leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wfc3dLoss {
    Unsolved(usize),
    Placeholder(usize),
    Colours,
    Names,
    Picture,
}

impl Wfc3dLoss {
    /// 🗣️ The notice in the view's language.
    pub fn message(&self, locale: &str) -> String {
        let german = locale.starts_with("de");
        match (*self, german) {
            (Self::Unsolved(count), false) => format!("Unsolved slots left out: {count}."),
            (Self::Unsolved(count), true) => format!("Ungelöste Slots ausgelassen: {count}."),
            (Self::Placeholder(count), false) => format!("Slots whose tile has no usable geometry, exported as a box: {count}."),
            (Self::Placeholder(count), true) => format!("Slots, deren Kachel keine nutzbare Geometrie hat, als Quader exportiert: {count}."),
            (Self::Colours, false) => "This format holds no tile colours.".into(),
            (Self::Colours, true) => "Dieses Format enthält keine Kachelfarben.".into(),
            (Self::Names, false) => "This format merges all tiles into one body without their names.".into(),
            (Self::Names, true) => "Dieses Format verschmilzt alle Kacheln zu einem Körper ohne ihre Namen.".into(),
            (Self::Picture, false) => "A PNG is one fixed view, not geometry.".into(),
            (Self::Picture, true) => "Ein PNG ist eine feste Ansicht, keine Geometrie.".into(),
        }
    }
}

/// 🚫️ Every reason a file is refused, by stable code: what is wrong and what to do, with `{name}` places filled from the notice.
pub const REFUSALS: [(&str, &str, &str); 10] = [
    ("wfc3d.export.format", "The format {format} cannot be written. Choose GLB, glTF, OBJ, STL, PLY, PNG, JSON or text.", "Das Format {format} lässt sich nicht schreiben. GLB, glTF, OBJ, STL, PLY, PNG, JSON oder Text wählen."),
    ("wfc3d.export.nothing-placed", "Nothing is placed yet. Solve or pin at least one slot first, or export the problem as JSON or text.", "Noch ist nichts platziert. Zuerst lösen oder mindestens einen Slot anheften, oder das Problem als JSON oder Text exportieren."),
    ("wfc3d.export.encoder", "The file cannot be written. Choose another format. Technical detail: {detail}", "Die Datei lässt sich nicht schreiben. Ein anderes Format wählen. Technische Einzelheit: {detail}"),
    ("wfc3d.export.too-large", "The {format} file is too large for one download. Choose GLB, STL or PLY.", "Die {format}-Datei ist für einen Download zu groß. GLB, STL oder PLY wählen."),
    ("wfc3d.import.extension", "{file} cannot be read as a problem. Open a JSON or text file of this document.", "{file} lässt sich nicht als Problem lesen. Eine JSON- oder Textdatei dieses Dokuments öffnen."),
    ("wfc3d.import.encoding", "The file is not UTF-8 text. Open a JSON or text file of this document.", "Die Datei ist kein UTF-8-Text. Eine JSON- oder Textdatei dieses Dokuments öffnen."),
    ("wfc3d.import.json", "The file is no valid JSON of this document. Open a JSON file exported from it. Technical detail: {detail}", "Die Datei ist kein gültiges JSON dieses Dokuments. Eine daraus exportierte JSON-Datei öffnen. Technische Einzelheit: {detail}"),
    ("wfc3d.import.text", "The file is no valid text of this document, line {line}. Correct that line. Technical detail: {detail}", "Die Datei ist kein gültiger Text dieses Dokuments, Zeile {line}. Diese Zeile berichtigen. Technische Einzelheit: {detail}"),
    ("wfc3d.import.document", "The file holds a {schema} document. Open a wfc3d file.", "Die Datei enthält ein {schema}-Dokument. Eine wfc3d-Datei öffnen."),
    ("wfc3d.import.member", "The file states {member}, which this document cannot hold. Remove it.", "Die Datei nennt {member}, was dieses Dokument nicht aufnehmen kann. Den Eintrag entfernen."),
];

/// 🚫️ The reason `code` with its places filled, each language on its own.
pub fn refusal(code: &str, params: &[(&str, String)]) -> Notice {
    let (_, en, de) = REFUSALS.iter().find(|row| row.0 == code).copied().unwrap_or((code, code, code));
    let filled = |text: &str| params.iter().fold(text.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value));
    Notice::new(code, params, filled(en), filled(de))
}

/// 📦️ A reason as data with its code and both texts, for a caller that shows no language.
pub fn refusal_data(reason: &Notice) -> String {
    semio_framework_pack_json::to_json_string(&notices_value(std::slice::from_ref(reason)))
}

/// 🧊️ The placed tiles as one mesh each, with the number of slots left out and of boxes standing in for missing geometry.
#[derive(Clone, Debug, Default)]
pub struct Wfc3dScene {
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

fn rgba(color: Color) -> SemioRgba {
    let channel = |value: u8| f32::from(value) / 255.0;
    SemioRgba { r: channel(color.r), g: channel(color.g), b: channel(color.b), a: channel(color.a) }
}

fn geometry_of(tile: &Tile) -> Option<Geometry> {
    let (positions, indices, color) = match &tile.media {
        TileMedia3d::Mesh { positions, indices, color } => (positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>(), indices.clone(), color.map_or(NEUTRAL, rgba)),
        TileMedia3d::MeshChild { child } => {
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

fn unit_box() -> Geometry {
    match crate::unit_box_media(None) {
        TileMedia3d::Mesh { positions, indices, .. } => (positions.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect(), indices, NEUTRAL),
        TileMedia3d::MeshChild { .. } => (Vec::new(), Vec::new(), NEUTRAL),
    }
}

/// 🧱️ Places each slot's tile (solved in `assigned`, else pinned) into the slot box, in document order.
pub fn scene(snapshot: &Wfc3dSnapshot, assigned: &BTreeMap<String, String>) -> Wfc3dScene {
    let tiles: HashMap<&str, (&Tile, Option<Geometry>)> = snapshot.tiles.iter().map(|tile| (tile.id.as_str(), (tile, geometry_of(tile)))).collect();
    let mut scene = Wfc3dScene::default();
    for slot in &snapshot.slots {
        let Some((tile, geometry)) = assigned.get(&slot.id).or(slot.pinned_tile_id.as_ref()).and_then(|id| tiles.get(id.as_str())) else {
            scene.unsolved += 1;
            continue;
        };
        scene.placeholders += usize::from(geometry.is_none());
        let (positions, indices, color) = geometry.clone().unwrap_or_else(unit_box);
        let id: String = format!("{}:{}", slot.id, tile.id).chars().map(|c| if c.is_whitespace() { '_' } else { c }).collect();
        let positions: Vec<SemioPoint3> = positions.iter().map(|p| SemioPoint3 { x: slot.x + p[0] * slot.width, y: slot.y + p[1] * slot.height, z: slot.z + p[2] * slot.depth }).collect();
        let colors = vec![color; positions.len()];
        scene.mesh.meshes.push(SemioMesh { id: id.clone(), primitives: vec![SemioPrimitive { id, positions, colors, indices, ..SemioPrimitive::default() }] });
    }
    scene
}

/// 🏷️ A portable file stem.
const STEM: &str = "wfc3d";

/// 📤️ The document in `format`; mesh and picture formats draw what `assigned` and the pins place.
pub fn export_file(snapshot: &Wfc3dSnapshot, assigned: &BTreeMap<String, String>, format: &str) -> Result<Wfc3dExport, Notice> {
    use export::serializers::artifacts as leaf;
    let file = |extension: &str, mime: &'static str, bytes: Result<Vec<u8>, String>, losses: Vec<Wfc3dLoss>| Ok(Wfc3dExport { name: format!("{STEM}.{extension}"), mime, bytes: bytes.map_err(|detail| refusal("wfc3d.export.encoder", &[("detail", detail)]))?, losses });
    match format {
        "json" => return file("json", "application/json", leaf::json::v_rfc8259::any::serialize_bytes(snapshot), Vec::new()),
        "txt" => return file("txt", "text/plain", leaf::txt::v_utf_8::any::serialize_bytes(snapshot).map_err(|error| error.to_string()), Vec::new()),
        format if !EXPORT_FORMATS.contains(&format) => return Err(refusal("wfc3d.export.format", &[("format", format.to_string())])),
        _ => {}
    }
    let scene = scene(snapshot, assigned);
    if scene.mesh.meshes.is_empty() {
        return Err(refusal("wfc3d.export.nothing-placed", &[]));
    }
    let mut losses: Vec<Wfc3dLoss> = [(scene.unsolved, Wfc3dLoss::Unsolved(scene.unsolved)), (scene.placeholders, Wfc3dLoss::Placeholder(scene.placeholders))].into_iter().filter_map(|(count, loss)| (count > 0).then_some(loss)).collect();
    losses.extend_from_slice(match format {
        "obj" => &[Wfc3dLoss::Colours],
        "stl" => &[Wfc3dLoss::Colours, Wfc3dLoss::Names],
        "ply" => &[Wfc3dLoss::Names],
        "png" => &[Wfc3dLoss::Picture],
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
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Wfc3dSnapshot, Notice> {
    let extension = name.rsplit_once('.').map_or_else(String::new, |(_, extension)| extension.to_ascii_lowercase());
    if !IMPORT_EXTENSIONS.iter().any(|known| known.trim_start_matches('.') == extension) {
        return Err(refusal("wfc3d.import.extension", &[("file", name.to_string())]));
    }
    std::str::from_utf8(bytes).map_err(|_| refusal("wfc3d.import.encoding", &[]))?;
    if extension == "json" {
        return import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(bytes);
    }
    import::deserializers::artifacts::txt::v_utf_8::any::deserialize_bytes(bytes).map_err(|error| refusal("wfc3d.import.text", &[("line", error.span.line.to_string()), ("detail", error.message)]))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
