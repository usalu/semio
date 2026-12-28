//! 🗂️ What the puzzle editors share around [`crate::export_assembly`] and [`crate::import_part`]: the shipped meshes as package
//! assets, geometry resolution by mesh url, the kind of an opened file, segmented downloads and the loss notice.

use crate::{part_bytes, Language, Loss};
use semio_plugin::app::{ArtifactDownloadOutput, ArtifactOutputChunks};
use semio_plugin::Fault;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::decode_data_uri;
use std::borrow::Cow;

/// 🥽️ Every catalog mesh the shipped puzzle 3d and 5d examples name: public url, repository-relative source, size, SHA-256.
pub const MESH_ASSETS: &[(&str, &str, u64, &str)] = &[
    ("/mesh/🧊️base.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🧱️bases/⬛️plain-shape/🧊️base.glb", 284436, "fde5b95753818422b0fe9011c54053210e4ad35adb06ba44f600a777d0669a16"),
    ("/mesh/🧊️base_blob.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🧱️bases/🫧️blob/🧊️base_blob.glb", 169704, "a1822a07e75fb11a84f1c6af4f06c2e70fd7b89a6719291c2c0ec5b79dad6a3c"),
    ("/mesh/🧊️bridge.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🌉️bridge/🧊️bridge.glb", 367772, "92f82534b483e6cbe45a6adfd2ea2c6f534f09d90e55f785101c0ee9f837dd26"),
    ("/mesh/🧊️capital.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🏛️capitals/▫️square/🧊️capital.glb", 21472, "2e2a51c48083983526c657e1c103c29549644e8381636cf79fd0682b28a7f06c"),
    ("/mesh/🧊️capsule-with-balcony_J.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🏞️balconies/🪝️j/🧊️capsule-with-balcony_J.glb", 771728, "83468ed88d68d0807682c6cefc4c4fc608bafe0f0da599892d7f1e8d7c92e95f"),
    ("/mesh/🧊️capsule-with-balcony_L.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🏞️balconies/📐️l/🧊️capsule-with-balcony_L.glb", 771728, "83468ed88d68d0807682c6cefc4c4fc608bafe0f0da599892d7f1e8d7c92e95f"),
    ("/mesh/🧊️capsule-with-balcony_backslash.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🏞️balconies/↘️backslash/🧊️capsule-with-balcony_backslash.glb", 771728, "83468ed88d68d0807682c6cefc4c4fc608bafe0f0da599892d7f1e8d7c92e95f"),
    ("/mesh/🧊️capsule-with-balcony_s.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🏞️balconies/🐍️s/🧊️capsule-with-balcony_s.glb", 771728, "83468ed88d68d0807682c6cefc4c4fc608bafe0f0da599892d7f1e8d7c92e95f"),
    ("/mesh/🧊️capsule-with-balcony_slash.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🏞️balconies/↗️slash/🧊️capsule-with-balcony_slash.glb", 771728, "83468ed88d68d0807682c6cefc4c4fc608bafe0f0da599892d7f1e8d7c92e95f"),
    ("/mesh/🧊️capsule_J.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/💊️capsules/🪝️j/🧊️capsule_J.glb", 128728, "aa2ac5ae3306b48f3001668e250b0f774a3bf29c56c28440130c2b2de5518592"),
    ("/mesh/🧊️capsule_L.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/💊️capsules/📐️l/🧊️capsule_L.glb", 128760, "5a2fc5b8e4a1cbdac8e22fbe96be4dadc09fbd7790536a58c084182af8e78cc1"),
    ("/mesh/🧊️capsule_backslash.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/💊️capsules/↘️backslash/🧊️capsule_backslash.glb", 127248, "2aaddbffd823625f7f86487971cbf3d290f1e50f6f8c19522bdf19fc5f96b1cc"),
    ("/mesh/🧊️capsule_p.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/💊️capsules/🅿️p/🧊️capsule_p.glb", 128264, "ec924d09740ccc3b9c83be8a01076b40dc971dae416f407d78e2a10ac61e98a0"),
    ("/mesh/🧊️capsule_s.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/💊️capsules/🐍️s/🧊️capsule_s.glb", 128512, "16b5fe5f4bfc9b08e0b13fc2da68a31069d73dd9ce7fc037de9426a533a9919c"),
    ("/mesh/🧊️capsule_slash.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/💊️capsules/↗️slash/🧊️capsule_slash.glb", 128480, "f2b1fbf990658cf0aba0561322f1fab2b63573f4851f3c6c20dd157b0c90cb7e"),
    ("/mesh/🧊️hexagonal-cut-concrete-forest-left.glb", "🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/◀️hexagonal-cut-concrete-forest-left.glb", 86112, "3e7a899f252df311a7f0423f86c1628500f1237f5b63c800564137abe29a9ea2"),
    ("/mesh/🧊️hexagonal-cut-concrete-forest-right.glb", "🧰️framework/🔨️modules/🖼️assets/🏚️abbau-aufbau/▶️hexagonal-cut-concrete-forest-right.glb", 86072, "9b2d40c628226706b598e147d9e352aaba5962b070149ae7861f3058938a3853"),
    ("/mesh/🧊️tambour.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🥁️tambours/🧱️standard/🧊️tambour.glb", 28460, "c0846ad829520b4a6d01aacdb3167a99fefa5cf6adbf2504740412331bb38595"),
    ("/mesh/🧊️tambour_first-storey.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🥁️tambours/🌱️first-storey/🧊️tambour_first-storey.glb", 19696, "8d68f9edfe5c9ab80f05539295b3e2c28bab95b17aafb763fe3c070ac118b139"),
    ("/mesh/🧊️tambour_last-storey.glb", "🧰️framework/🔨️modules/🖼️assets/🌱️metabolism/🎨️representation/🥁️tambours/🏁️last-storey/🧊️tambour_last-storey.glb", 18372, "784b424340292b4fd544bd34d0ecf987f270725601d8178a64c86530484e3f0a"),
];

