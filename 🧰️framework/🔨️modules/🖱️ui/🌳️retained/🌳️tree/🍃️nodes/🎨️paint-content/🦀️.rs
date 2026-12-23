//! 🎨️ The content of each mounted paint surface: pictures named by an opaque digest and kept for every surface of the
//! renderer, lanes the publisher pages, what to ask for next and what to show while something is missing.
//!
//! An assets lane that names `content` is answered with the same rows, each saying whether its picture is `ready` or
//! `lost`; a lane with inline `data` passes unchanged.
//!
//! A picture whose transfer began stays asked for until it is whole, although the publication names a newer one for its
//! layer or mask; meanwhile the row says `previous`, the digest of the newest picture of that place which arrived.

use serde_json::Value;
use std::{cell::RefCell, collections::{HashMap, HashSet}, sync::Arc};
use ui_contract::window_resource::{window_content_key, ContentEntry, SceneContentStore, WindowResource, WindowResourcePage, WindowResourceReader, WINDOW_RESOURCE_CONTENT_BODY_KEY};

/// 📨️ Resources one surface asks for at a time.
pub const PAINT_CONTENT_ASKS: usize = 16;
/// 🔁️ Publications a `gone` content is asked again for before it counts as lost.
pub const PAINT_CONTENT_GONE_RETRIES: u8 = 3;
/// 🧺️ Content bytes kept that no surface names, oldest dropped first: what undo, redo and a second surface return to.
pub const PAINT_CONTENT_IDLE_BYTES: usize = 64 * 1024 * 1024;

/// 🚚️ One lane a publication pages: its declared extent and digest and, per segment, the page key and that page's text.
pub struct PagedPaintLane {
    pub body_key: &'static str,
    pub hash: String,
    pub bytes: usize,
    pub pages: Vec<(String, String)>,
}

/// 🧾️ The scene fields a publication fills.
pub struct PaintFields<'a> {
    pub document: &'a mut String,
    pub assets: &'a mut String,
    pub selection: &'a mut Option<String>,
}

/// 📮️ One page to ask for, or with page 0 to stop asking for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaintAsk {
    pub key: String,
    pub owner: String,
    pub page: u32,
}

/// 📊️ What a paint surface still misses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaintLoading {
    pub received: usize,
    pub total: usize,
    pub running: bool,
    pub cancelled: bool,
}

/// 🚦️ Which sentence a paint surface shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintImageState {
    Loading,
    Cancelled,
    Unavailable,
}

/// 📢️ The sentence and the control a paint surface shows while a picture is missing, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct PaintImageNotice {
    pub surface_key: String,
    pub message: String,
    pub rect: [f32; 4],
    pub percent: Option<u8>,
    pub button: Option<(&'static str, [f32; 4])>,
}

/// 🧷️ What one layer or mask asks for now and the newest picture of it that arrived.
struct Place {
    carried: ContentEntry,
    arrived: Option<String>,
}

#[derive(Default)]
struct Lane {
    resources: Vec<WindowResource>,
    parts: Vec<String>,
    reader: Option<WindowResourceReader>,
    shown: Option<(String, String)>,
}

impl Lane {
    fn reset(&mut self) {
        self.resources.clear();
        self.parts.clear();
        self.reader = None;
    }

    fn take(&mut self, window: &str, surface_key: &str, lane: &PagedPaintLane) {
        if self.shown.as_ref().is_some_and(|(hash, _)| *hash == lane.hash) {
            self.reset();
            return;
        }
        let pages = lane.pages.iter().filter_map(|(key, _)| WindowResourcePage::parse(key)).collect::<Vec<_>>();
        let owned = pages.iter().enumerate().all(|(index, page)| page.resource.matches_owner(window, &format!("{surface_key}/{}/{index}", lane.body_key)));
        if pages.len() != lane.pages.len() || !owned || pages.iter().map(|page| page.resource.bytes as usize).sum::<usize>() != lane.bytes {
            return;
        }
        if !self.resources.iter().copied().eq(pages.iter().map(|page| page.resource)) {
            self.reset();
            self.resources = pages.iter().map(|page| page.resource).collect();
        }
        while let Some(resource) = self.resources.get(self.parts.len()).copied() {
            let index = self.parts.len();
            let reader = self.reader.get_or_insert_with(|| WindowResourceReader::new(resource));
            let text = lane.pages[index].1.as_str();
            if !text.is_empty() && reader.next() == Some(pages[index].index) && reader.accept(pages[index], text).is_err() {
                self.reader = None;
                return;
            }
            let Some(whole) = reader.complete().map(str::to_owned) else { return };
            self.parts.push(whole);
            self.reader = None;
        }
        let whole = self.parts.concat();
        if window_content_key(&whole).starts_with(lane.hash.as_str()) {
            self.shown = Some((lane.hash.clone(), whole));
        }
        self.reset();
    }

