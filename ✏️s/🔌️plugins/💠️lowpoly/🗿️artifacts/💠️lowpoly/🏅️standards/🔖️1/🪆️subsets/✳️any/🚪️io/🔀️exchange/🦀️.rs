//! 🔀️ Files in and out of the editor: one row per format, the leaf picked by extension or format id, an export that needs companion files packed into one ZIP, such a
//! ZIP read back, and everything a transfer cannot hold named as a loss.
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use crate::export::serializers::artifacts as export;
use crate::import::deserializers::artifacts as import;
use crate::scene::{export_objects, import_ids, objects_from_scene, ExportOptions, Scene, SceneError, SceneObject, UpAxis, MAXIMUM_IMPORT_FACES, MAXIMUM_OBJECTS};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::{managed_mesh_child_handle, LowpolyObject, LowpolySnapshot, LowpolyTransform};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip, encode_zip};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::schema::snapshot::{ZipEntry, ZipSnapshot};

/// 📎️ The extensions a file picker or a drop may hand to [`import_objects`].
pub const IMPORT_EXTENSIONS: [&str; 10] = [".glb", ".gltf", ".obj", ".ply", ".stl", ".dwg", ".dxf", ".json", ".txt", ".zip"];

/// 🕳️ One thing an export format cannot hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportLoss {
    Picture,
    Faces,
    NGons,
    Names,
    Transforms,
    Uvs,
    Colors,
    Paint,
    PaintLayers,
    Textures,
    Smoothing,
    Options,
}

impl ExportLoss {
    pub fn id(self) -> &'static str {
        match self {
            Self::Picture => "picture",
            Self::Faces => "faces",
            Self::NGons => "ngons",
            Self::Names => "names",
            Self::Transforms => "transforms",
            Self::Uvs => "uvs",
            Self::Colors => "colors",
            Self::Paint => "paint",
            Self::PaintLayers => "paint-layers",
            Self::Textures => "textures",
            Self::Smoothing => "smoothing",
            Self::Options => "options",
        }
    }
}

/// 🗂️ One offered export format.
pub struct FormatRow {
    pub id: &'static str,
    pub kind: &'static str,
    pub extension: &'static str,
    pub mime: &'static str,
    pub drops: &'static [ExportLoss],
}

use ExportLoss::{Colors, Faces, NGons, Names, Options, Paint, PaintLayers, Picture, Smoothing, Textures, Transforms, Uvs};

/// 🗂️ Every format [`export_file`] takes, in the order the picker offers them.
pub const EXPORT_ROWS: [FormatRow; 12] = [
    FormatRow { id: "glb", kind: "stdio.gltf", extension: "glb", mime: "model/gltf-binary", drops: &[NGons, PaintLayers] },
    FormatRow { id: "obj", kind: "stdio.obj", extension: "obj", mime: "model/obj", drops: &[Transforms, Colors, PaintLayers] },
    FormatRow { id: "ply", kind: "stdio.ply", extension: "ply", mime: "application/x-ply", drops: &[Names, Transforms, Textures, PaintLayers] },
    FormatRow { id: "ply-binary", kind: "stdio.ply", extension: "ply", mime: "application/x-ply", drops: &[Names, Transforms, Textures, PaintLayers] },
    FormatRow { id: "stl", kind: "stdio.stl", extension: "stl", mime: "model/stl", drops: &[NGons, Names, Transforms, Uvs, Colors, Paint, Smoothing] },
    FormatRow { id: "stl-binary", kind: "stdio.stl", extension: "stl", mime: "model/stl", drops: &[NGons, Names, Transforms, Uvs, Colors, Paint, Smoothing] },
    FormatRow { id: "dwg", kind: "stdio.dwg", extension: "dwg", mime: "application/acad", drops: &[NGons, Names, Transforms, Uvs, Colors, Paint, Smoothing] },
    FormatRow { id: "dxf", kind: "stdio.dxf", extension: "dxf", mime: "image/vnd.dxf", drops: &[NGons, Transforms, Uvs, Colors, Paint, Smoothing] },
    FormatRow { id: "las", kind: "stdio.las", extension: "las", mime: "application/vnd.las", drops: &[Faces, Names, Transforms, Uvs, Colors, Paint, Smoothing] },
    FormatRow { id: "json", kind: "stdio.json", extension: "json", mime: "application/json", drops: &[Options] },
    FormatRow { id: "txt", kind: "stdio.txt", extension: "txt", mime: "text/plain", drops: &[Options] },
    FormatRow { id: "png", kind: "stdio.png", extension: "png", mime: "image/png", drops: &[Picture] },
];

fn row(format: &str) -> Result<&'static FormatRow, SceneError> {
    EXPORT_ROWS.iter().find(|row| row.id == format).ok_or_else(|| SceneError::new(LowpolyFaultKind::MediaFormat, format.to_string()))
}

