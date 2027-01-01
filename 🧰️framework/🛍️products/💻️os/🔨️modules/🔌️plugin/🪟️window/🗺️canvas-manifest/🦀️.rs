//! 🗺️ A canvas picture as a manifest of content-addressed record chunks. The layer lane carries `{"id":"chunk:…","content","records"}`
//! entries in paint order; a receiver asks for each chunk body by its `<digest>.<bytes>` reference. Editing one record group
//! joins and hashes only the chunk that holds it.

use super::*;
use semio_framework_value::retirement::arc_custody::ArcLease;
use std::{hash::{Hash, Hasher}, ops::Deref, sync::Arc};

/// 🔗️ An immutable chunk text whose shared allocation retires through original custody.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct CanvasChunkText(ArcLease<String>);

impl From<String> for CanvasChunkText {
    fn from(text: String) -> Self { Self(ArcLease::new(Arc::new(text))) }
}
impl Deref for CanvasChunkText {
    type Target = str;
    fn deref(&self) -> &str { self.0.get().expect("live canvas chunk text").as_str() }
}
impl AsRef<str> for CanvasChunkText {
    fn as_ref(&self) -> &str { self }
}
impl PartialEq for CanvasChunkText {
    fn eq(&self, other: &Self) -> bool { self.as_ref() == other.as_ref() }
}
impl Eq for CanvasChunkText {}
impl Hash for CanvasChunkText {
    fn hash<H: Hasher>(&self, state: &mut H) { self.as_ref().hash(state); }
}

/// 📏️ A chunk may end after this many bytes, where the group name says so.
pub const CANVAS_CHUNK_TARGET: usize = 8 * 1024;
/// 📏️ A chunk of more than one group never exceeds this.
pub const CANVAS_CHUNK_BYTES: usize = 32 * 1024;

/// 🧮️ Work done so far: groups taken in, chunks joined and hashed, bytes hashed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct CanvasManifestCensus {
    pub groups: u64,
    pub chunks: u64,
    pub bytes: u64,
}

/// 🧱️ The records that change together, comma joined: one root layer of a drawing.
#[derive(semio_framework_value::RetireOwned)]
pub struct CanvasRecordGroup {
    pub name: String,
    pub records: String,
    pub count: usize,
}

#[derive(semio_framework_value::RetireOwned)]
struct Chunk {
    first_group: usize,
    groups: Vec<CanvasRecordGroup>,
    text: CanvasChunkText,
    reference: String,
    entry: String,
}

fn name_digest(name: &str) -> u64 {
    name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3))
}

fn split(groups: Vec<CanvasRecordGroup>) -> Vec<Vec<CanvasRecordGroup>> {
    let mut chunks = Vec::new();
    let mut held = Vec::new();
    let mut bytes = 0;
    for group in groups {
        let alone = group.name.starts_with("meta:");
        if !held.is_empty() && (alone || bytes + group.records.len() > CANVAS_CHUNK_BYTES) {
            chunks.push(std::mem::take(&mut held));
            bytes = 0;
        }
        bytes += group.records.len();
        let cut = alone || bytes >= CANVAS_CHUNK_TARGET && (name_digest(&group.name).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 62) == 0;
        held.push(group);
        if cut {
            chunks.push(std::mem::take(&mut held));
            bytes = 0;
        }
    }
    if !held.is_empty() { chunks.push(held); }
    chunks
}

fn joined(groups: &[CanvasRecordGroup]) -> String {
    let mut text = String::from("[");
    for group in groups.iter().filter(|group| !group.records.is_empty()) {
        if text.len() > 1 { text.push(','); }
        text.push_str(&group.records);
    }
    text.push(']');
    text
}

/// 🗺️ One window's picture, kept between renders.
#[derive(Default, semio_framework_value::RetireOwned)]
pub struct CanvasManifest {
    chunks: Vec<Chunk>,
    content: SceneContent<CanvasChunkText>,
    lane: String,
    fresh: Vec<String>,
    census: CanvasManifestCensus,
}

impl CanvasManifest {
    fn seal(&mut self, first_group: usize, groups: Vec<CanvasRecordGroup>, known: &std::collections::HashMap<CanvasChunkText, String>) -> UiAssemblyResult<Chunk> {
        let text: CanvasChunkText = joined(&groups).into();
        self.census.chunks += 1;
        let reference = match known.get(&text) {
            Some(reference) => { self.content.insert_keyed(reference.clone(), text.clone())?; reference.clone() }
            None => {
                self.census.bytes += text.len() as u64;
                let reference = self.content.insert(text.clone())?;
                self.fresh.push(reference.clone());
                reference
            }
        };
        let name = name_digest(groups.first().map_or("", |group| group.name.as_str()));
        let records = groups.iter().map(|group| group.count).sum::<usize>();
        let entry = format!("{{\"id\":\"chunk:{name:016x}\",\"content\":\"{reference}\",\"records\":{records}}}");
        Ok(Chunk { first_group, groups, text, reference, entry })
    }

    fn publish(&mut self) {
        self.lane.clear();
        self.lane.push('[');
        for (at, chunk) in self.chunks.iter().enumerate() {
            if at > 0 { self.lane.push(','); }
            self.lane.push_str(&chunk.entry);
        }
        self.lane.push(']');
    }

