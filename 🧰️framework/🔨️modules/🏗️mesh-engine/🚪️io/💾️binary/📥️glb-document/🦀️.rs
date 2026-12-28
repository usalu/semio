//! 📥️ Borrowed GLB container scanning and caller-funded JSON document intake.

use super::{json, MeshData};
use super::glb_scene::{SceneCursor, SceneStep};
use semio_framework_value::{RetainedAllocationEffect, retained_clone::RetainedCloneProgress};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeContinuation, NativeDecodeControl};

const MAXIMUM_DOCUMENT_ALLOCATED_BYTES: usize = 256 * 1024 * 1024;

#[derive(Default, semio_framework_value_derive::RetireOwned)]
pub(super) struct GlbChunks {
    length: Option<usize>,
    at: usize,
    json: Option<[usize; 2]>,
    bin: Option<[usize; 2]>,
}

impl GlbChunks {
    pub(super) fn step(&mut self, bytes: &[u8]) -> Result<bool, String> {
        let Some(length) = self.length else {
            let header = bytes.get(..12).filter(|header| header.starts_with(b"glTF")).ok_or("glb: bad magic, expected 'glTF'")?;
            let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
            if version != 2 {
                return Err(format!("glb: unsupported version {version}, only 2 is supported"));
            }
            self.length = Some(u32::from_le_bytes(header[8..12].try_into().unwrap()) as usize);
            self.at = 12;
            return Ok(false);
        };
        let header_end = self.at.checked_add(8).ok_or("glb: invalid chunk header")?;
        if self.at >= length || header_end > bytes.len() {
            self.json(bytes)?;
            return Ok(true);
        }
        let header = &bytes[self.at..header_end];
        let size = u32::from_le_bytes(header[..4].try_into().unwrap()) as usize;
        let end = header_end.checked_add(size).filter(|end| *end <= bytes.len()).ok_or("glb: chunk length exceeds buffer")?;
        match &header[4..8] {
            b"JSON" if self.json.is_none() => self.json = Some([header_end, end]),
            b"BIN\0" if self.bin.is_none() => self.bin = Some([header_end, end]),
            _ => {}
        }
        self.at = end;
        Ok(false)
    }

    pub(super) fn json<'a>(&self, bytes: &'a [u8]) -> Result<&'a [u8], String> {
        self.json.and_then(|[start, end]| bytes.get(start..end)).ok_or_else(|| "glb: missing JSON chunk".to_owned())
    }

    pub(super) fn bin<'a>(&self, bytes: &'a [u8]) -> Option<&'a [u8]> {
        self.bin.and_then(|[start, end]| bytes.get(start..end))
    }
}

/// 🔎️ Locates an embedded buffer view by requesting only container headers and JSON metadata.
pub struct GlbAttachmentLocator {
    length: usize,
    at: usize,
    chunks: usize,
    json: Option<std::ops::Range<usize>>,
    bin: Option<std::ops::Range<usize>>,
}

impl GlbAttachmentLocator {
    /// 📏️ Binds the locator to the verified file extent.
    pub fn new(length: usize) -> Result<Self, String> {
        if length < 20 || u32::try_from(length).is_err() {
            return Err("GLB attachment requires a complete binary container".into());
        }
        Ok(Self { length, at: 0, chunks: 0, json: None, bin: None })
    }

    /// 📥️ The next exact header to read. Chunk bodies are skipped.
    pub fn next_header(&self) -> Option<std::ops::Range<usize>> {
        (self.at < self.length).then(|| self.at..self.at + if self.at == 0 { 12 } else { 8 })
    }

