//! 🎮️ The glTF editor's own commands as pure plans: each returns the mutations of ONE undo step, the view-configuration changes and the host effects.

use crate::viewer::gltf::surface::config::{GltfViewConfig, GltfViewConfigMutation};
use crate::viewer::gltf::surface::math::{self, Matrix};
use crate::viewer::gltf::surface::view::{self, flattened, folded_of, hidden_of, member, remember, row, subtree};
use crate::viewer::gltf::surface::gizmo;
pub use crate::viewer::gltf::surface::view::CommandRow;
pub use crate::viewer::gltf::surface::view::{number, string, VIEW_COMMANDS};
use crate::viewer::gltf::surface::{entity_id, entity_index, DOMAIN, GRANULARITY};
use semio_framework_value::DslValue;
use semio_plugin::app::TransactionPhase;
use semio_plugin::{Effect, Fault};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::scene_assembly::{self, shown_scene, GltfTransform};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::*;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations as kinds;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::composite::{self, GltfCompositeResult, GltfLight, GltfLightKind, GltfNodeParent, GltfShape};
use crate::viewer::gltf::surface::faults::refuse;
use std::collections::BTreeSet;

#[path = "🧰️records/🦀️.rs"]
pub mod records;
#[path = "🎚️properties/🦀️.rs"]
pub mod properties;
#[path = "📥️import/🦀️.rs"]
pub mod import;

/// 📇️ Every document command of the editor, in manifest order; the view commands are [`VIEW_COMMANDS`].
pub const COMMANDS: &[CommandRow] = &[
    row("gltfRenameEntity", ("Rename", "Umbenennen"), ("Renames a node, mesh or scene.", "Benennt einen Knoten, ein Netz oder eine Szene um."), true),
    row("gltfSetTransform", ("Set Transform", "Transformation setzen"), ("Sets one axis of position, rotation in degrees or scale of a node.", "Setzt eine Achse von Position, Drehung in Grad oder Skalierung eines Knotens."), true),
    row("translateSelection", ("Move Selection", "Auswahl verschieben"), ("Moves the selected nodes.", "Verschiebt die ausgewählten Knoten."), true),
    row("rotateSelection", ("Rotate Selection", "Auswahl drehen"), ("Rotates the selected nodes about their shared centre.", "Dreht die ausgewählten Knoten um ihre gemeinsame Mitte."), true),
    row("scaleSelection", ("Scale Selection", "Auswahl skalieren"), ("Scales the selected nodes about their shared centre.", "Skaliert die ausgewählten Knoten um ihre gemeinsame Mitte."), true),
    CommandRow { id: "gltfDeleteSelection", name: ("Delete", "Löschen"), description: ("Deletes the selected nodes with everything below them.", "Löscht die ausgewählten Knoten mit allem darunter."), edits: true, destructive: true, shortcuts: &[("delete", "", ""), ("backspace", "", "")] },
    CommandRow { id: "gltfDuplicateSelection", name: ("Duplicate", "Duplizieren"), description: ("Copies the selected nodes with everything below them.", "Kopiert die ausgewählten Knoten mit allem darunter."), edits: true, destructive: false, shortcuts: &[("mod+d", "", "")] },
    CommandRow { id: "gltfGroupSelection", name: ("Group", "Gruppieren"), description: ("Puts the selected nodes under one new node without moving them.", "Fasst die ausgewählten Knoten unter einem neuen Knoten zusammen, ohne sie zu verschieben."), edits: true, destructive: false, shortcuts: &[("mod+g", "", "")] },
    row("gltfReparentNode", ("Change Parent", "Elternknoten ändern"), ("Moves a node under another node or a scene, keeping its place in space.", "Hängt einen Knoten unter einen anderen Knoten oder eine Szene und behält seine Lage bei."), true),
    row("gltfSetDefaultScene", ("Set Default Scene", "Standardszene festlegen"), ("Shows and edits the selected scene.", "Zeigt und bearbeitet die ausgewählte Szene."), true),
    row("gltfAddScene", ("Add Scene", "Szene hinzufügen"), ("Adds an empty scene.", "Fügt eine leere Szene hinzu."), true),
    row("gltfAddNode", ("Add Empty Node", "Leeren Knoten hinzufügen"), ("Adds an empty node to the shown scene.", "Fügt der gezeigten Szene einen leeren Knoten hinzu."), true),
    row("gltfAddShape", ("Add Shape", "Form hinzufügen"), ("Adds a box, plane, sphere, cylinder, cone or torus.", "Fügt Quader, Ebene, Kugel, Zylinder, Kegel oder Torus hinzu."), true),
    row("gltfAddLight", ("Add Light", "Licht hinzufügen"), ("Adds a directional, point or spot light.", "Fügt ein Richtungs-, Punkt- oder Spotlicht hinzu."), true),
    row("gltfAddTranslationAnimation", ("Animate Translation", "Position animieren"), ("Creates a translation clip for the selected node.", "Erstellt einen Positionsclip für den ausgewählten Knoten."), true),
    row("gltfAddRotationAnimation", ("Animate Rotation", "Drehung animieren"), ("Creates a rotation clip for the selected node.", "Erstellt einen Drehungsclip für den ausgewählten Knoten."), true),
    row("gltfAddScaleAnimation", ("Animate Scale", "Skalierung animieren"), ("Creates a scale clip for the selected node.", "Erstellt einen Skalierungsclip für den ausgewählten Knoten."), true),
    row("gltfAppendTranslationTrack", ("Add Translation Channel", "Positionskanal hinzufügen"), ("Adds a translation channel to an animation.", "Fügt einer Animation einen Positionskanal hinzu."), true),
    row("gltfAppendRotationTrack", ("Add Rotation Channel", "Drehungskanal hinzufügen"), ("Adds a rotation channel to an animation.", "Fügt einer Animation einen Drehungskanal hinzu."), true),
    row("gltfAppendScaleTrack", ("Add Scale Channel", "Skalierungskanal hinzufügen"), ("Adds a scale channel to an animation.", "Fügt einer Animation einen Skalierungskanal hinzu."), true),
    CommandRow { id: "gltfDeleteAnimation", name: ("Delete Animation", "Animation löschen"), description: ("Deletes the selected animation clip.", "Löscht den ausgewählten Animationsclip."), edits: true, destructive: true, shortcuts: &[] },
    row("gltfAddCamera", ("Add Camera", "Kamera hinzufügen"), ("Adds a perspective or orthographic camera.", "Fügt eine perspektivische oder orthografische Kamera hinzu."), true),
    row("gltfAddMaterial", ("Add Material", "Material hinzufügen"), ("Adds a material and binds it to the selection.", "Fügt ein Material hinzu und weist es der Auswahl zu."), true),
    row("gltfDuplicateMaterial", ("Duplicate Material", "Material duplizieren"), ("Copies a material.", "Kopiert ein Material."), true),
    row("gltfAssignMaterial", ("Assign Material", "Material zuweisen"), ("Binds a material to a primitive or to the selected meshes.", "Weist ein Material einem Primitiv oder den ausgewählten Netzen zu."), true),
    row("gltfSetMaterial", ("Set Material", "Material setzen"), ("Sets name, colours, metallic, roughness, alpha or sides of a material.", "Setzt Name, Farben, Metallanteil, Rauheit, Alpha oder Seiten eines Materials."), true),
    row("gltfSetTexture", ("Set Texture Slot", "Texturfeld setzen"), ("Puts a texture into a material slot or removes it.", "Setzt eine Textur in ein Materialfeld oder entfernt sie."), true),
    row("gltfSetProperty", ("Set Property", "Eigenschaft setzen"), ("Sets one field of a texture, sampler, camera, light, animation or the asset.", "Setzt ein Feld von Textur, Sampler, Kamera, Licht, Animation oder Datei."), true),
    CommandRow { id: "gltfCleanUnused", name: ("Remove Unused", "Ungenutztes entfernen"), description: ("Deletes materials, meshes and cameras nothing uses.", "Löscht Materialien, Netze und Kameras, die nirgends verwendet werden."), edits: true, destructive: true, shortcuts: &[] },
    CommandRow { id: "gltfOpenFiles", name: ("Open or Import Files", "Dateien öffnen oder importieren"), description: ("Chooses files to open, to add to the scene or to use as a picture.", "Wählt Dateien zum Öffnen, zum Hinzufügen zur Szene oder als Bild."), edits: false, destructive: false, shortcuts: &[("mod+o", "mode", "open"), ("mod+i", "mode", "add")] },
    row("importAbort", ("Cancel Import", "Import abbrechen"), ("Forgets the files of a cancelled pick.", "Verwirft die Dateien einer abgebrochenen Auswahl."), false),
    row("gltfImportFiles", ("Read Files", "Dateien einlesen"), ("Reads the chosen files.", "Liest die gewählten Dateien ein."), true),
    row("gltfExportFile", ("Save File As", "Datei speichern als"), ("Downloads the document as a self-contained .glb or .gltf file.", "Lädt das Dokument als eigenständige .glb- oder .gltf-Datei herunter."), false),
];