/// 🔎️ Whether the chosen objects actually carry what `loss` names.
fn carries(loss: ExportLoss, snapshot: &LowpolySnapshot, chosen: &[SceneObject], options: &ExportOptions) -> bool {
    let faces = || chosen.iter().flat_map(|object| object.faces.iter());
    let corners = || faces().flat_map(|face| face.corners.iter());
    let documents = || snapshot.objects.iter().filter(|object| options.selection.as_ref().is_none_or(|ids| ids.contains(&object.id)));
    match loss {
        Picture | Faces => faces().next().is_some(),
        NGons => faces().any(|face| face.corners.len() > 3),
        Names => !chosen.is_empty(),
        Transforms => documents().any(|object| object.transform != LowpolyTransform::default()),
        Uvs => corners().any(|corner| corner.uv.is_some()),
        Colors => corners().any(|corner| corner.color.is_some()),
        Paint => chosen.iter().any(|object| object.texture.is_some()),
        PaintLayers => documents().any(|object| object.paint_layers.len() > 1),
        Textures => chosen.iter().filter(|object| object.texture.is_some()).count() > 1,
        Smoothing => faces().any(|face| face.smooth),
        Options => options.triangulate || options.up_axis == UpAxis::Z,
    }
}

/// 📄️ One file ready to save.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
    /// 🕳️ What this format could not hold of this document.
    pub losses: Vec<ExportLoss>,
}

fn split_name(name: &str) -> (&str, String) {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, extension.to_ascii_lowercase()),
        None => (name, String::new()),
    }
}

type Read = (Scene, Vec<(String, usize)>);

fn scene_of(stem: &str, extension: &str, bytes: &[u8], companion: import::obj::v3_0::any::Companion<'_>) -> Result<Read, SceneError> {
    let whole = |scene| (scene, Vec::new());
    match extension {
        "obj" => import::obj::v3_0::any::scene(bytes, stem, companion).map(|scene| (scene, obj_skipped(bytes))),
        "ply" => import::ply::v1_0::any::scene(bytes, stem, companion).map(whole),
        "stl" => import::stl::v_ascii::any::scene(bytes, stem).map(whole),
        "glb" | "gltf" => Ok((import::gltf::v2_0::any::scene(bytes)?, import::gltf::v2_0::any::skipped(bytes)?)),
        "dwg" => Ok((import::dwg::v_ac1024::any::scene(bytes, stem)?, import::dwg::v_ac1024::any::skipped(bytes)?)),
        "dxf" => import::dxf::v_r12::any::scene_and_skipped(bytes, stem),
        other => Err(SceneError::new(LowpolyFaultKind::MediaFormat, format!(".{other}"))),
    }
}

/// 🕳️ OBJ line and point elements, which have no surface.
fn obj_skipped(bytes: &[u8]) -> Vec<(String, usize)> {
    let count = |keyword: &[u8]| bytes.split(|byte| *byte == b'\n').filter(|line| line.trim_ascii_start().starts_with(keyword)).count();
    [("l", count(b"l ")), ("p", count(b"p "))].into_iter().filter(|(_, count)| *count > 0).map(|(kind, count)| (kind.to_string(), count)).collect()
}

fn read_model(name: &str, bytes: &[u8]) -> Result<Read, SceneError> {
    let (stem, extension) = split_name(name);
    let stem = if stem.trim().is_empty() { "Imported Mesh" } else { stem.trim() };
    if bytes.is_empty() {
        return Err(SceneError::unreadable("the file is empty"));
    }
    if extension != "zip" {
        return scene_of(stem, &extension, bytes, &|_| None);
    }
    let archive = decode_zip(bytes).map_err(|error| SceneError::unreadable(format!("ZIP: {error}")))?;
    let find = |file: &str| archive.entries.iter().find(|entry| split_name(&entry.name) == split_name(file)).map(|entry| entry.data.clone());
    let model = ["glb", "gltf", "obj", "ply", "stl", "dwg", "dxf"].iter().find_map(|wanted| archive.entries.iter().find(|entry| split_name(&entry.name).1 == *wanted)).ok_or_else(|| SceneError::new(LowpolyFaultKind::MediaFormat, "the ZIP holds no model file"))?;
    let (model_stem, model_extension) = split_name(&model.name);
    scene_of(model_stem, &model_extension, &model.data, &find)
}

/// 📥️ The scene of a picked or dropped model file; `name` supplies the format and the object name where the format has none.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Scene, SceneError> {
    Ok(read_model(name, bytes)?.0)
}

/// 🕳️ One thing an import left out or changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportLoss {
    Skipped { kinds: String, count: usize },
    DroppedFaces(usize),
    MergedParts(usize),
}