    /// 🔁️ Takes a whole new picture. A chunk whose text is unchanged keeps its reference without being hashed again.
    pub fn rebuild(&mut self, groups: Vec<CanvasRecordGroup>) -> UiAssemblyResult<()> {
        self.census.groups += groups.len() as u64;
        let known = std::mem::take(&mut self.chunks).into_iter().map(|chunk| (chunk.text, chunk.reference)).collect::<std::collections::HashMap<_, _>>();
        self.content = SceneContent::default();
        self.fresh.clear();
        for held in split(groups) {
            let first_group = self.groups();
            let chunk = self.seal(first_group, held, &known)?;
            self.chunks.push(chunk);
        }
        self.publish();
        Ok(())
    }

    /// 🩹️ Replaces the groups at the given positions; only the chunks holding them are joined and hashed again.
    pub fn patch(&mut self, changes: Vec<(usize, CanvasRecordGroup)>) -> UiAssemblyResult<()> {
        let groups = self.groups();
        if changes.iter().any(|(position, _)| *position >= groups) {
            return Err(ui_assembly_error("canvas-manifest.group"));
        }
        self.fresh.clear();
        let mut dirty = std::collections::BTreeSet::new();
        for (position, group) in changes {
            let at = self.chunks.partition_point(|chunk| chunk.first_group <= position) - 1;
            let chunk = &mut self.chunks[at];
            chunk.groups[position - chunk.first_group] = group;
            self.census.groups += 1;
            dirty.insert(at);
        }
        if dirty.is_empty() { return Ok(()); }
        let known = std::collections::HashMap::new();
        for at in dirty.into_iter().rev() {
            let old = self.chunks.remove(at);
            if !self.chunks.iter().any(|chunk| chunk.reference == old.reference) { self.content.remove(&old.reference); }
            let mut first_group = old.first_group;
            for (offset, held) in split(old.groups).into_iter().enumerate() {
                let chunk = self.seal(first_group, held, &known)?;
                first_group += chunk.groups.len();
                self.chunks.insert(at + offset, chunk);
            }
        }
        self.publish();
        Ok(())
    }

    /// 📜️ The manifest lane text.
    pub fn lane(&self) -> &str { &self.lane }

    /// 🧊️ Every chunk body under its reference.
    pub fn content(&self) -> &SceneContent<CanvasChunkText> { &self.content }

    /// 🔢️ The groups held.
    pub fn groups(&self) -> usize {
        self.chunks.last().map_or(0, |chunk| chunk.first_group + chunk.groups.len())
    }

    /// 🧮️ The work done so far.
    pub fn census(&self) -> CanvasManifestCensus { self.census }

    /// 📚️ The whole picture as one record array, for a receiver that asks for no content.
    pub fn inline(&self) -> String {
        let mut text = String::from("[");
        for chunk in &self.chunks {
            let body = &chunk.text[1..chunk.text.len() - 1];
            if body.is_empty() { continue; }
            if text.len() > 1 { text.push(','); }
            text.push_str(body);
        }
        text.push(']');
        text
    }
}

/// 🚚️ Publishes a canvas whose layers are `manifest`. A receiver that asks for content gets the manifest, the chunks it
/// asks for and, unasked, the chunks the last change made; `overlay` records ride along in full. A receiver that does
/// not ask for content (the native wgpu shell) gets the plain record array.
pub fn canvas_manifest_surface(id: &str, mut scene: semio_ui_scene::Canvas2dScene, manifest: &CanvasManifest, name: &str, requests: Option<&WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    let Some(requests) = requests.filter(|requests| requests.receives_content()) else {
        scene.layers_json = manifest.inline();
        return scene_surface_owned(id, SurfaceKind::Canvas2d, scene, name, None);
    };
    scene.layers_json = manifest.lane.clone();
    let asked = (!manifest.fresh.is_empty()).then(|| requests.with_content_pushed(id, manifest.fresh.iter().map(String::as_str)));
    let pushed = WindowResourceRequests { window_id: requests.window_id, body_key: requests.body_key, requests: asked.as_deref().unwrap_or(requests.requests) };
    let pages = prepare_scene_pages_typed(id, scene, requests.window_id)?;
    scene_surface_from_pages_with_inline(id, SurfaceKind::Canvas2d, &pages, name, None, &pushed, Some(&manifest.content), |_| None)
}

/// 🖼️ [`canvas_manifest_surface`] of a picture with images: the raster sources are paged from `payload` as
/// [`canvas2d_surface_from_borrowed_pages`] pages them, beside the same manifest and content.
#[allow(clippy::too_many_arguments)]
pub fn canvas_manifest_raster_surface<S: ScenePageSegment, P: ScenePageSource + ?Sized>(id: &str, mut scene: semio_ui_scene::Canvas2dScene, manifest: &CanvasManifest, lane: semio_ui_scene::Canvas2dSceneLane, payload: &P, digest: u64, segments: &[S], name: &str, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    if !requests.receives_content() {
        scene.layers_json = manifest.inline();
        return borrowed_canvas_surface(id, scene, lane, payload, digest, segments, name, None, requests, None::<&SceneContent<CanvasChunkText>>);
    }
    scene.layers_json = manifest.lane.clone();
    let asked = (!manifest.fresh.is_empty()).then(|| requests.with_content_pushed(id, manifest.fresh.iter().map(String::as_str)));
    let pushed = WindowResourceRequests { window_id: requests.window_id, body_key: requests.body_key, requests: asked.as_deref().unwrap_or(requests.requests) };
    borrowed_canvas_surface(id, scene, lane, payload, digest, segments, name, None, &pushed, Some(&manifest.content))
}

#[cfg(test)]
#[path = "../🧪️tests/🗺️canvas-manifest/🦀️.rs"]
mod tests;
