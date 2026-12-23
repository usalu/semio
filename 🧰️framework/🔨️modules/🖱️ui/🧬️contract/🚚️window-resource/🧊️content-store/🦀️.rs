//! 🧊️ The content one mounted surface holds: the chunks a manifest names, the frames the guest answers with and what to
//! ask for next. Each body is verified and parsed once, when its publication arrives, never while painting.
//!
//! @see the React twin, `SceneContentStore` of the Interpreter's surface scene lanes.

use super::*;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// 🧱️ One chunk a manifest names: its stable name and its `<digest>.<bytes>` reference, several joined by `+`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentEntry {
    pub name: String,
    pub reference: String,
}

/// 📚️ What the newest manifest shows now: every chunk that has anything, in manifest order, and how many are not current.
pub struct ContentPicture<T> {
    pub chunks: Vec<Arc<T>>,
    pub missing: usize,
}

/// 🗃️ Parsed bodies by reference, partial pages of the ones still loading and the last body shown under each name.
pub struct SceneContentStore<T> {
    owner: u64,
    entries: Vec<ContentEntry>,
    parsed: HashMap<String, Arc<T>>,
    held: HashMap<String, Arc<T>>,
    texts: HashMap<String, String>,
    readers: HashMap<String, WindowResourceReader>,
    gone: HashSet<String>,
    done: HashSet<String>,
}

fn keys(reference: &str) -> impl Iterator<Item = &str> {
    reference.split('+')
}

impl<T> SceneContentStore<T> {
    pub fn new(window: &str, surface_key: &str) -> Self {
        let owner = WindowResource::owner_digest(window, &format!("{surface_key}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}"));
        Self { owner, entries: Vec::new(), parsed: HashMap::new(), held: HashMap::new(), texts: HashMap::new(), readers: HashMap::new(), gone: HashSet::new(), done: HashSet::new() }
    }

    fn resource(&self, key: &str) -> Option<WindowResource> {
        WindowResource::parse_request_key(&format!("{PREFIX}{:016x}.{key}", self.owner))
    }

    fn part<'a>(&self, key: &'a str) -> Option<&'a str> {
        key.strip_prefix(PREFIX)?.strip_prefix(format!("{:016x}.", self.owner).as_str())
    }

    /// 🔭️ Takes the newest manifest: forgets every `gone` answer when it changed and drops what neither it nor the
    /// shown names need.
    pub fn want(&mut self, entries: Vec<ContentEntry>) {
        if entries == self.entries { return; }
        self.gone.clear();
        self.entries = entries;
        let references = self.entries.iter().map(|entry| entry.reference.as_str()).collect::<HashSet<_>>();
        let parts = references.iter().flat_map(|reference| keys(reference)).collect::<HashSet<_>>();
        let names = self.entries.iter().map(|entry| entry.name.as_str()).collect::<HashSet<_>>();
        self.parsed.retain(|reference, _| references.contains(reference.as_str()));
        self.texts.retain(|key, _| parts.contains(key.as_str()));
        self.readers.retain(|key, _| parts.contains(key.as_str()));
        self.done.retain(|key| parts.contains(key.as_str()));
        self.held.retain(|name, _| names.contains(name.as_str()));
    }

    /// 📥️ Accepts the frames of one publication's content carrier; a page only through its reader, a repeated, foreign or
    /// cut off frame is ignored. `parse` runs once for every body that became whole.
    pub fn accept(&mut self, carrier: &str, parse: impl Fn(&str) -> Option<T>) {
        let mut rest = carrier;
        while let Some((header, body)) = rest.split_once('\n') {
            let Some((key, size)) = header.split_once(' ') else { break };
            if size == "gone" {
                if let Some(part) = self.part(key) { self.gone.insert(part.to_owned()); }
                rest = body;
                continue;
            }
            let Some(text) = size.parse::<usize>().ok().filter(|size| *size > 0).and_then(|size| body.get(..size)) else { break };
            rest = &body[text.len()..];
            let Some(page) = WindowResourcePage::parse(key).filter(|page| page.resource.owner == self.owner) else { continue };
            let request = page.resource.request_key();
            let Some(part) = self.part(&request).map(str::to_owned) else { continue };
            if self.done.contains(&part) || self.texts.contains_key(&part) { continue; }
            let reader = self.readers.entry(part.clone()).or_insert_with(|| WindowResourceReader::new(page.resource));
            if reader.next() != Some(page.index) { continue; }
            if reader.accept(page, text).is_err() {
                self.readers.remove(&part);
                self.gone.insert(part);
                continue;
            }
            if let Some(whole) = reader.complete().map(str::to_owned) {
                self.readers.remove(&part);
                self.texts.insert(part, whole);
            }
        }
        for entry in &self.entries {
            if self.parsed.contains_key(&entry.reference) { continue; }
            let Some(parts) = keys(&entry.reference).map(|key| self.texts.get(key).map(String::as_str)).collect::<Option<Vec<_>>>() else { continue };
            if let Some(value) = parse(&parts.concat()) { self.parsed.insert(entry.reference.clone(), Arc::new(value)); }
        }
        for entry in &self.entries {
            if !self.parsed.contains_key(&entry.reference) { continue; }
            for key in keys(&entry.reference) {
                if self.texts.remove(key).is_some() { self.done.insert(key.to_owned()); }
            }
        }
    }

    /// 🖼️ The bodies to paint: the current one of each entry, else the one last shown under its name, else nothing yet.
    pub fn picture(&mut self) -> ContentPicture<T> {
        let mut missing = 0;
        let mut chunks = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            match self.parsed.get(&entry.reference) {
                Some(body) => {
                    self.held.insert(entry.name.clone(), body.clone());
                    chunks.push(body.clone());
                }
                None => {
                    missing += 1;
                    chunks.extend(self.held.get(&entry.name).cloned());
                }
            }
        }
        ContentPicture { chunks, missing }
    }

    /// 📨️ The next `(resource key, page)` requests in manifest order, within the contract's batch limits.
    pub fn batch(&self) -> Vec<(String, u32)> {
        let mut requests: Vec<(String, u32)> = Vec::new();
        let mut asked = HashSet::new();
        let mut bytes = 0;
        for entry in self.entries.iter().filter(|entry| !self.parsed.contains_key(&entry.reference)) {
            for key in keys(&entry.reference) {
                let Some(resource) = self.resource(key) else { continue };
                if self.texts.contains_key(key) || self.gone.contains(key) || !asked.insert(key) { continue; }
                if requests.len() >= WINDOW_RESOURCE_CONTENT_BATCH_RESOURCES || bytes >= WINDOW_RESOURCE_CONTENT_BATCH_BYTES { return requests; }
                let reader = self.readers.get(key);
                requests.push((resource.request_key(), reader.and_then(WindowResourceReader::next).unwrap_or(1)));
                bytes += (resource.bytes as usize).saturating_sub(reader.map_or(0, WindowResourceReader::completed_bytes));
            }
        }
        requests
    }
}

#[cfg(test)]
#[path = "../🧪️tests/🧊️content-store/🦀️.rs"]
mod tests;