    fn want(&self, window_surface: &str, body_key: &str) -> Option<PaintAsk> {
        let resource = self.resources.get(self.parts.len())?;
        let page = self.reader.as_ref().and_then(WindowResourceReader::next).unwrap_or(1);
        Some(PaintAsk { key: resource.request_key(), owner: format!("{window_surface}/{body_key}/{}", self.parts.len()), page })
    }

    fn progress(&self) -> (usize, usize) {
        let received = self.parts.iter().map(String::len).sum::<usize>() + self.reader.as_ref().map_or(0, WindowResourceReader::completed_bytes);
        (received, self.resources.iter().map(|resource| resource.bytes as usize).sum())
    }
}

struct Surface {
    store: SceneContentStore<String>,
    lanes: HashMap<&'static str, Lane>,
    entries: Vec<ContentEntry>,
    newest: Vec<ContentEntry>,
    places: HashMap<String, Place>,
    visible: HashSet<String>,
    publication: Option<String>,
    revision: u32,
    signature: (Vec<(bool, bool)>, Vec<PaintAsk>, bool),
    asked: HashMap<String, PaintAsk>,
    cancelled: bool,
}

impl Surface {
    fn new(window: &str, surface_key: &str) -> Self {
        Self { store: SceneContentStore::new(window, surface_key), lanes: HashMap::new(), entries: Vec::new(), newest: Vec::new(), places: HashMap::new(), visible: HashSet::new(), publication: None, revision: 0, signature: Default::default(), asked: HashMap::new(), cancelled: false }
    }

    /// 📨️ The pages wanted now: the first unfinished lane, then pictures, only those of visible layers while one is missing.
    fn wants(&self, surface_key: &str) -> Vec<PaintAsk> {
        let lane = ui_scene::PAINT2D_SCENE_LANE_BODY_KEYS.iter().find_map(|body_key| self.lanes.get(body_key).and_then(|lane| lane.want(surface_key, body_key)));
        let mut pictures = self.store.batch();
        let shown = |key: &str| self.visible.iter().any(|part| key.ends_with(part.as_str()));
        if pictures.iter().any(|(key, _)| shown(key)) {
            pictures.retain(|(key, _)| shown(key));
        }
        let owner = format!("{surface_key}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}");
        lane.into_iter().chain(pictures.into_iter().map(|(key, page)| PaintAsk { key, owner: owner.clone(), page })).take(PAINT_CONTENT_ASKS).collect()
    }

    /// 🔭️ Asks the store for `entries` and takes the bodies any surface already holds.
    fn want_entries(&mut self, entries: Vec<ContentEntry>) {
        self.entries = entries;
        self.store.want(self.entries.clone());
        CACHE.with(|cache| {
            let cache = cache.borrow();
            for entry in &self.entries {
                if self.store.body(&entry.reference).is_none() {
                    if let Some((body, _)) = cache.held.get(&entry.name) {
                        self.store.hold(&entry.reference, body.clone());
                    }
                }
            }
        });
    }

    /// 🚚️ The entries to ask for: per row its newest, or the older one of its place whose transfer is still running.
    fn carried(&mut self, newest: &[(String, ContentEntry)], places: &HashMap<String, String>) -> Vec<ContentEntry> {
        let Self { store, asked, places: held, .. } = self;
        held.retain(|place, _| places.values().any(|named| named == place));
        newest
            .iter()
            .map(|(key, entry)| {
                let Some(place) = places.get(key) else { return entry.clone() };
                let place = held.entry(place.clone()).or_insert_with(|| Place { carried: entry.clone(), arrived: None });
                if store.body(&place.carried.reference).is_some() {
                    place.arrived = Some(place.carried.name.clone());
                }
                if place.carried != *entry && !store.in_transfer(&place.carried.reference, |request| asked.contains_key(request)) {
                    place.carried = entry.clone();
                }
                if store.body(&place.carried.reference).is_some() {
                    place.arrived = Some(place.carried.name.clone());
                }
                place.carried.clone()
            })
            .collect()
    }