/// 📦️ What one command does.
#[derive(Default)]
pub struct Plan {
    pub mutations: Vec<GltfMutation>,
    pub config: Vec<GltfViewConfigMutation>,
    pub effects: Vec<Effect>,
    pub select: Option<Vec<String>>,
    /// 🎚️ The drag this plan belongs to and whether it streams, commits or aborts.
    pub gesture: Option<(String, TransactionPhase)>,
}

fn transform_mutation(node: usize, transform: GltfTransform) -> GltfMutation {
    use kinds::change_node_transform::{GltfNodeTransform, GltfTransformNodePayload};
    let transform = match transform {
        GltfTransform::Matrix { matrix } => GltfNodeTransform::Matrix { matrix },
        GltfTransform::Trs { translation, rotation, scale } => GltfNodeTransform::Trs {
            translation: (translation != [0.0; 3]).then_some(translation),
            rotation: (rotation != [0.0, 0.0, 0.0, 1.0]).then_some(rotation),
            scale: (scale != [1.0; 3]).then_some(scale),
        },
    };
    kinds::change_node_transform::mutation(GltfTransformNodePayload { node, transform })
}

/// 📐️ Position, XYZ Euler degrees and scale of a node as the inspector shows them.
pub fn node_fields(node: &GltfNode) -> [[f64; 3]; 3] {
    let (translation, rotation, scale) = node.matrix.map_or((node.translation.unwrap_or([0.0; 3]), node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), node.scale.unwrap_or([1.0; 3])), |matrix| math::decompose(&matrix));
    [translation, math::euler_of(rotation), scale]
}

fn set_transform(document: &GltfDocument, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let index = string(args, "id").and_then(|id| entity_index(id, "node")).ok_or_else(|| refuse("a node id is required"))?;
    let node = document.nodes.get(index).ok_or_else(|| refuse("the node does not exist"))?;
    let field = ["translation", "rotation", "scale"].iter().position(|name| Some(*name) == string(args, "field")).ok_or_else(|| refuse("unknown transform field"))?;
    let axis = ["x", "y", "z"].iter().position(|name| Some(*name) == string(args, "axis")).ok_or_else(|| refuse("unknown axis"))?;
    let value = number(args, "value").ok_or_else(|| refuse("a number is required"))?;
    if let (0, Some(mut matrix)) = (field, node.matrix) {
        matrix[12 + axis] = value;
        return Ok(vec![transform_mutation(index, GltfTransform::Matrix { matrix })]);
    }
    let mut fields = node_fields(node);
    fields[field][axis] = value;
    let rotation = if field == 1 || node.matrix.is_some() { math::quaternion_of_euler(fields[1]) } else { node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]) };
    Ok(vec![transform_mutation(index, GltfTransform::Trs { translation: fields[0], rotation, scale: fields[2] })])
}

