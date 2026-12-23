//! 🗺️ A canvas picture as a manifest of content-addressed record chunks. The layer lane carries `{"id":"chunk:…","content","records"}`
//! entries in paint order; a receiver asks for each chunk body by its `<digest>.<bytes>` reference. Editing one record group
//! joins and hashes only the chunk that holds it.

use super::*;
use std::sync::Arc;

/// 📏️ A chunk may end after this many bytes, where the group name says so.
pub const CANVAS_CHUNK_TARGET: usize = 8 * 1024;
/// 📏️ A chunk of more than one group never exceeds this.
pub const CANVAS_CHUNK_BYTES: usize = 32 * 1024;

/// 🧮️ Work done so far: groups taken in, chunks joined and hashed, bytes hashed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CanvasManifestCensus {
    pub groups: u64,
    pub chunks: u64,
    pub bytes: u64,
}

/// 🧱️ The records that change together, comma joined: one root layer of a drawing.
pub struct CanvasRecordGroup {
    pub name: String,
    pub records: String,
    pub count: usize,
}

struct Chunk {
    groups: Vec<CanvasRecordGroup>,
    text: Arc<str>,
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
#[derive(Default)]
pub struct CanvasManifest {
    chunks: Vec<Chunk>,
    content: SceneContent,
    lane: String,
    fresh: Vec<Arc<str>>,
    census: CanvasManifestCensus,
}

impl CanvasManifest {
    fn seal(&mut self, groups: Vec<CanvasRecordGroup>, known: &std::collections::HashMap<Arc<str>, String>) -> UiAssemblyResult<Chunk> {
        let text: Arc<str> = joined(&groups).into();
        self.census.chunks += 1;
        let reference = match known.get(&text) {
            Some(reference) => { self.content.insert_keyed(reference.clone(), text.clone())?; reference.clone() }
            None => {
                self.census.bytes += text.len() as u64;
                self.fresh.push(text.clone());
                self.content.insert(text.clone())?
            }
        };
        let name = name_digest(groups.first().map_or("", |group| group.name.as_str()));
        let records = groups.iter().map(|group| group.count).sum::<usize>();
        let entry = format!("{{\"id\":\"chunk:{name:016x}\",\"content\":\"{reference}\",\"records\":{records}}}");
        Ok(Chunk { groups, text, reference, entry })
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
            let chunk = self.seal(held, &known)?;
            self.chunks.push(chunk);
        }
        self.publish();
        Ok(())
    }

    /// 🩹️ Replaces the groups at the given positions; only the chunks holding them are joined and hashed again.
    pub fn patch(&mut self, changes: Vec<(usize, CanvasRecordGroup)>) -> UiAssemblyResult<()> {
        self.fresh.clear();
        let mut dirty = std::collections::BTreeSet::new();
        for (position, group) in changes {
            let mut start = 0;
            let Some(at) = self.chunks.iter().position(|chunk| { let held = position < start + chunk.groups.len(); if !held { start += chunk.groups.len(); } held }) else { return Err(ui_assembly_error("canvas-manifest.group")) };
            self.census.groups += 1;
            self.chunks[at].groups[position - start] = group;
            dirty.insert(at);
        }
        if dirty.is_empty() { return Ok(()); }
        let known = std::collections::HashMap::new();
        for at in dirty.into_iter().rev() {
            let old = self.chunks.remove(at);
            if !self.chunks.iter().any(|chunk| chunk.reference == old.reference) { self.content.remove(&old.reference); }
            for (offset, held) in split(old.groups).into_iter().enumerate() {
                let chunk = self.seal(held, &known)?;
                self.chunks.insert(at + offset, chunk);
            }
        }
        self.publish();
        Ok(())
    }

    /// 📜️ The manifest lane text.
    pub fn lane(&self) -> &str { &self.lane }

    /// 🧊️ Every chunk body under its reference.
    pub fn content(&self) -> &SceneContent { &self.content }

    /// 🔢️ The groups held.
    pub fn groups(&self) -> usize { self.chunks.iter().map(|chunk| chunk.groups.len()).sum() }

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

/// 📮️ `requests` with a first-page request for every chunk the last change made, so it arrives with its manifest.
fn pushed_requests(id: &str, manifest: &CanvasManifest, requests: &WindowResourceRequests<'_>) -> Vec<semio_framework::TreeWindowRequest> {
    let owner = format!("{id}/{}", window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY);
    let mut asked = requests.requests.to_vec();
    for text in &manifest.fresh {
        let Some(resource) = window_resource::WindowResource::new(requests.window_id, &owner, text) else { continue };
        let node_key = resource.request_key();
        if !asked.iter().any(|request| request.node_key == node_key) {
            asked.push(semio_framework::TreeWindowRequest { body_key: requests.body_key.to_owned(), node_key, open: None, offset: 1, rows: 1 });
        }
    }
    asked
}

/// 🚚️ Publishes a canvas whose layers are `manifest`. A receiver that asks for content gets the manifest, the chunks it
/// asks for and, unasked, the chunks the last change made; `overlay` records ride along in full. A receiver that does
/// not ask for content (the native wgpu shell) gets the plain record array.
pub fn canvas_manifest_surface(id: &str, mut scene: semio_ui_scene::Canvas2dScene, manifest: &CanvasManifest, name: &str, requests: Option<&WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    let Some(requests) = requests.filter(|requests| requests.receives_content()) else {
        scene.layers_json = manifest.inline();
        return scene_surface(id, SurfaceKind::Canvas2d, &scene, name, None);
    };
    scene.layers_json = manifest.lane.clone();
    let asked = pushed_requests(id, manifest, requests);
    let pushed = WindowResourceRequests { window_id: requests.window_id, body_key: requests.body_key, requests: &asked };
    let pages = prepare_scene_pages_with_content(id, scene, manifest.content.clone(), requests.window_id)?;
    scene_surface_from_pages(id, SurfaceKind::Canvas2d, &pages, name, None, &pushed)
}

/// 🖼️ [`canvas_manifest_surface`] of a picture with images: the raster sources are paged from `payload` as
/// [`canvas2d_surface_from_borrowed_pages`] pages them, beside the same manifest and content.
#[allow(clippy::too_many_arguments)]
pub fn canvas_manifest_raster_surface<S: ScenePageSegment, P: ScenePageSource + ?Sized>(id: &str, mut scene: semio_ui_scene::Canvas2dScene, manifest: &CanvasManifest, lane: semio_ui_scene::Canvas2dSceneLane, payload: &P, digest: u64, segments: &[S], name: &str, requests: &WindowResourceRequests<'_>) -> UiAssemblyResult<BuiltNode> {
    if !requests.receives_content() {
        scene.layers_json = manifest.inline();
        return borrowed_canvas_surface(id, scene, lane, payload, digest, segments, name, None, requests, None);
    }
    scene.layers_json = manifest.lane.clone();
    let asked = pushed_requests(id, manifest, requests);
    let pushed = WindowResourceRequests { window_id: requests.window_id, body_key: requests.body_key, requests: &asked };
    borrowed_canvas_surface(id, scene, lane, payload, digest, segments, name, None, &pushed, Some(&manifest.content))
}

#[cfg(test)]
#[path = "../🧪️tests/🗺️canvas-manifest/🦀️.rs"]
mod tests;