    fn loading(&self, surface_key: &str) -> Option<PaintLoading> {
        let (mut received, mut total) = self.store.progress();
        for lane in self.lanes.values() {
            let progress = lane.progress();
            received += progress.0;
            total += progress.1;
        }
        let running = !self.wants(surface_key).is_empty();
        let lost = self.entries.iter().any(|entry| self.store.exhausted(&entry.reference, PAINT_CONTENT_GONE_RETRIES));
        (running || lost).then_some(PaintLoading { received, total, running, cancelled: self.cancelled })
    }
}

#[derive(Default)]
struct Cache {
    held: HashMap<String, (Arc<String>, u64)>,
    tick: u64,
}

impl Cache {
    fn keep(&mut self, digest: &str, body: Arc<String>) {
        self.tick += 1;
        self.held.insert(digest.to_owned(), (body, self.tick));
    }

    /// 🧺️ Drops, oldest first, contents no surface names until those fit `budget`.
    fn trim(&mut self, named: &HashSet<String>, budget: usize) {
        let mut idle = self.held.iter().filter(|(digest, _)| !named.contains(*digest)).map(|(digest, (body, used))| (*used, digest.clone(), body.len())).collect::<Vec<_>>();
        idle.sort_unstable_by(|a, b| b.cmp(a));
        let mut kept = 0;
        for (_, digest, bytes) in idle {
            kept += bytes;
            if kept > budget {
                self.held.remove(&digest);
            }
        }
    }
}

thread_local! {
    static SURFACES: RefCell<HashMap<(String, String), Surface>> = RefCell::new(HashMap::new());
    static CACHE: RefCell<Cache> = RefCell::new(Cache::default());
    static NOTICES: RefCell<HashMap<(String, String), PaintImageNotice>> = RefCell::new(HashMap::new());
}

/// 🌐️ The missing picture sentence in the label language.
pub fn paint_image_status(german: bool, state: PaintImageState) -> &'static str {
    match (german, state) {
        (false, PaintImageState::Loading) => "Loading images…",
        (false, PaintImageState::Cancelled) => "Loading cancelled",
        (false, PaintImageState::Unavailable) => "Image unavailable",
        (true, PaintImageState::Loading) => "Bilder werden geladen …",
        (true, PaintImageState::Cancelled) => "Laden abgebrochen",
        (true, PaintImageState::Unavailable) => "Bild nicht verfügbar",
    }
}

/// 🔘️ The name of the control beside the sentence, in the label language.
pub fn paint_loading_action(german: bool, cancelled: bool) -> &'static str {
    match (german, cancelled) {
        (false, false) => "Cancel",
        (false, true) => "Retry",
        (true, false) => "Abbrechen",
        (true, true) => "Erneut laden",
    }
}

fn visible_images(layer: &Value, keys: &mut HashSet<String>) {
    if layer.get("visible").and_then(Value::as_bool) == Some(false) {
        return;
    }
    keys.extend(layer.get("imageKey").and_then(Value::as_str).map(str::to_owned));
    if let Some(mask) = layer.get("mask").filter(|mask| mask.get("enabled").and_then(Value::as_bool) != Some(false)) {
        keys.extend(mask.get("imageKey").and_then(Value::as_str).map(str::to_owned));
    }
    for child in layer.get("children").and_then(Value::as_array).into_iter().flatten() {
        visible_images(child, keys);
    }
}

/// 🗺️ The layer or mask that paints from each image key of a document.
fn image_places(layer: &Value, places: &mut HashMap<String, String>) {
    let id = layer.get("id").and_then(Value::as_str).unwrap_or_default();
    if let Some(key) = layer.get("imageKey").and_then(Value::as_str) {
        places.insert(key.to_owned(), format!("pixels:{id}"));
    }
    if let Some(key) = layer.get("mask").and_then(|mask| mask.get("imageKey")).and_then(Value::as_str) {
        places.insert(key.to_owned(), format!("mask:{id}"));
    }
    for child in layer.get("children").and_then(Value::as_array).into_iter().flatten() {
        image_places(child, places);
    }
}