fn node_transform(transform: GltfTransform) -> composite::GltfNodeTransform {
    use composite::GltfNodeTransform;
    match transform {
        GltfTransform::Matrix { matrix } => GltfNodeTransform::Matrix { matrix },
        GltfTransform::Trs { translation, rotation, scale } => GltfNodeTransform::Trs {
            translation: (translation != [0.0; 3]).then_some(translation),
            rotation: (rotation != [0.0, 0.0, 0.0, 1.0]).then_some(rotation),
            scale: (scale != [1.0; 3]).then_some(scale),
        },
    }
}

/// ↔️ A move that changes only the place keeps the node's own rotation, scale and storage form.
fn preserved(node: &GltfNode, local: GltfTransform) -> GltfTransform {
    let next = match local {
        GltfTransform::Matrix { matrix } => matrix,
        GltfTransform::Trs { translation, rotation, scale } => math::compose(translation, rotation, scale),
    };
    let current = math::local_matrix(node);
    if [0, 1, 2, 4, 5, 6, 8, 9, 10].iter().any(|at| (next[*at] - current[*at]).abs() > 1e-9) {
        return local;
    }
    let translation = [next[12], next[13], next[14]];
    match node.matrix {
        Some(mut matrix) => {
            matrix[12..15].copy_from_slice(&translation);
            GltfTransform::Matrix { matrix }
        }
        None => GltfTransform::Trs { translation, rotation: node.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]), scale: node.scale.unwrap_or([1.0; 3]) },
    }
}

/// 🧲️ Applies the scene-frame `delta` about the shared centre of the dragged nodes: one local transform per subtree root, all one undo step.
fn drag(snapshot: &GltfSnapshot, args: &DslValue, selected: &[String], delta: impl Fn([f64; 3]) -> Matrix) -> Result<Vec<GltfMutation>, Fault> {
    let document = &snapshot.document;
    let pinned: Vec<String> = member(args, "ids").and_then(DslValue::as_array).map_or_else(Vec::new, |ids| ids.iter().filter_map(|id| id.as_str().map(str::to_string)).collect());
    let roots = gizmo::roots(document, if pinned.is_empty() { selected } else { &pinned });
    let Some(pivot) = gizmo::pivot(document, &roots) else { return Ok(Vec::new()) };
    let parents = math::parents(document);
    let delta = delta(pivot);
    let mut mutations = Vec::new();
    for index in roots {
        let world = scene_assembly::to_scene(math::world_matrix(document, &parents, index));
        let local = scene_assembly::local_from_world(snapshot, index, math::multiply(&delta, &world)).map_err(|finding| refuse(finding.code))?;
        mutations.extend(composed(composite::set_node_transform(snapshot, index, node_transform(preserved(&document.nodes[index], local))))?);
    }
    Ok(mutations)
}

fn about(pivot: [f64; 3], linear: Matrix) -> Matrix {
    let unit = [1.0; 3];
    let identity = [0.0, 0.0, 0.0, 1.0];
    math::multiply(&math::compose(pivot, identity, unit), &math::multiply(&linear, &math::compose(pivot.map(|value| -value), identity, unit)))
}

/// 🧩️ A composite action's mutations, its refusal as a command fault.
fn composed(result: GltfCompositeResult) -> Result<Vec<GltfMutation>, Fault> {
    result.map_err(|error| refuse(error.code))
}

/// 🎯️ The chosen nodes of the selection that exist.
fn chosen_nodes(document: &GltfDocument, selected: &[String]) -> Vec<usize> {
    selected.iter().filter_map(|id| entity_index(id, "node")).filter(|index| *index < document.nodes.len()).collect()
}

fn created(snapshot: &GltfSnapshot, mutations: Vec<GltfMutation>) -> Plan {
    let select = composite::created_roots(snapshot, &mutations).into_iter().map(|node| entity_id("node", node)).collect();
    Plan { mutations, select: Some(select), ..Plan::default() }
}

