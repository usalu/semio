//! 🔀️ Files in and out of the editor: picks the format leaf by extension or format id, packs an export that needs companion files into one ZIP, and reads such a ZIP back.
use semio_s_artifact_lowpoly_lowpoly_model::faults::LowpolyFaultKind;
use crate::export::serializers::artifacts as export;
use crate::import::deserializers::artifacts as import;
use crate::scene::{export_objects, ExportOptions, Scene, SceneError};
use semio_s_artifact_lowpoly_lowpoly_model::snapshot::LowpolySnapshot;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{encode_zip, open_zip_directory, plan_zip_entry};
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::schema::snapshot::{ZipEntry, ZipSnapshot};

/// 📎️ The extensions a file picker or a drop may hand to [`import_file`].
pub const IMPORT_EXTENSIONS: [&str; 7] = [".glb", ".gltf", ".obj", ".ply", ".stl", ".zip", ".dwg"];
/// 📤️ The format ids [`export_file`] takes.
pub const EXPORT_FORMATS: [&str; 9] = ["glb", "obj", "ply", "ply-binary", "stl", "stl-binary", "dwg", "las", "png"];

/// 🧮️ What a ZIP may unpack to; a few megabytes of deflate can otherwise expand without bound.
pub const MAXIMUM_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;

/// 📄️ One file ready to save.
#[derive(Clone, Debug, PartialEq)]
pub struct ExportedFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

fn split_name(name: &str) -> (&str, String) {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match name.rsplit_once('.') {
        Some((stem, extension)) => (stem, extension.to_ascii_lowercase()),
        None => (name, String::new()),
    }
}

fn scene_of(stem: &str, extension: &str, bytes: &[u8], companion: import::obj::v3_0::any::Companion<'_>) -> Result<Scene, SceneError> {
    match extension {
        "obj" => import::obj::v3_0::any::scene(bytes, stem, companion),
        "ply" => import::ply::v1_0::any::scene(bytes, stem, companion),
        "stl" => import::stl::v_ascii::any::scene(bytes, stem),
        "glb" | "gltf" => import::gltf::v2_0::any::scene(bytes),
        "dwg" => import::dwg::v_ac1024::any::scene(bytes, stem),
        other => Err(SceneError::new(LowpolyFaultKind::MediaFormat, format!(".{other}"))),
    }
}

/// 🎒️ The members of a ZIP, inflated only up to their declared sizes and [`MAXIMUM_ARCHIVE_BYTES`] in all.
fn unpack(bytes: &[u8]) -> Result<Vec<ZipEntry>, SceneError> {
    let broken = |error: String| SceneError::unreadable(format!("ZIP: {error}"));
    let directory = open_zip_directory(bytes).map_err(|error| broken(error.to_string()))?;
    let mut entries = Vec::new();
    let mut position = directory.offset;
    let mut total = 0usize;
    for _ in 0..directory.count {
        let (plan, next) = plan_zip_entry(bytes, position).map_err(|error| broken(error.to_string()))?;
        position = next;
        total = total.saturating_add(plan.uncompressed_size);
        if total > MAXIMUM_ARCHIVE_BYTES {
            return Err(SceneError::new(LowpolyFaultKind::MediaTooLarge, format!("the ZIP unpacks to more than {MAXIMUM_ARCHIVE_BYTES} bytes")));
        }
        let payload = bytes.get(plan.payload.clone()).ok_or_else(|| broken("a member lies outside the archive".into()))?;
        let raw = if plan.deflated { semio_framework_deflate::inflate(payload, plan.uncompressed_size).map_err(|error| broken(format!("{error:?}")))? } else { payload.to_vec() };
        let checksum = semio_framework_deflate::zip_archive::crc32(&raw);
        entries.push(plan.finish(raw, checksum).map_err(|error| broken(error.to_string()))?);
    }
    Ok(entries)
}