/// 📥️ Takes one publication of a paint surface: fills paged lanes with their last whole text, marks every assets row and
/// answers the surface's revision, which changes exactly when there is something else to show or to ask for; 0 for a
/// publication that neither names content nor pages a lane.
pub fn receive_paint_publication(window: &str, surface_key: &str, paged: &[PagedPaintLane], fields: PaintFields<'_>, carrier: Option<&str>) -> u32 {
    let key = (window.to_owned(), surface_key.to_owned());
    if paged.is_empty() && !fields.assets.contains("\"content\":") {
        SURFACES.with(|surfaces| surfaces.borrow_mut().remove(&key));
        return 0;
    }
    let revision = SURFACES.with(|surfaces| {
        let mut surfaces = surfaces.borrow_mut();
        let surface = surfaces.entry(key).or_insert_with(|| Surface::new(window, surface_key));
        surface.lanes.retain(|body_key, _| paged.iter().any(|lane| lane.body_key == *body_key));
        for lane in paged {
            let held = surface.lanes.entry(lane.body_key).or_default();
            held.take(window, surface_key, lane);
            let [document, assets, selection] = ui_scene::PAINT2D_SCENE_LANE_BODY_KEYS;
            if let Some((_, text)) = &held.shown {
                if lane.body_key == document { fields.document.clone_from(text); }
                if lane.body_key == assets { fields.assets.clone_from(text); }
                if lane.body_key == selection { *fields.selection = Some(text.clone()); }
            }
        }
        let mut rows = serde_json::from_str::<serde_json::Map<String, Value>>(fields.assets).unwrap_or_default();
        let mut visible = HashSet::new();
        let mut places = HashMap::new();
        let document = serde_json::from_str::<Value>(fields.document).unwrap_or_default();
        for layer in document.get("layers").and_then(Value::as_array).into_iter().flatten() {
            visible_images(layer, &mut visible);
            image_places(layer, &mut places);
        }
        let mut named = rows
            .iter()
            .filter_map(|(key, row)| {
                let reference = row.get("content")?.as_str()?.to_owned();
                let name = row.get("digest").and_then(Value::as_str).unwrap_or(&reference).to_owned();
                Some((!visible.contains(key), key.clone(), ContentEntry { name, reference }))
            })
            .collect::<Vec<_>>();
        named.sort_by_key(|(hidden, _, _)| *hidden);
        let shown = named.iter().filter(|(hidden, _, _)| !hidden).count();
        let newest = named.into_iter().map(|(_, key, entry)| (key, entry)).collect::<Vec<_>>();
        let latest = newest.iter().map(|(_, entry)| entry.clone()).collect::<Vec<_>>();
        if latest != surface.newest {
            surface.cancelled = false;
            surface.newest = latest;
        }
        let entries = surface.carried(&newest, &places);
        surface.visible = entries.iter().take(shown).flat_map(|entry| entry.reference.split('+').map(str::to_owned)).collect();
        surface.want_entries(entries);
        let publication = carrier.map(window_content_key);
        if publication != surface.publication {
            surface.store.retry_gone(PAINT_CONTENT_GONE_RETRIES);
            surface.publication = publication;
        }
        if let Some(carrier) = carrier {
            surface.store.accept(carrier, |text| serde_json::from_str(text).ok());
        }
        CACHE.with(|cache| {
            for entry in &surface.entries {
                if let Some(body) = surface.store.body(&entry.reference) {
                    cache.borrow_mut().keep(&entry.name, body);
                }
            }
        });
        let entries = surface.carried(&newest, &places);
        if entries != surface.entries {
            surface.visible = entries.iter().take(shown).flat_map(|entry| entry.reference.split('+').map(str::to_owned)).collect();
            surface.want_entries(entries);
        }
        let states = rows
            .values()
            .map(|row| row.get("content").and_then(Value::as_str).map_or((false, false), |reference| (surface.store.body(reference).is_some(), surface.store.exhausted(reference, PAINT_CONTENT_GONE_RETRIES))))
            .collect::<Vec<_>>();
        let signature = (states.clone(), surface.wants(surface_key), surface.cancelled);
        if signature != surface.signature || surface.revision == 0 {
            surface.revision += 1;
            surface.signature = signature;
        }
        if !surface.entries.is_empty() {
            for ((key, row), (ready, lost)) in rows.iter_mut().zip(states) {
                if let Some(row) = row.as_object_mut() {
                    row.insert("ready".into(), ready.into());
                    row.insert("lost".into(), lost.into());
                    let arrived = places.get(key).and_then(|place| surface.places.get(place)).and_then(|place| place.arrived.as_deref());
                    if let Some(arrived) = arrived.filter(|arrived| !ready && row.get("digest").and_then(Value::as_str) != Some(*arrived)) {
                        row.insert("previous".into(), arrived.into());
                    }
                }
            }
            *fields.assets = Value::Object(rows).to_string();
        }
        surface.revision
    });
    let named = SURFACES.with(|surfaces| surfaces.borrow().values().flat_map(|surface| surface.entries.iter().map(|entry| entry.name.clone()).chain(surface.places.values().filter_map(|place| place.arrived.clone()))).collect::<HashSet<_>>());
    CACHE.with(|cache| cache.borrow_mut().trim(&named, PAINT_CONTENT_IDLE_BYTES));
    revision
}