/// 📥️ The new objects of one import and what did not survive it.
#[derive(Clone, Debug)]
pub struct Imported {
    pub objects: Vec<LowpolyObject>,
    pub losses: Vec<ImportLoss>,
}

/// 📖️ A read file, not yet placed beside a document.
#[derive(Clone, Debug)]
pub enum Parsed {
    Scene(Scene, Vec<(String, usize)>),
    Document(LowpolySnapshot),
}

/// 📖️ Reads `name` in any format of [`IMPORT_EXTENSIONS`].
pub fn read_import(name: &str, bytes: &[u8]) -> Result<Parsed, SceneError> {
    let extension = split_name(name).1;
    if !matches!(extension.as_str(), "json" | "txt") {
        return read_model(name, bytes).map(|(scene, skipped)| Parsed::Scene(scene, skipped));
    }
    let document = match extension.as_str() {
        "json" => import::json::v_rfc8259::any::deserialize_bytes(bytes),
        _ => import::txt::v_utf_8::any::deserialize_bytes(bytes),
    }
    .map_err(|error| SceneError::unreadable(error.to_string()))?;
    Ok(Parsed::Document(document))
}

/// 📄️ The objects of a lowpoly document file, whole, with ids minted from `seed` and names unused by `existing`.
fn document_objects(document: LowpolySnapshot, existing: &[LowpolyObject], seed: &str) -> Result<Vec<LowpolyObject>, SceneError> {
    if document.objects.is_empty() {
        return Err(SceneError::new(LowpolyFaultKind::MediaEmpty, "the document holds no object"));
    }
    if existing.len() + document.objects.len() > MAXIMUM_OBJECTS {
        return Err(SceneError::new(LowpolyFaultKind::MediaFull, format!("{} objects", existing.len())));
    }
    if let Some(object) = document.objects.iter().find(|object| object.mesh.is_some() && object.mesh_state.is_none()) {
        return Err(SceneError::unreadable(format!("object {} is missing its managed mesh body", object.id)));
    }
    let faces: usize = document.objects.iter().filter_map(|object| object.mesh_state.as_ref()).map(|state| state.faces.len()).sum();
    if faces > MAXIMUM_IMPORT_FACES {
        return Err(SceneError::new(LowpolyFaultKind::MediaTooLarge, format!("{faces} faces")));
    }
    let mut ids: std::collections::HashSet<String> = existing.iter().map(|object| object.id.clone()).collect();
    let mut names: std::collections::HashSet<String> = existing.iter().map(|object| object.name.clone()).collect();
    let mut mint = import_ids(seed)?;
    Ok(document
        .objects
        .into_iter()
        .enumerate()
        .map(|(index, mut object)| {
            object.id = mint(index, &mut ids);
            object.mesh = object.mesh_state.as_ref().map(|state| managed_mesh_child_handle(&object.id, state)).or(object.mesh);
            let (base, mut suffix) = (object.name.clone(), 2);
            while !names.insert(object.name.clone()) {
                object.name = format!("{base} {suffix}");
                suffix += 1;
            }
            object
        })
        .collect())
}

/// 📥️ The objects `parsed` adds beside `existing`, their ids minted from `seed` ([`objects_from_scene`]).
pub fn place_import(parsed: Parsed, existing: &[LowpolyObject], seed: &str) -> Result<Imported, SceneError> {
    let (scene, skipped) = match parsed {
        Parsed::Document(document) => return Ok(Imported { objects: document_objects(document, existing, seed)?, losses: Vec::new() }),
        Parsed::Scene(scene, skipped) => (scene, skipped),
    };
    let parts = scene.objects.iter().filter(|part| !part.faces.is_empty()).count();
    let faces: usize = scene.objects.iter().map(|part| part.faces.len()).sum();
    let objects = objects_from_scene(scene, existing, seed)?;
    let kept: usize = objects.iter().filter_map(|object| object.mesh_state.as_ref()).map(|state| state.faces.len()).sum();
    let mut losses = Vec::new();
    if !skipped.is_empty() {
        losses.push(ImportLoss::Skipped { kinds: skipped.iter().map(|(kind, _)| kind.as_str()).collect::<Vec<_>>().join(", "), count: skipped.iter().map(|(_, count)| count).sum() });
    }
    if faces > kept {
        losses.push(ImportLoss::DroppedFaces(faces - kept));
    }
    if parts > MAXIMUM_OBJECTS.saturating_sub(existing.len()) {
        losses.push(ImportLoss::MergedParts(parts - objects.len() + 1));
    }
    Ok(Imported { objects, losses })
}

/// 📥️ [`read_import`] and [`place_import`] in one.
pub fn import_objects(name: &str, bytes: &[u8], existing: &[LowpolyObject], seed: &str) -> Result<Imported, SceneError> {
    place_import(read_import(name, bytes)?, existing, seed)
}