/// 📥️ The scene of a picked or dropped file; `name` supplies the format and the object name where the format has none.
pub fn import_file(name: &str, bytes: &[u8]) -> Result<Scene, SceneError> {
    let (stem, extension) = split_name(name);
    let stem = if stem.trim().is_empty() { "Imported Mesh" } else { stem.trim() };
    if bytes.is_empty() {
        return Err(SceneError::unreadable("the file is empty"));
    }
    if extension != "zip" {
        return scene_of(stem, &extension, bytes, &|_| None);
    }
    let archive = unpack(bytes)?;
    let find = |file: &str| archive.iter().find(|entry| split_name(&entry.name) == split_name(file)).map(|entry| entry.data.clone());
    let model = ["glb", "gltf", "obj", "ply", "stl"].iter().find_map(|wanted| archive.iter().find(|entry| split_name(&entry.name).1 == *wanted)).ok_or_else(|| SceneError::new(LowpolyFaultKind::MediaFormat, "the ZIP holds no model file"))?;
    let (model_stem, model_extension) = split_name(&model.name);
    scene_of(model_stem, &model_extension, &model.data, &find)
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

fn packed(stem: &str, extension: &str, mime: &'static str, main: Vec<u8>, companions: Vec<(String, Vec<u8>)>) -> Result<ExportedFile, SceneError> {
    let name = format!("{stem}.{extension}");
    if companions.is_empty() {
        return Ok(ExportedFile { name, mime, bytes: main });
    }
    let mut zip = ZipSnapshot::default();
    zip.entries = std::iter::once((name, main)).chain(companions).map(|(name, data)| ZipEntry { name, data, ..ZipEntry::default() }).collect();
    Ok(ExportedFile { name: format!("{stem}.zip"), mime: "application/zip", bytes: encode_zip(&zip).map_err(|error| SceneError::unreadable(format!("ZIP: {error}")))? })
}

/// 📤️ One file holding the chosen objects in `format`; textures and material libraries travel with it in a ZIP.
pub fn export_file(snapshot: &LowpolySnapshot, format: &str, options: &ExportOptions) -> Result<ExportedFile, SceneError> {
    let chosen = export_objects(snapshot, options)?;
    if chosen.iter().all(|object| object.faces.is_empty()) {
        return Err(SceneError::new(LowpolyFaultKind::MediaEmpty, "nothing to export"));
    }
    let stem = stem_of(snapshot, options);
    let text = |error: semio_framework_diagnostic::TextError| SceneError::unreadable(error.to_string());
    let applied = ExportOptions { apply_transforms: true, ..options.clone() };
    let single = |extension: &str, mime: &'static str, bytes: Vec<u8>| Ok(ExportedFile { name: format!("{stem}.{extension}"), mime, bytes });
    match format {
        "glb" => single("glb", "model/gltf-binary", export::gltf::v2_0::any::export(snapshot, options)?),
        "obj" => {
            let bundle = export::obj::v3_0::any::export(snapshot, options, &stem)?;
            let mut companions = bundle.textures;
            companions.extend(bundle.mtl.map(|mtl| (format!("{stem}.mtl"), mtl.into_bytes())));
            packed(&stem, "obj", "model/obj", semio_s_artifact_stdio_obj::engine::encode_obj(&bundle.obj).into_bytes(), companions)
        }
        "ply" | "ply-binary" => {
            let bundle = export::ply::v1_0::any::export(snapshot, options, &stem)?;
            packed(&stem, "ply", "application/x-ply", export::ply::v1_0::any::encode(&bundle.ply, format == "ply-binary")?, bundle.textures)
        }
        "stl" | "stl-binary" => single("stl", "model/stl", export::stl::v_ascii::any::export(snapshot, options, format == "stl-binary")?),
        "dwg" | "las" | "png" => {
            let mut chosen_document = snapshot.clone();
            chosen_document.objects.retain(|object| applied.selection.as_ref().is_none_or(|ids| ids.contains(&object.id)));
            if options.scale != 1.0 {
                for object in &mut chosen_document.objects {
                    object.transform.scale = object.transform.scale.map(|v| v * options.scale);
                    object.transform.position = object.transform.position.map(|v| v * options.scale);
                }
            }
            match format {
                "dwg" => single("dwg", "application/acad", export::dwg::v_ac1024::any::serialize_bytes(&chosen_document).map_err(text)?),
                "las" => single("las", "application/vnd.las", export::las::v1_0::any::serialize_bytes(&chosen_document).map_err(text)?),
                _ => single("png", "image/png", export::png::v1_2::any::serialize_bytes(&chosen_document).map_err(text)?),
            }
        }
        other => Err(SceneError::new(LowpolyFaultKind::MediaFormat, other.to_string())),
    }
}
