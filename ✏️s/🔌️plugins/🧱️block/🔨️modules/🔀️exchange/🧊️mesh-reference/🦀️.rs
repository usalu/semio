//! 🧊️ Pure mesh input preparation for a checked byte-file mover.

use super::{opened, part_representation, representation_with_url, AssemblyFormat, Refusal, Upload};
use semio_framework_replication::{parse_byte_file_url, ByteReference, ByteTreeWriter, BYTE_CHUNK_BYTES, BYTE_FILE_URL_SCHEME};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::GlbChunkCursor;
use semio_s_plugin_block::BlockRepresentation;

/// 🧬️ The staged mesh command input contract.
pub const IMPORT_MESH_SCHEMA: &str = include_str!("🧬️schema/🔣️.json");

/// 📏️ Reads the length only from a canonical retained byte-file URL.
pub fn byte_file_length(url: &str) -> Option<u64> { parse_byte_file_url(url).map(|reference| reference.byte_size) }

/// 📎️ The checked byte tree of one immutable GLB supplied by the caller’s original media loan.
pub struct VerifiedMeshRoot(ByteReference);

/// 🔎️ Rebuilds the canonical tree a picked GLB must name, without accepting a URL as evidence.
pub struct MeshRootVerification<'source> {
    source: &'source [u8],
    expected: ByteReference,
    layout: Option<GlbChunkCursor>,
    tree: Option<ByteTreeWriter>,
    offset: usize,
}

impl<'source> MeshRootVerification<'source> {
    /// 🔗️ Borrows the exact normalized original and requires the claim to have the original extent.
    pub fn start(source: &'source [u8], claim: &str) -> Result<Self, Refusal> {
        let expected = parse_byte_file_url(claim).filter(|file| file.byte_size == source.len() as u64).ok_or(Refusal::Unreadable)?;
        let layout = GlbChunkCursor::start(source).map_err(|_| Refusal::Unreadable)?;
        Ok(Self { source, expected, layout: Some(layout), tree: Some(ByteTreeWriter::default()), offset: 0 })
    }

    /// 🧱️ Verifies one GLB chunk header or hashes at most one byte-tree chunk per call.
    pub fn step(&mut self) -> Result<Option<VerifiedMeshRoot>, Refusal> {
        if let Some(layout) = self.layout.as_mut() {
            if layout.advance(self.source).map_err(|_| Refusal::Unreadable)? {
                let ranges = self.layout.take().ok_or(Refusal::Unreadable)?.finish().map_err(|_| Refusal::Unreadable)?;
                if ranges.json.is_empty() { self.tree = None; return Err(Refusal::Unreadable); }
            }
            return Ok(None);
        }
        let tree = self.tree.as_mut().ok_or(Refusal::Unreadable)?;
        let end = (self.offset + BYTE_CHUNK_BYTES).min(self.source.len());
        let discard = &mut |_, _| {};
        tree.push(&self.source[self.offset..end], discard).map_err(|_| Refusal::TooLarge)?;
        self.offset = end;
        if end != self.source.len() { return Ok(None); }
        let actual = self.tree.take().ok_or(Refusal::Unreadable)?.finish(discard).map_err(|_| Refusal::Unreadable)?;
        if actual != self.expected { return Err(Refusal::Unreadable); }
        Ok(Some(VerifiedMeshRoot(actual)))
    }
}

/// 🗂️ Prepares one checked mesh as a representation without accepting whole-document formats.
/// The caller must retain the verified file’s tree under the destination before publishing this edit.
pub fn mesh_representation(name: &str, payload: &str, existing: &[&str], original: Option<&VerifiedMeshRoot>) -> Result<BlockRepresentation, Refusal> {
    let extension = name.rsplit_once('.').map(|(_, extension)| extension).unwrap_or_default();
    if !matches!(AssemblyFormat::from_extension(extension), Some(AssemblyFormat::Glb | AssemblyFormat::Gltf | AssemblyFormat::Obj | AssemblyFormat::Stl | AssemblyFormat::Ply)) { return Err(Refusal::Unreadable); }
    if let Some(reason) = payload.strip_prefix("semio-refused:") {
        return Err(if reason == "too-large" { Refusal::TooLarge } else { Refusal::Unreadable });
    }
    if payload.starts_with(BYTE_FILE_URL_SCHEME) {
        if original.is_none_or(|file| parse_byte_file_url(payload) != Some(file.0)) { return Err(Refusal::Unreadable); }
        return Ok(representation_with_url(name, payload.to_string(), existing));
    }
    match opened(name, payload)? {
        Upload::Part(bytes) => part_representation(name, &bytes, existing),
        _ => Err(Refusal::Unreadable),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