/// 🏷️ A portable file stem from the first exported object.
fn stem_of(snapshot: &LowpolySnapshot, options: &ExportOptions) -> String {
    let first = snapshot.objects.iter().find(|object| options.selection.as_ref().is_none_or(|ids| ids.contains(&object.id)));
    let stem: String = first.map_or("", |object| object.name.trim()).chars().take(48).map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c.to_ascii_lowercase() } else { '-' }).collect();
    if stem.is_empty() {
        "lowpoly".into()
    } else {
        stem
    }
}

fn packed(stem: &str, row: &FormatRow, main: Vec<u8>, companions: Vec<(String, Vec<u8>)>) -> Result<(String, &'static str, Vec<u8>), SceneError> {
    let name = format!("{stem}.{}", row.extension);
    if companions.is_empty() {
        return Ok((name, row.mime, main));
    }
    let mut zip = ZipSnapshot::default();
    zip.entries = std::iter::once((name, main)).chain(companions).map(|(name, data)| ZipEntry { name, data, ..ZipEntry::default() }).collect();
    Ok((format!("{stem}.zip"), "application/zip", encode_zip(&zip).map_err(|error| SceneError::unreadable(format!("ZIP: {error}")))?))
}

/// ✂️ The document with only the chosen objects, scaled; what the whole-document formats write.
fn chosen_document(snapshot: &LowpolySnapshot, options: &ExportOptions) -> LowpolySnapshot {
    let mut document = snapshot.clone();
    document.objects.retain(|object| options.selection.as_ref().is_none_or(|ids| ids.contains(&object.id)));
    if options.scale != 1.0 {
        for object in &mut document.objects {
            object.transform.scale = object.transform.scale.map(|v| v * options.scale);
            object.transform.position = object.transform.position.map(|v| v * options.scale);
        }
    }
    document
}

/// 📤️ One file holding the chosen objects in `format`; textures and material libraries travel with it in a ZIP.
pub fn export_file(snapshot: &LowpolySnapshot, format: &str, options: &ExportOptions) -> Result<ExportedFile, SceneError> {
    let row = row(format)?;
    let chosen = export_objects(snapshot, options)?;
    let document_format = matches!(format, "json" | "txt");
    if !document_format && chosen.iter().all(|object| object.faces.is_empty()) {
        return Err(SceneError::new(LowpolyFaultKind::MediaEmpty, "nothing to export"));
    }
    let stem = stem_of(snapshot, options);
    let text = |error: semio_framework_diagnostic::TextError| SceneError::unreadable(error.to_string());
    let single = |bytes: Vec<u8>| Ok::<_, SceneError>((format!("{stem}.{}", row.extension), row.mime, bytes));
    let (name, mime, bytes) = match format {
        "glb" => single(export::gltf::v2_0::any::export(snapshot, options)?)?,
        "obj" => {
            let bundle = export::obj::v3_0::any::export(snapshot, options, &stem)?;
            let mut companions = bundle.textures;
            companions.extend(bundle.mtl.map(|mtl| (format!("{stem}.mtl"), mtl.into_bytes())));
            packed(&stem, row, semio_s_artifact_stdio_obj::engine::encode_obj(&bundle.obj).map_err(SceneError::unreadable)?.into_bytes(), companions)?
        }
        "ply" | "ply-binary" => {
            let bundle = export::ply::v1_0::any::export(snapshot, options, &stem)?;
            packed(&stem, row, export::ply::v1_0::any::encode(&bundle.ply, format == "ply-binary")?, bundle.textures)?
        }
        "stl" | "stl-binary" => single(export::stl::v_ascii::any::export(snapshot, options, format == "stl-binary")?)?,
        "dwg" => single(export::dwg::v_ac1024::any::serialize_with(&chosen_document(snapshot, options), &ExportOptions { selection: None, scale: 1.0, ..options.clone() }).map_err(text)?)?,
        "dxf" => single(export::dxf::v_r12::any::serialize_with(snapshot, options).map_err(text)?)?,
        "las" => single(export::las::v1_0::any::serialize_bytes(&chosen_document(snapshot, options)).map_err(text)?)?,
        "json" => single(export::json::v_rfc8259::any::serialize_bytes(&chosen_document(snapshot, options)).map_err(text)?)?,
        "txt" => single(export::txt::v_utf_8::any::serialize_bytes(&chosen_document(snapshot, options)).map_err(text)?)?,
        _ => single(export::png::v1_2::any::serialize_bytes(&chosen_document(snapshot, options)).map_err(text)?)?,
    };
    let losses = row.drops.iter().copied().filter(|loss| carries(*loss, snapshot, &chosen, options)).collect();
    Ok(ExportedFile { name, mime, bytes, losses })
}