    /// 🧾️ Accepts the requested header without reading its payload.
    pub fn accept_header(&mut self, bytes: &[u8]) -> Result<(), String> {
        const MAX_CHUNKS: usize = 128;
        const MAX_METADATA_BYTES: usize = 65_536;
        let range = self.next_header().ok_or("GLB attachment headers are complete")?;
        if bytes.len() != range.len() {
            return Err("GLB attachment has an incomplete header".into());
        }
        if self.at == 0 {
            if &bytes[..4] != b"glTF" || header_word(bytes, 4) != 2 || header_word(bytes, 8) != self.length {
                return Err("GLB attachment requires a complete version 2 binary container".into());
            }
            self.at = range.end;
            return Ok(());
        }
        let size = header_word(bytes, 0);
        let chunk = &bytes[4..];
        let end = range.end.checked_add(size).filter(|end| *end <= self.length)
            .ok_or("GLB attachment chunk exceeds its container")?;
        if self.chunks == MAX_CHUNKS || size % 4 != 0 || (end != self.length && self.length - end < 8) {
            return Err("GLB attachment container has invalid or excessive chunks".into());
        }
        if self.chunks == 0 && chunk != b"JSON" {
            return Err("GLB attachment requires JSON first".into());
        }
        match chunk {
            b"JSON" if self.json.is_none() && (1..=MAX_METADATA_BYTES).contains(&size) => self.json = Some(range.end..end),
            b"JSON" => return Err("GLB attachment has repeated or invalid JSON metadata".into()),
            b"BIN\0" if self.bin.is_none() => self.bin = Some(range.end..end),
            b"BIN\0" => return Err("GLB attachment has repeated BIN chunks".into()),
            _ => {}
        }
        self.chunks += 1;
        self.at = end;
        Ok(())
    }

    /// 🗺️ The exact range of metadata after the container has been checked.
    pub fn metadata_range(&self) -> Result<std::ops::Range<usize>, String> {
        if self.at != self.length {
            return Err("GLB attachment container has incomplete chunks".into());
        }
        self.json.clone().ok_or_else(|| "GLB attachment lacks JSON metadata".into())
    }

    /// 📎️ Resolves the attachment's file range from the verified metadata bytes.
    pub fn locate(&self, metadata: &[u8], name: &str, maximum: usize) -> Result<Option<std::ops::Range<usize>>, String> {
        if metadata.len() != self.metadata_range()?.len() {
            return Err("GLB attachment metadata has an invalid extent".into());
        }
        let text = std::str::from_utf8(metadata).map_err(|error| error.to_string())?;
        let document = json::parse(text, json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
        let Some(extension) = document.get("extensions").and_then(|extensions| extensions.get(name)) else { return Ok(None); };
        if !document.get("extensionsUsed").and_then(json::Value::as_array)
            .is_some_and(|used| used.iter().any(|entry| entry.as_str() == Some(name)))
        {
            return Err("GLB attachment extension is undeclared".into());
        }
        let index = object_size(extension, "bufferView")?;
        let view = document.get("bufferViews").and_then(json::Value::as_array).and_then(|views| views.get(index))
            .ok_or("GLB attachment names a missing buffer view")?;
        if object_size(view, "buffer")? != 0 || view.get("byteStride").is_some() {
            return Err("GLB attachment must name one unstrided view of the embedded buffer".into());
        }
        let start = if view.get("byteOffset").is_some() { object_size(view, "byteOffset")? } else { 0 };
        let length = object_size(view, "byteLength")?;
        if length == 0 || length > maximum {
            return Err("GLB attachment exceeds its byte bound".into());
        }
        let binary = self.bin.as_ref().ok_or("GLB attachment lacks a BIN chunk")?;
        let buffer = document.get("buffers").and_then(json::Value::as_array).and_then(|buffers| buffers.first())
            .filter(|buffer| buffer.get("uri").is_none()).ok_or("GLB attachment buffer is not embedded")?;
        let extent = object_size(buffer, "byteLength")?;
        if extent > binary.len() || binary.len() - extent > 3 {
            return Err("GLB attachment buffer has an invalid declared length".into());
        }
        let end = start.checked_add(length).filter(|end| *end <= extent).ok_or("GLB attachment view exceeds its declared buffer")?;
        Ok(Some(binary.start + start..binary.start + end))
    }
}

fn header_word(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

/// 📎️ Borrows a named extension's complete embedded buffer view without decoding its mesh.
pub fn embedded_attachment<'a>(bytes: &'a [u8], name: &str, maximum: usize) -> Result<Option<&'a [u8]>, String> {
    let mut locator = GlbAttachmentLocator::new(bytes.len())?;
    while let Some(range) = locator.next_header() {
        locator.accept_header(&bytes[range])?;
    }
    let metadata = &bytes[locator.metadata_range()?];
    Ok(locator.locate(metadata, name, maximum)?.map(|range| &bytes[range]))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod attachment_tests;

fn object_size(value: &json::Value, key: &str) -> Result<usize, String> {
    value.get(key).and_then(json::Value::as_u64).and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| format!("GLB attachment has an invalid {key}"))
}