fn set_material(document: &GltfDocument, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let index = string(args, "id").and_then(|id| entity_index(id, "material")).filter(|index| *index < document.materials.len()).ok_or_else(|| refuse("a material id is required"))?;
    let material = &document.materials[index];
    match string(args, "field") {
        Some("alphaMode") => {
            let mode = match string(args, "value") {
                Some("OPAQUE") => GltfAlphaMode::Opaque,
                Some("MASK") => GltfAlphaMode::Mask,
                Some("BLEND") => GltfAlphaMode::Blend,
                _ => return Err(refuse("unknown alpha mode")),
            };
            Ok(vec![kinds::change_material_alpha_mode::mutation(kinds::change_material_alpha_mode::GltfChangeMaterialAlphaModePayload { material: index, alpha_mode: mode })])
        }
        Some("doubleSided") => {
            let double_sided = member_bool(args, "value").unwrap_or(!material.double_sided);
            Ok(vec![kinds::change_material_double_sided::mutation(kinds::change_material_double_sided::GltfChangeMaterialDoubleSidedPayload { material: index, double_sided })])
        }
        Some("name") => Ok(vec![kinds::change_material_name::mutation(kinds::change_material_name::GltfChangeMaterialNamePayload { material: index, value: string(args, "value").map(str::to_string).filter(|value| !value.is_empty()) })]),
        Some("baseColor") => {
            let [red, green, blue] = linear_of_hex(string(args, "value").unwrap_or_default())?;
            let alpha = material.pbr_metallic_roughness.as_ref().map_or(1.0, |surface| surface.base_color_factor[3]);
            Ok(vec![base_color(index, [red, green, blue, alpha])])
        }
        Some("alpha") => {
            let color = material.pbr_metallic_roughness.as_ref().map_or([1.0; 4], |surface| surface.base_color_factor);
            Ok(vec![base_color(index, [color[0], color[1], color[2], unit(args)?])])
        }
        Some(field @ ("metallic" | "roughness")) => {
            let surface = material.pbr_metallic_roughness.clone().unwrap_or_default();
            let value = unit(args)?;
            let (metallic, roughness) = if field == "metallic" { (value, surface.roughness_factor) } else { (surface.metallic_factor, value) };
            Ok(vec![kinds::change_material_metallic_roughness::mutation(kinds::change_material_metallic_roughness::GltfChangeMaterialMetallicRoughnessPayload { material: index, metallic, roughness, prune: false })])
        }
        Some("emissive") => Ok(vec![kinds::change_material_emissive::mutation(kinds::change_material_emissive::GltfChangeMaterialEmissivePayload { material: index, value: linear_of_hex(string(args, "value").unwrap_or_default())? })]),
        Some("alphaCutoff") => Ok(vec![kinds::change_material_alpha_cutoff::mutation(kinds::change_material_alpha_cutoff::GltfChangeMaterialAlphaCutoffPayload { material: index, value: unit(args)? })]),
        Some("occlusionStrength") => Ok(vec![kinds::change_material_occlusion_strength::mutation(kinds::change_material_occlusion_strength::GltfChangeMaterialOcclusionStrengthPayload { material: index, value: unit(args)? })]),
        Some("normalScale") => Ok(vec![kinds::change_material_normal_scale::mutation(kinds::change_material_normal_scale::GltfChangeMaterialNormalScalePayload { material: index, value: number(args, "value").ok_or_else(|| refuse("a number is required"))? })]),
        Some(field) => extension_field(document, index, field, args),
        _ => Err(refuse("unknown material field")),
    }
}

/// 🧩️ The material extensions the inspector edits: field, extension, member and kind.
pub const EXTENSION_FIELDS: &[(&str, &str, &str, FieldKind)] = &[
    ("clearcoat", "KHR_materials_clearcoat", "clearcoatFactor", FieldKind::Unit),
    ("clearcoatRoughness", "KHR_materials_clearcoat", "clearcoatRoughnessFactor", FieldKind::Unit),
    ("transmission", "KHR_materials_transmission", "transmissionFactor", FieldKind::Unit),
    ("specular", "KHR_materials_specular", "specularFactor", FieldKind::Unit),
    ("specularColor", "KHR_materials_specular", "specularColorFactor", FieldKind::Color),
    ("sheenColor", "KHR_materials_sheen", "sheenColorFactor", FieldKind::Color),
    ("sheenRoughness", "KHR_materials_sheen", "sheenRoughnessFactor", FieldKind::Unit),
    ("iridescence", "KHR_materials_iridescence", "iridescenceFactor", FieldKind::Unit),
    ("anisotropy", "KHR_materials_anisotropy", "anisotropyStrength", FieldKind::Unit),
    ("attenuationColor", "KHR_materials_volume", "attenuationColor", FieldKind::Color),
    ("ior", "KHR_materials_ior", "ior", FieldKind::Number),
    ("emissiveStrength", "KHR_materials_emissive_strength", "emissiveStrength", FieldKind::Number),
];

/// 🎛️ How an extension member is edited.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    Unit,
    Color,
    Number,
}

fn extension_field(document: &GltfDocument, index: usize, field: &str, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    use kinds::change_material_extensions::{GltfChangeMaterialExtensionsPayload, GltfDataPresence};
    let (_, extension, name, kind) = EXTENSION_FIELDS.iter().find(|row| row.0 == field).ok_or_else(|| refuse("unknown material field"))?;
    let value = match kind {
        FieldKind::Unit => GltfJson::Number(unit(args)?),
        FieldKind::Color => GltfJson::Array(linear_of_hex(string(args, "value").unwrap_or_default())?.into_iter().map(GltfJson::Number).collect()),
        FieldKind::Number => GltfJson::Number(number(args, "value").filter(|value| *value >= 0.0 && (field != "ior" || *value == 0.0 || *value >= 1.0)).ok_or_else(|| refuse("the value is out of range"))?),
    };
    let current = document.materials[index].extensions.as_ref();
    let entry = records::with_member(current.and_then(|extensions| records::member(extensions, extension)), name, value);
    let data = GltfDataPresence::Present { value: records::with_member(current, extension, entry) };
    let mut mutations = Vec::new();
    if !document.extensions_used.iter().any(|used| used == extension) {
        mutations.push(kinds::add_used_extension::mutation(kinds::add_used_extension::GltfDeclareUsedExtensionPayload { extension: extension.to_string(), position: document.extensions_used.len() }));
    }
    mutations.push(kinds::change_material_extensions::mutation(GltfChangeMaterialExtensionsPayload { material: index, data }));
    Ok(mutations)
}

fn member_bool(args: &DslValue, key: &str) -> Option<bool> {
    args.get(key).and_then(|value| value.as_bool().or_else(|| value.as_str().and_then(|text| text.parse().ok())))
}

fn base_color(material: usize, value: [f64; 4]) -> GltfMutation {
    kinds::change_material_base_color::mutation(kinds::change_material_base_color::GltfChangeMaterialBaseColorPayload { material, value, prune: false })
}

fn unit(args: &DslValue) -> Result<f64, Fault> {
    number(args, "value").map(|value| value.clamp(0.0, 1.0)).ok_or_else(|| refuse("a number is required"))
}

/// 🎨️ Linear RGB of an sRGB `#rrggbb` colour.
pub fn linear_of_hex(hex: &str) -> Result<[f64; 3], Fault> {
    let digits = hex.strip_prefix('#').filter(|digits| digits.len() == 6 && digits.bytes().all(|byte| byte.is_ascii_hexdigit())).ok_or_else(|| refuse("a #rrggbb colour is required"))?;
    let value = u32::from_str_radix(digits, 16).map_err(|_| refuse("a #rrggbb colour is required"))?;
    Ok([16, 8, 0].map(|shift| {
        let encoded = f64::from(value >> shift & 255) / 255.0;
        if encoded <= 0.040_45 { encoded / 12.92 } else { ((encoded + 0.055) / 1.055).powf(2.4) }
    }))
}