/// 🗂️ The content text of a digest, whichever surface received it.
pub fn paint_asset_content(digest: &str) -> Option<Arc<String>> {
    CACHE.with(|cache| cache.borrow().held.get(digest).map(|(body, _)| body.clone()))
}

/// 📮️ The requests to publish now: new ones, and page 0 for every one no longer wanted; a cancelled surface wants none.
/// Each published one is confirmed with [`paint_content_asked`].
pub fn paint_content_asks(window: &str, surface_key: &str) -> Vec<PaintAsk> {
    SURFACES.with(|surfaces| {
        let surfaces = surfaces.borrow();
        let Some(surface) = surfaces.get(&(window.to_owned(), surface_key.to_owned())) else { return Vec::new() };
        let wanted = if surface.cancelled { Vec::new() } else { surface.wants(surface_key) };
        let released = surface.asked.values().filter(|held| !wanted.iter().any(|ask| ask.key == held.key)).map(|held| PaintAsk { page: 0, ..held.clone() });
        released.chain(wanted.iter().filter(|ask| surface.asked.get(&ask.key) != Some(*ask)).cloned()).collect()
    })
}

/// ✅️ Records one published request.
pub fn paint_content_asked(window: &str, surface_key: &str, ask: &PaintAsk) {
    SURFACES.with(|surfaces| {
        if let Some(surface) = surfaces.borrow_mut().get_mut(&(window.to_owned(), surface_key.to_owned())) {
            if ask.page == 0 { surface.asked.remove(&ask.key); } else { surface.asked.insert(ask.key.clone(), ask.clone()); }
        }
    });
}

/// 📊️ What one surface still misses, `None` once everything arrived.
pub fn paint_loading(window: &str, surface_key: &str) -> Option<PaintLoading> {
    SURFACES.with(|surfaces| surfaces.borrow().get(&(window.to_owned(), surface_key.to_owned())).and_then(|surface| surface.loading(surface_key)))
}

/// ⏹️ Cancels a running load or resumes a cancelled one; `false` when there is neither.
pub fn toggle_paint_loading(window: &str, surface_key: &str) -> bool {
    SURFACES.with(|surfaces| {
        let mut surfaces = surfaces.borrow_mut();
        let Some(surface) = surfaces.get_mut(&(window.to_owned(), surface_key.to_owned())) else { return false };
        if !surface.cancelled && surface.wants(surface_key).is_empty() {
            return false;
        }
        surface.cancelled = !surface.cancelled;
        true
    })
}

/// 📌️ Keeps or clears the sentence one painted surface shows.
pub fn stage_paint_image_notice(window: &str, host_id: &str, notice: Option<PaintImageNotice>) {
    NOTICES.with(|notices| {
        let key = (window.to_owned(), host_id.to_owned());
        match notice {
            Some(notice) => notices.borrow_mut().insert(key, notice),
            None => notices.borrow_mut().remove(&key),
        };
    });
}

/// 🔎️ The sentence one painted surface shows.
pub fn paint_image_notice(window: &str, host_id: &str) -> Option<PaintImageNotice> {
    NOTICES.with(|notices| notices.borrow().get(&(window.to_owned(), host_id.to_owned())).cloned())
}

/// 🎯️ The surface whose control lies under a point.
pub fn paint_loading_button_contains(window: &str, host_id: &str, x: f32, y: f32) -> Option<String> {
    let notice = paint_image_notice(window, host_id)?;
    let (_, [left, top, width, height]) = notice.button?;
    (x >= left && x < left + width && y >= top && y < top + height).then_some(notice.surface_key)
}

/// 🧹️ Drops the surfaces and sentences of a retired window; their pictures stay within the idle budget.
pub fn retire_paint_content(window: &str) {
    SURFACES.with(|surfaces| surfaces.borrow_mut().retain(|(held, _), _| held != window));
    NOTICES.with(|notices| notices.borrow_mut().retain(|(held, _), _| held != window));
}

#[cfg(test)]
#[path = "../🧪️tests/🎨️paint-content/🦀️.rs"]
mod tests;