/// 🧵️ Owns the parsed scene document and partial grammar storage through original retirement.
#[derive(semio_framework_value_derive::RetireOwned)]
#[value(send_only)]
pub struct GlbDocumentReader {
    chunks: GlbChunks,
    scanning: bool,
    parser: json::JsonParseCursor,
    continuation: Option<NativeDecodeContinuation>,
    document: Option<json::Value>,
    scene: Option<SceneCursor>,
    receipt: [usize; 4],
}

impl Default for GlbDocumentReader {
    fn default() -> Self {
        Self {
            chunks: GlbChunks::default(),
            scanning: true,
            parser: json::JsonParseCursor::new(json::JsonMemberPolicy::Reject),
            continuation: None,
            document: None,
            scene: None,
            receipt: [0; 4],
        }
    }
}

impl GlbDocumentReader {
    /// 📍️ Labels the current physical intake frontier.
    pub fn phase(&self) -> &'static str {
        if self.scanning { "mesh-glb-container" }
        else if self.document.is_none() { "mesh-glb-json" }
        else { self.scene.as_ref().map_or("mesh-glb-metadata", SceneCursor::phase) }
    }

    pub fn document_ready(&self) -> bool { self.document.is_some() }

    /// 📜️ Reports what the most recent intake turn copied, owned or released.
    pub fn take_progress(&mut self) -> RetainedCloneProgress {
        let [copied_items, copied_bytes, retained_capacity_bytes, released_bytes] = std::mem::take(&mut self.receipt);
        RetainedCloneProgress { copied_items, copied_bytes, retained_capacity_bytes, released_bytes }
    }

    /// ⏱️ Advances one bounded container or UTF-8/JSON grammar frontier.
    pub fn parse_step(&mut self, bytes: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<bool, String> {
        self.receipt = [0; 4];
        if self.document.is_some() {
            return Ok(true);
        }
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || effect.remaining_work_units().map_err(|error| error.to_string())? == 0 {
            return Ok(false);
        }
        if self.scanning {
            if !effect.performed(1).map_err(|error| error.to_string())? {
                return Ok(false);
            }
            self.receipt[0] = 1;
            self.scanning = !self.chunks.step(bytes)?;
            return Ok(false);
        }
        let input = self.chunks.json(bytes)?;
        let demand = self.parser.normal_step_demands(input).map_err(|error| error.to_string())?;
        let mut accepted = |_| true;
        let mut control = match self.continuation.take() {
            Some(receipt) => NativeDecodeControl::resume(receipt, &mut accepted).map_err(|(error, receipt)| {
                self.continuation = Some(receipt);
                error.to_string()
            })?,
            None => NativeDecodeControl::new_retained(&mut accepted),
        };
        if control.owned_bytes().checked_add(demand.capacity_bytes).is_none_or(|bytes| bytes > MAXIMUM_DOCUMENT_ALLOCATED_BYTES) {
            self.continuation = Some(control.pause().map_err(|(error, _)| error.to_string())?);
            return Err("GLB document exceeds its allocation bound".into());
        }
        let result = self.parser.step_source(input, 1, &mut control, effect, false);
        let progress = self.parser.normal_step_progress();
        self.receipt = [progress.copied_items, progress.copied_bytes, progress.retained_capacity_bytes, progress.released_bytes];
        self.continuation = Some(control.pause().map_err(|(error, _)| error.to_string())?);
        if let Some(document) = result.map_err(|error| format!("gltf json parse error: {error}"))? {
            self.document = Some(document);
            return Ok(true);
        }
        Ok(false)
    }

    /// 📤️ Advances a funded dense scene or moves its completed mesh to the caller.
    pub fn project_step(&mut self, bytes: &[u8], maximum_triangles: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<MeshData>, String> {
        self.receipt = [0; 4];
        let document = self.document.as_mut().ok_or("GLB JSON document is not ready")?;
        let scene = self.scene.get_or_insert_with(SceneCursor::default);
        let result = scene.step(document, self.chunks.bin(bytes), maximum_triangles, effect);
        let progress = scene.take_progress();
        self.receipt = [progress.copied_items, progress.copied_bytes, progress.retained_capacity_bytes, progress.released_bytes];
        result.map(|step| match step {
            SceneStep::Complete(mesh) => Some(mesh),
            SceneStep::Working => None,
        })
    }
}