/// 🎨️ The sRGB `#rrggbb` text of a linear colour.
pub fn hex_of_linear(color: [f64; 3]) -> String {
    let [red, green, blue] = color.map(|linear| {
        let linear = linear.clamp(0.0, 1.0);
        let encoded = if linear <= 0.003_130_8 { linear * 12.92 } else { 1.055 * linear.powf(1.0 / 2.4) - 0.055 };
        (encoded * 255.0).round() as u8
    });
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn rename(document: &GltfDocument, args: &DslValue) -> Result<Vec<GltfMutation>, Fault> {
    let id = string(args, "id").ok_or_else(|| refuse("an id is required"))?;
    let value = string(args, "value").map(str::to_string).filter(|value| !value.is_empty());
    if let Some(node) = entity_index(id, "node").filter(|index| *index < document.nodes.len()) {
        let node = u32::try_from(node).map_err(|_| refuse("a node index past u32"))?;
        return Ok(vec![kinds::change_node_name::mutation(kinds::change_node_name::GltfChangeNodeNamePayload { node, value })]);
    }
    if let Some(mesh) = entity_index(id, "mesh").filter(|index| *index < document.meshes.len()) {
        return Ok(vec![kinds::change_mesh_name::mutation(kinds::change_mesh_name::GltfChangeMeshNamePayload { mesh, value })]);
    }
    if let Some(scene) = entity_index(id, "scene").filter(|index| *index < document.scenes.len()) {
        return Ok(vec![kinds::change_scene_name::mutation(kinds::change_scene_name::GltfChangeSceneNamePayload { scene, value })]);
    }
    Err(refuse("this entity cannot be renamed yet"))
}

fn export(snapshot: &GltfSnapshot, args: &DslValue) -> Result<Effect, Fault> {
    use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{
        io::{data_uri::is_valid_data_uri, export::export_self_contained},
        schema::snapshot::GltfSourceForm,
    };
    let missing_buffer = snapshot.document.buffers.iter().enumerate().any(|(index, buffer)| {
        snapshot.buffers.get(index).is_none_or(|bytes| bytes.len() < buffer.byte_length)
    });
    let missing_image = snapshot.document.images.iter().any(|image| {
        image.uri.as_deref().is_some_and(|uri| !is_valid_data_uri(uri))
    });
    if missing_buffer || missing_image {
        return Err(refuse("the document has missing external resources"));
    }
    let (format, filename, mime_type) = match string(args, "format") {
        Some("gltf") => (GltfSourceForm::Json, "model.gltf", "model/gltf+json"),
        _ => (GltfSourceForm::Glb, "model.glb", "model/gltf-binary"),
    };
    let bytes = export_self_contained(snapshot, format).map_err(|_| refuse("the file cannot be written"))?;
    let data = semio_framework_io_base64::base64_standard_encode(&bytes);
    Ok(Effect::DownloadMediaExport { filename: filename.into(), mime_type: mime_type.into(), data, encoding: Some("base64".into()) })
}

fn add_scene(document: &GltfDocument, mutations: &mut Vec<GltfMutation>) -> usize {
    let scene = document.scenes.len();
    mutations.push(kinds::create_scene::mutation(kinds::create_scene::GltfCreateScenePayload { restoring: false, position: scene as u32, scene: None }));
    if document.scenes.is_empty() {
        mutations.push(kinds::bind_default_scene::mutation(kinds::bind_default_scene::GltfBindDefaultScenePayload { restoring: false, scene }));
    }
    scene
}

fn add_node(document: &GltfDocument, mutations: &mut Vec<GltfMutation>, record: GltfNode) -> String {
    let scene = shown_scene(document).unwrap_or_else(|| add_scene(document, mutations));
    let node = document.nodes.len();
    mutations.push(kinds::create_node::mutation(kinds::create_node::GltfCreateNodePayload { restoring: false, position: node, node: Some(Box::new(record)) }));
    let position = document.scenes.get(scene).map_or(0, |scene| scene.nodes.len());
    mutations.push(kinds::bind_scene_root_node::mutation(kinds::bind_scene_root_node::GltfBindSceneRootNodePayload { restoring: false, scene, node, position }));
    entity_id("node", node)
}

fn selected_primitives(document: &GltfDocument, selected: &[String]) -> Vec<(usize, usize)> {
    selected
        .iter()
        .filter_map(|id| entity_index(id, "node"))
        .filter_map(|node| document.nodes.get(node)?.mesh)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .flat_map(|mesh| (0..document.meshes.get(mesh).map_or(0, |entry| entry.primitives.len())).map(move |primitive| (mesh, primitive)))
        .collect()
}

/// 🔢️ A whole number of zero or more, `None` for a missing or empty text; anything else is refused.
pub fn index_arg(args: &DslValue, key: &str) -> Result<Option<usize>, Fault> {
    if member(args, key).is_none_or(|value| value.as_str().is_some_and(|text| text.trim().is_empty())) {
        return Ok(None);
    }
    number(args, key).filter(|value| value.fract() == 0.0 && *value >= 0.0 && *value <= f64::from(u32::MAX)).map(|value| Some(value as usize)).ok_or_else(|| refuse("a whole number of zero or more is required"))
}

fn material_of(document: &GltfDocument, args: &DslValue, selected: &[String]) -> Result<usize, Fault> {
    index_arg(args, "value")?
        .or_else(|| string(args, "id").into_iter().chain(selected.iter().map(String::as_str)).find_map(|id| entity_index(id, "material")))
        .filter(|index| *index < document.materials.len())
        .ok_or_else(|| refuse("a material is required"))
}

fn camera_angle() -> f64 {
    crate::viewer::gltf::surface::camera::FIELD_OF_VIEW.to_radians()
}

/// 📌️ Keeps the hidden and folded nodes of this view across a change of the node count, and the sets of the previous count for undo.
fn carried(config: &GltfViewConfig, before: usize, after: usize, hidden: &[u32], folded: &[u32], document_id: &str) -> Vec<GltfViewConfigMutation> {
    let mut changes = Vec::new();
    if before == after {
        return changes;
    }
    if !config.hidden.is_empty() {
        changes.push(GltfViewConfigMutation::Hidden(remember(&remember(&config.hidden, document_id, before, &hidden_of(config, document_id, before)), document_id, after, hidden)));
    }
    if !config.collapsed.is_empty() {
        changes.push(GltfViewConfigMutation::Collapsed(remember(&remember(&config.collapsed, document_id, before, &folded_of(config, document_id, before)), document_id, after, folded)));
    }
    changes
}

/// 🌱️ Carries the node sets of the view over the nodes a plan adds, unless the plan already set them.
fn keep_view(mut planned: Plan, document: &GltfDocument, config: &GltfViewConfig, document_id: &str) -> Plan {
    let grown = planned.mutations.iter().filter(|mutation| matches!(mutation, GltfMutation::CreateNode(_))).count();
    if grown > 0 {
        let count = document.nodes.len();
        planned.config.extend(carried(config, count, count + grown, &hidden_of(config, document_id, count), &folded_of(config, document_id, count), document_id));
    }
    planned
}

/// 📥️ What arrived files do to the document of `instance` and to its view.
pub fn plan_import(args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, instance: u32, document_id: &str) -> Result<Plan, Fault> {
    import::receive(args, snapshot, instance, config, document_id).map(|planned| keep_view(planned, &snapshot.document, config, document_id))
}

/// 🫳️ A dragged outliner row lands inside the target, or beside it at the dropped edge.
fn drop_node(snapshot: &GltfSnapshot, child: usize, target: &str, position: Option<&str>) -> Result<Vec<GltfMutation>, Fault> {
    let document = &snapshot.document;
    let (node, scene) = (entity_index(target, "node"), entity_index(target, "scene"));
    let beside = node.filter(|node| matches!(position, Some("before" | "after")) && *node < document.nodes.len());
    let destination = match beside {
        Some(beside) if beside == child => return Ok(Vec::new()),
        Some(beside) => math::parents(document)[beside].map(GltfNodeParent::Node).or_else(|| document.scenes.iter().position(|scene| scene.nodes.contains(&beside)).map(GltfNodeParent::Scene)),
        None => node.map(GltfNodeParent::Node).or(scene.map(GltfNodeParent::Scene)),
    };
    let destination = destination.ok_or_else(|| refuse("a target is required"))?;
    let current = match destination {
        GltfNodeParent::Node(parent) => document.nodes.get(parent).map_or_else(Vec::new, |node| node.children.clone()),
        GltfNodeParent::Scene(scene) => document.scenes.get(scene).map_or_else(Vec::new, |scene| scene.nodes.clone()),
    };
    let mut mutations = if beside.is_some() && current.contains(&child) { Vec::new() } else { composed(composite::reparent_node(snapshot, child, destination))? };
    let Some(beside) = beside else { return Ok(mutations) };
    let mut order: Vec<usize> = current.iter().copied().filter(|entry| *entry != child).collect();
    let at = order.iter().position(|entry| *entry == beside).map_or(order.len(), |at| at + usize::from(position == Some("after")));
    order.insert(at, child);
    let mut appended = current.clone();
    if !appended.contains(&child) {
        appended.push(child);
    }
    if order != appended {
        mutations.push(match destination {
            GltfNodeParent::Node(parent) => kinds::reorder_node_children::mutation(kinds::reorder_node_children::GltfReorderNodeChildrenPayload { parent, order }),
            GltfNodeParent::Scene(scene) => kinds::reorder_scene_root_nodes::mutation(kinds::reorder_scene_root_nodes::GltfReorderSceneRootNodesPayload { scene, order }),
        });
    }
    Ok(mutations)
}

/// 🧠️ Plans `tool` over the open document and view. A drag of one control is ONE undo step: its ticks stream into the transaction of its gesture, the release commits it. View commands apply each tick directly.
pub fn plan(tool: &str, args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String], document_id: &str) -> Result<Plan, Fault> {
    let args = flattened(args);
    if VIEW_COMMANDS.iter().any(|command| command.id == tool) {
        return plan_once(tool, &args, snapshot, config, selected, document_id);
    }
    let Some(gesture) = string(&args, "gesture").map(str::to_string) else { return plan_once(tool, &args, snapshot, config, selected, document_id) };
    if args.get("abort").is_some_and(|reason| !matches!(reason, DslValue::Null)) {
        return Ok(Plan { gesture: Some((gesture, TransactionPhase::Abort)), ..Plan::default() });
    }
    let phase = if member_bool(&args, "commit") == Some(false) { TransactionPhase::Stream } else { TransactionPhase::Commit };
    plan_once(tool, &args, snapshot, config, selected, document_id).map(|planned| Plan { gesture: Some((gesture, phase)), ..planned })
}

