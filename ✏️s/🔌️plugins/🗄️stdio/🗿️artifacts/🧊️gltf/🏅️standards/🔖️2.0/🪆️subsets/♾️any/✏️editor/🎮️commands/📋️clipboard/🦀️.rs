//! 📋️ Copy, cut and paste of nodes with everything they use, through the framework clipboard. The fragment is a self-contained
//! glTF document; one too large for the platform clipboard stays in this session and the clipboard carries its digest.

use super::{chosen_nodes, selection_write};
use crate::viewer::gltf::surface::faults::refuse;
use crate::viewer::gltf::surface::{entity_id, entity_index};
use semio_framework::kernel::{ClipboardError, ClipboardFragment, CLIPBOARD_TEXT_MAX_BYTES};
use semio_plugin::{Emit, MediaClass, MediaForm, MediaType, NoDraftMutation};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::serialize_gltf_document;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::parse_gltf_document;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::composite;
use semio_s_artifact_stdio_gltf_mutations::standards::v2_0::subsets::any::schema::mutations::GltfMutation;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, PoisonError};

/// 🏷️ The fragment schema of copied glTF nodes.
pub const SCHEMA: &str = "stdio.gltf.nodes";
const SESSION: &str = "semio-gltf-session:";

/// 🗃️ The one copied document that did not fit the platform clipboard, under its digest.
static HELD: Mutex<Option<(String, String)>> = Mutex::new(None);

/// 🗂️ What a clipboard emission of this editor carries.
pub type ClipboardEmit<C> = Emit<GltfMutation, C, NoDraftMutation>;

/// 🎨️ The media type of copied nodes.
pub fn media_type() -> MediaType {
    MediaType { class: MediaClass::ThreeD, form: MediaForm::Document }
}

fn refused(key: &str) -> ClipboardError {
    ClipboardError::Refused(refuse(key))
}

fn nodes(snapshot: &GltfSnapshot, selected: &[String]) -> Result<Vec<usize>, ClipboardError> {
    let nodes = chosen_nodes(&snapshot.document, selected);
    if nodes.is_empty() { Err(ClipboardError::EmptySelection) } else { Ok(nodes) }
}

/// 🧳️ The clipboard text of `document`: itself when it fits `limit`, else its digest with the document held in this session.
fn carried(document: String, limit: usize) -> String {
    if document.len() <= limit {
        return document;
    }
    let mut hasher = DefaultHasher::new();
    document.hash(&mut hasher);
    let token = format!("{SESSION}{:016x}", hasher.finish());
    *HELD.lock().unwrap_or_else(PoisonError::into_inner) = Some((token.clone(), document));
    token
}

fn document_of(text: &str) -> Result<String, ClipboardError> {
    if !text.starts_with(SESSION) {
        return Ok(text.to_string());
    }
    HELD.lock().unwrap_or_else(PoisonError::into_inner).as_ref().filter(|(token, _)| token == text).map(|(_, document)| document.clone()).ok_or_else(|| refused("the clipboard content is from another session"))
}

/// 📤️ The selected nodes with their subtrees as a fragment.
pub fn copy(snapshot: &GltfSnapshot, selected: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    let nodes = nodes(snapshot, selected)?;
    let subset = composite::extract_nodes(snapshot, &nodes).map_err(|error| refused(error.code))?;
    let document = String::from_utf8(serialize_gltf_document(&subset)).map_err(|error| ClipboardError::ParseFailed(error.to_string()))?;
    let count = selected.iter().filter(|id| entity_index(id, "node").is_some()).count();
    Ok(ClipboardFragment { schema: SCHEMA.into(), media_type: media_type(), dsl_text: carried(document, CLIPBOARD_TEXT_MAX_BYTES), pack_bytes: None, source_app: source.into(), label: format!("{count} × glTF") })
}

fn removal(snapshot: &GltfSnapshot, selected: &[String]) -> Result<Vec<GltfMutation>, ClipboardError> {
    composite::delete_nodes(snapshot, &nodes(snapshot, selected)?, false).map_err(|error| refused(error.code))
}

/// ✂️ The fragment of a cut, refused when the nodes cannot be removed.
pub fn cut_copy(snapshot: &GltfSnapshot, selected: &[String], source: &str) -> Result<ClipboardFragment, ClipboardError> {
    removal(snapshot, selected)?;
    copy(snapshot, selected, source)
}

/// ✂️ One undo step removing the cut nodes, leaving nothing selected.
pub fn cut<C>(snapshot: &GltfSnapshot, selected: &[String]) -> ClipboardEmit<C> {
    match removal(snapshot, selected) {
        Ok(mutations) => ClipboardEmit { artifact_mutations: mutations, interaction_writes: vec![selection_write(Vec::new())], ..Default::default() },
        Err(_) => ClipboardEmit::default(),
    }
}

/// 📥️ One undo step adding the copied nodes to the shown scene where they stood, and selecting them.
pub fn paste<C>(snapshot: &GltfSnapshot, fragment: &ClipboardFragment) -> Result<ClipboardEmit<C>, ClipboardError> {
    if fragment.schema != SCHEMA {
        return Err(ClipboardError::IncompatibleMediaType(fragment.media_type.clone()));
    }
    let source = parse_gltf_document(document_of(&fragment.dsl_text)?.as_bytes()).map_err(ClipboardError::ParseFailed)?;
    let mutations = composite::paste_nodes(snapshot, &source).map_err(|error| refused(error.code))?;
    let roots = composite::created_roots(snapshot, &mutations).into_iter().map(|node| entity_id("node", node)).collect();
    Ok(ClipboardEmit { artifact_mutations: mutations, interaction_writes: vec![selection_write(roots)], ..Default::default() })
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