/// 📦️ The package asset declarations of [`MESH_ASSETS`], for `PluginBuilder::asset`.
pub fn mesh_asset_declarations() -> Vec<semio_framework::AssetDeclaration> {
    MESH_ASSETS
        .iter()
        .map(|(_, name, size_bytes, sha256)| semio_framework::AssetDeclaration { name: (*name).to_string(), media_type: semio_framework::MediaType { class: semio_framework::MediaClass::ThreeD, form: semio_framework::MediaForm::Mesh }, size_bytes: *size_bytes, sha256: (*sha256).to_string() })
        .collect()
}

/// 🔎️ The glTF bytes behind a mesh url: a `data:` part, or a catalog mesh the host delivered as a package asset.
pub fn mesh_bytes(url: &str) -> Option<Cow<'static, [u8]>> {
    if url.starts_with("data:") {
        return part_bytes(url).map(Cow::Owned);
    }
    let (_, name, _, _) = MESH_ASSETS.iter().find(|(known, _, _, _)| *known == url)?;
    semio_plugin::reactor::package_asset(name).map(Cow::Borrowed)
}

/// 📄️ What an opened or dropped file holds.
#[derive(Clone, Debug, PartialEq)]
pub enum Upload {
    Document(String),
    Archive(Vec<u8>),
    Part(Vec<u8>),
}

/// 🔍️ Sorts the payload of a file open (`data:` URL or plain text) by content and name; `None` when it cannot be decoded.
pub fn upload(name: &str, payload: &str) -> Option<Upload> {
    let bytes = if payload.starts_with("data:") { decode_data_uri(payload).ok()? } else { payload.as_bytes().to_vec() };
    classify_upload(name, bytes)
}

/// 🧭️ Dispatches already-decoded transport bytes to the matching file format.
pub fn classify_upload(name: &str, bytes: Vec<u8>) -> Option<Upload> {
    let name = name.to_ascii_lowercase();
    if bytes.starts_with(b"glTF") || name.ends_with(".gltf") || name.ends_with(".glb") {
        return Some(Upload::Part(bytes));
    }
    if bytes.starts_with(b"PK") {
        return Some(Upload::Archive(bytes));
    }
    String::from_utf8(bytes).ok().map(Upload::Document)
}

/// 🏷️ The object name a picked file gives its part: the file name without directories and extension.
pub fn part_name(name: &str) -> String {
    let leaf = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let stem = leaf.rsplit_once('.').map_or(leaf, |(stem, _)| stem);
    if stem.is_empty() { "part".to_string() } else { stem.to_string() }
}

/// 📤️ One file as a segmented download of up to [`ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES`], carrying its loss notice.
pub fn download(filename: String, media_type: &str, bytes: &[u8], notice: Option<String>) -> Result<ArtifactDownloadOutput, Fault> {
    let chunks = ArtifactOutputChunks::new(ArtifactOutputChunks::admit_maximum(bytes.len())?);
    for page in bytes.chunks(ArtifactOutputChunks::CHUNK_BYTES) {
        chunks.push(page.to_vec())?;
    }
    chunks.seal()?;
    ArtifactDownloadOutput::new(filename, media_type, Some("identity".into()), chunks)?.with_notices(notice.into_iter().collect())
}

/// 🌍️ The notice language of a shell locale; `None` for a locale without one.
pub fn language(locale: &str) -> Option<Language> {
    match locale.split(['-', '_']).next() {
        Some("en") => Some(Language::En),
        Some("de") => Some(Language::De),
        _ => None,
    }
}

/// 📣️ One notice naming every loss of an export, including the document rows that are not geometry.
pub fn loss_notice(losses: &[Loss], not_exported: usize, language: Language) -> Option<String> {
    let mut lines: Vec<String> = losses.iter().map(|loss| loss.message(language)).collect();
    if not_exported > 0 {
        lines.push(match language {
            Language::En => format!("{not_exported} target volume(s) and reference(s) are not geometry and were not exported"),
            Language::De => format!("{not_exported} Zielvolumen und Referenz(en) sind keine Geometrie und wurden nicht exportiert"),
        });
    }
    (!lines.is_empty()).then(|| lines.join("\n"))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