fn plan_once(tool: &str, args: &DslValue, snapshot: &GltfSnapshot, config: &GltfViewConfig, selected: &[String], document_id: &str) -> Result<Plan, Fault> {
    let document = &snapshot.document;
    let mutations = |mutations| Plan { mutations, ..Plan::default() };
    let triple = |keys: [&str; 3], default: f64| keys.map(|key| number(args, key).unwrap_or(default));
    if let Some(planned) = view::plan(tool, args, snapshot, config, selected, document_id) {
        return planned.map(|config| Plan { config, ..Plan::default() });
    }
    let planned = match tool {
        "gltfRenameEntity" => mutations(rename(document, args)?),
        "gltfSetTransform" => mutations(set_transform(document, args)?),
        "translateSelection" => {
            let delta = triple(["dx", "dy", "dz"], 0.0);
            mutations(drag(snapshot, args, selected, |_| math::compose(delta, [0.0, 0.0, 0.0, 1.0], [1.0; 3]))?)
        }
        "rotateSelection" => {
            let rotation = math::axis_angle(triple(["ax", "ay", "az"], 0.0), number(args, "angle").unwrap_or(0.0));
            mutations(drag(snapshot, args, selected, |pivot| about(pivot, math::compose([0.0; 3], rotation, [1.0; 3])))?)
        }
        "scaleSelection" => {
            let scale = triple(["sx", "sy", "sz"], 1.0);
            mutations(drag(snapshot, args, selected, |pivot| about(pivot, math::compose([0.0; 3], [0.0, 0.0, 0.0, 1.0], scale)))?)
        }
        "gltfDeleteSelection" => {
            let chosen = chosen_nodes(document, selected);
            let deletions = composed(composite::delete_nodes(snapshot, &chosen, false))?;
            let mut removed = BTreeSet::new();
            chosen.into_iter().for_each(|root| {
                subtree(document, root, &mut removed);
            });
            let count = document.nodes.len();
            let shifted = |index: u32| (!removed.contains(&(index as usize))).then(|| index - removed.range(..index as usize).count() as u32);
            let hidden: Vec<u32> = hidden_of(config, document_id, count).into_iter().filter_map(shifted).collect();
            let folded: Vec<u32> = folded_of(config, document_id, count).into_iter().filter_map(shifted).collect();
            let changes = carried(config, count, count - removed.len(), &hidden, &folded, document_id);
            Plan { mutations: deletions, config: changes, select: Some(Vec::new()), ..Plan::default() }
        }
        "gltfDuplicateSelection" => created(snapshot, composed(composite::duplicate_nodes(snapshot, &chosen_nodes(document, selected)))?),
        "gltfGroupSelection" => created(snapshot, composed(composite::group_nodes(snapshot, &chosen_nodes(document, selected), None))?),
        "gltfReparentNode" => {
            let child = string(args, "id").and_then(|id| entity_index(id, "node")).ok_or_else(|| refuse("a node id is required"))?;
            let target = string(args, "targetId").or_else(|| string(args, "target_id")).ok_or_else(|| refuse("a target is required"))?;
            mutations(drop_node(snapshot, child, target, string(args, "dropPosition").or_else(|| string(args, "drop_position")))?)
        }
        "gltfSetDefaultScene" => {
            let scene = string(args, "id").or_else(|| selected.first().map(String::as_str)).and_then(|id| entity_index(id, "scene")).filter(|scene| *scene < document.scenes.len()).ok_or_else(|| refuse("a scene is required"))?;
            if document.scene == Some(scene) {
                Plan::default()
            } else {
                Plan {
                    mutations: vec![kinds::bind_default_scene::mutation(kinds::bind_default_scene::GltfBindDefaultScenePayload { restoring: false, scene })],
                    config: vec![GltfViewConfigMutation::Camera(Vec::new()), GltfViewConfigMutation::FrameEpoch(config.frame_epoch + 1.0)],
                    ..Plan::default()
                }
            }
        }
        "gltfAddScene" => {
            let mut added = Vec::new();
            let scene = add_scene(document, &mut added);
            Plan { mutations: added, select: Some(vec![entity_id("scene", scene)]), ..Plan::default() }
        }
        "gltfAddNode" => {
            let mut added = Vec::new();
            let id = add_node(document, &mut added, GltfNode::default());
            Plan { mutations: added, select: Some(vec![id]), ..Plan::default() }
        }
        "gltfAddShape" => {
            let shape = GltfShape::named(string(args, "shape").unwrap_or("box")).ok_or_else(|| refuse("unknown shape"))?;
            created(snapshot, composed(composite::add_shape(snapshot, shape, None, None))?)
        }
        "gltfAddTranslationAnimation" | "gltfAddRotationAnimation" | "gltfAddScaleAnimation" | "gltfAppendTranslationTrack" | "gltfAppendRotationTrack" | "gltfAppendScaleTrack" => {
            use composite::GltfAnimationEndpoint;
            let append = tool.starts_with("gltfAppend");
            let node = if append {
                let value = string(args, "value").filter(|value| !value.is_empty()).ok_or_else(|| refuse("enter a node name or number"))?;
                if let Ok(index) = value.parse::<usize>() { index } else {
                    let mut matches = document.nodes.iter().enumerate().filter(|(_, node)| node.name.as_deref() == Some(value)).map(|(index, _)| index);
                    let index = matches.next().ok_or_else(|| refuse("the node does not exist"))?;
                    if matches.next().is_some() { return Err(refuse("the node name is ambiguous")); }
                    index
                }
            } else { match member(args, "id") {
                None | Some(DslValue::Null) => {
                    let chosen = chosen_nodes(document, selected);
                    (chosen.len() == 1).then(|| chosen[0]).ok_or_else(|| refuse("select exactly one node"))?
                }
                Some(id) => id.as_str().and_then(|id| entity_index(id, "node")).ok_or_else(|| refuse("the node does not exist"))?,
            }};
            let target = document.nodes.get(node).ok_or_else(|| refuse("the node does not exist"))?;
            let defaults = match tool {
                "gltfAddRotationAnimation" | "gltfAppendRotationTrack" => {
                    let [x, y, z] = math::euler_of(target.rotation.unwrap_or([0.0, 0.0, 0.0, 1.0]));
                    [x, y + 90.0, z]
                }
                "gltfAddScaleAnimation" | "gltfAppendScaleTrack" => target.scale.unwrap_or([1.0; 3]).map(|value| value * 1.5),
                _ => {
                    let [x, y, z] = target.translation.unwrap_or([0.0; 3]);
                    [x + 1.0, y, z]
                }
            };
            let coordinate = |key, fallback| match member(args, key) {
                None | Some(DslValue::Null) => Ok(fallback),
                Some(_) => number(args, key).ok_or_else(|| refuse("a finite number is required")),
            };
            let end = [coordinate("x", defaults[0])?, coordinate("y", defaults[1])?, coordinate("z", defaults[2])?];
            let end = match tool {
                "gltfAddRotationAnimation" | "gltfAppendRotationTrack" => GltfAnimationEndpoint::Rotation(math::quaternion_of_euler(end)),
                "gltfAddScaleAnimation" | "gltfAppendScaleTrack" => GltfAnimationEndpoint::Scale(end),
                _ => GltfAnimationEndpoint::Translation(end),
            };
            let duration = coordinate("duration", 1.0)?;
            if append {
                let index = string(args, "id").and_then(|id| entity_index(id, "animation")).ok_or_else(|| refuse("select an animation"))?;
                Plan { mutations: composed(composite::append_transform_animation(snapshot, index, node, end, duration))?, ..Plan::default() }
            } else {
                let mutations = composed(composite::add_transform_animation(snapshot, node, end, duration))?;
                Plan { mutations, select: Some(vec![entity_id("animation", document.animations.len())]), ..Plan::default() }
            }
        }
        "gltfDeleteAnimation" => {
            let id = string(args, "id").or_else(|| {
                let [id] = selected else { return None };
                Some(id.as_str())
            });
            let index = id.and_then(|id| entity_index(id, "animation")).ok_or_else(|| refuse("select exactly one animation"))?;
            let payload = kinds::delete_animation::GltfDeleteAnimationPayload { index };
            kinds::delete_animation::validate(&payload, snapshot).map_err(|_| refuse("the animation cannot be deleted"))?;
            Plan { mutations: vec![kinds::delete_animation::mutation(payload)], select: Some(Vec::new()), ..Plan::default() }
        }
        "gltfAddCamera" => {
            let projection = match string(args, "kind") {
                Some("orthographic") => GltfCameraProjection::Orthographic(GltfOrthographic { xmag: 2.0, ymag: 2.0, zfar: 1000.0, znear: 0.01, extensions: None, extras: None }),
                _ => GltfCameraProjection::Perspective(GltfPerspective { aspect_ratio: None, yfov: camera_angle(), zfar: None, znear: 0.01, extensions: None, extras: None }),
            };
            created(snapshot, composed(composite::add_camera(snapshot, projection, None))?)
        }
        "gltfAddLight" => {
            let kind = match string(args, "kind") {
                Some("directional") => GltfLightKind::Directional,
                Some("spot") => GltfLightKind::Spot,
                Some("point") | None => GltfLightKind::Point,
                _ => return Err(refuse("unknown light kind")),
            };
            created(snapshot, composed(composite::add_light(snapshot, &GltfLight::new(kind), None))?)
        }
        "gltfAddMaterial" => {
            let record = records::material(&format!("Material {}", document.materials.len()));
            let added = composed(composite::create_material(snapshot, record, &selected_primitives(document, selected)))?;
            Plan { mutations: added, select: Some(vec![entity_id("material", document.materials.len())]), ..Plan::default() }
        }
        "gltfDuplicateMaterial" => {
            let source = material_of(document, args, selected)?;
            let copied = composed(composite::duplicate_material(snapshot, source, &[]))?;
            Plan { mutations: copied, select: Some(vec![entity_id("material", document.materials.len())]), ..Plan::default() }
        }
        "gltfAssignMaterial" => {
            let cleared = member(args, "value").is_some_and(|value| value.as_str().is_some_and(|text| text.trim().is_empty()));
            let material = if cleared { None } else { Some(material_of(document, args, selected)?) };
            let targets = match (index_arg(args, "mesh")?, index_arg(args, "primitive")?) {
                (Some(mesh), Some(primitive)) => vec![(mesh, primitive)],
                _ => selected_primitives(document, selected),
            };
            if targets.is_empty() {
                return Err(refuse("select a mesh to assign the material to"));
            }
            mutations(composed(composite::assign_material(snapshot, material, &targets))?)
        }
        "gltfSetTexture" => {
            let material = string(args, "id").and_then(|id| entity_index(id, "material")).filter(|index| *index < document.materials.len()).ok_or_else(|| refuse("a material id is required"))?;
            let texture = index_arg(args, "value")?;
            if texture.is_some_and(|texture| texture >= document.textures.len()) {
                return Err(refuse("the number names no texture"));
            }
            mutations(vec![records::set_texture(document, material, string(args, "slot").unwrap_or_default(), texture)?])
        }
        "gltfSetProperty" => mutations(properties::set_property(snapshot, args)?),
        "gltfOpenFiles" => Plan { effects: vec![import::request(args)], ..Plan::default() },
        "gltfImportFiles" => return plan_import(args, snapshot, config, 0, document_id),
        "importAbort" => {
            import::discard(0);
            Plan::default()
        }
        "gltfSetMaterial" => mutations(set_material(document, args)?),
        "gltfCleanUnused" => mutations(composed(composite::remove_unused(snapshot))?),
        "gltfExportFile" => Plan { effects: vec![export(snapshot, args)?], ..Plan::default() },
        _ => return Err(refuse("unknown command")),
    };
    Ok(keep_view(planned, document, config, document_id))
}

/// 🕹️ The selection write a plan asks for.
pub fn selection_write(ids: Vec<String>) -> semio_plugin::InteractionWrite {
    semio_plugin::InteractionWrite::replace(DOMAIN, GRANULARITY, ids)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

#[cfg(test)]
#[path = "🎞️animation-tests/🦀️.rs"]
mod animation_tests;
