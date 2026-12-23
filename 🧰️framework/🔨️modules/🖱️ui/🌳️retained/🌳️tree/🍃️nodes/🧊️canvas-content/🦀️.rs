//! 🧊️ The canvas picture of each mounted manifest surface: chunk bodies verified and parsed once when their publication
//! arrives, the pages still to ask for, and the typed layer records every canvas reader takes.
//!
//! A manifest surface publishes `layers_json` as a short name of its picture; readers never see record text.

use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{any::{Any, TypeId}, cell::{Cell, RefCell}, collections::{HashMap, HashSet}, rc::Rc, sync::Arc};
use ui_contract::window_resource::{ContentEntry, SceneContentStore, WindowResource};

const PICTURE: &str = "canvas2d:picture:";
const SELECTION_RECORD: &str = "meta:selection";
/// 📨️ Resources one surface asks for at a time.
pub const CANVAS_CONTENT_ASKS: usize = 16;
const CACHE_ENTRIES: usize = 256;

type Chunk = Arc<Vec<Value>>;

struct Surface {
    store: SceneContentStore<Vec<Value>>,
    chunks: Vec<Chunk>,
    missing: usize,
    revision: u64,
    signature: (Vec<usize>, usize, Vec<(String, u32)>),
    asked: HashMap<String, u32>,
}

thread_local! {
    static SURFACES: RefCell<HashMap<(String, String), Surface>> = RefCell::new(HashMap::new());
    static TYPED: RefCell<HashMap<(TypeId, usize), (Chunk, Rc<dyn Any>)>> = RefCell::new(HashMap::new());
    static PICTURES: RefCell<HashMap<(TypeId, String), (Option<String>, Rc<dyn Any>)>> = RefCell::new(HashMap::new());
    static PARSED: Cell<u64> = const { Cell::new(0) };
}

/// 🔎️ Whether a layer lane is a manifest of chunks.
pub fn is_canvas_manifest(lane: &str) -> bool {
    lane.starts_with("[{\"id\":\"chunk:")
}

/// 🧮️ Chunk bodies parsed on this thread so far.
pub fn canvas_chunks_parsed() -> u64 {
    PARSED.with(Cell::get)
}

fn surface_of(name: &str) -> Option<(String, String)> {
    let mut lines = name.strip_prefix(PICTURE)?.split('\n').skip(1);
    Some((lines.next()?.to_owned(), lines.next()?.to_owned()))
}

/// 📥️ Takes one publication of a manifest surface and returns the name its `layers_json` carries, which changes exactly
/// when what there is to paint or to ask for changed.
pub fn receive_canvas_manifest(window: &str, surface_key: &str, manifest: &str, carrier: Option<&str>) -> String {
    let entries = serde_json::from_str::<Vec<Value>>(manifest)
        .unwrap_or_default()
        .iter()
        .filter_map(|entry| Some(ContentEntry { name: entry["id"].as_str()?.to_owned(), reference: entry["content"].as_str()?.to_owned() }))
        .collect::<Vec<_>>();
    SURFACES.with(|surfaces| {
        let mut surfaces = surfaces.borrow_mut();
        let surface = surfaces.entry((window.to_owned(), surface_key.to_owned())).or_insert_with(|| Surface { store: SceneContentStore::new(window, surface_key), chunks: Vec::new(), missing: 0, revision: 0, signature: Default::default(), asked: HashMap::new() });
        surface.store.want(entries);
        if let Some(carrier) = carrier {
            surface.store.accept(carrier, |text| {
                PARSED.with(|parsed| parsed.set(parsed.get() + 1));
                serde_json::from_str(text).ok()
            });
        }
        let picture = surface.store.picture();
        let signature = (picture.chunks.iter().map(|chunk| Arc::as_ptr(chunk) as usize).collect(), picture.missing, surface.store.batch());
        if signature != surface.signature || surface.revision == 0 {
            surface.revision += 1;
            surface.signature = signature;
        }
        surface.chunks = picture.chunks;
        surface.missing = picture.missing;
        format!("{PICTURE}{}\n{window}\n{surface_key}", surface.revision)
    })
}

/// 📮️ The `(resource key, page)` requests to publish now: new ones within [`CANVAS_CONTENT_ASKS`], and page 0 for every
/// one no longer wanted. Each published one is confirmed with [`canvas_content_asked`].
pub fn canvas_content_asks(window: &str, surface_key: &str) -> Vec<(String, u32)> {
    SURFACES.with(|surfaces| {
        let surfaces = surfaces.borrow();
        let Some(surface) = surfaces.get(&(window.to_owned(), surface_key.to_owned())) else { return Vec::new() };
        let wanted = surface.store.batch().into_iter().take(CANVAS_CONTENT_ASKS).collect::<Vec<_>>();
        let keys = wanted.iter().map(|(key, _)| key.as_str()).collect::<HashSet<_>>();
        let released = surface.asked.keys().filter(|key| !keys.contains(key.as_str())).map(|key| (key.clone(), 0));
        released.chain(wanted.iter().filter(|(key, page)| surface.asked.get(key) != Some(page)).cloned()).collect()
    })
}

/// ✅️ Records one published request.
pub fn canvas_content_asked(window: &str, surface_key: &str, resource: WindowResource, page: u32) {
    SURFACES.with(|surfaces| {
        if let Some(surface) = surfaces.borrow_mut().get_mut(&(window.to_owned(), surface_key.to_owned())) {
            if page == 0 { surface.asked.remove(&resource.request_key()); } else { surface.asked.insert(resource.request_key(), page); }
        }
    });
}

/// 📊️ Chunks of a picture not yet current, 0 for a plain layer array.
pub fn canvas_chunks_missing(canvas: &ui_scene::Canvas2dScene) -> usize {
    surface_of(&canvas.layers_json).and_then(|key| SURFACES.with(|surfaces| surfaces.borrow().get(&key).map(|surface| surface.missing))).unwrap_or(0)
}

/// 🧹️ Drops every picture of a retired window.
pub fn retire_canvas_content(window: &str) {
    SURFACES.with(|surfaces| surfaces.borrow_mut().retain(|(held, _), _| held != window));
}

fn records(json: &str) -> Vec<Value> {
    serde_json::from_str(json).unwrap_or_default()
}

fn typed<T: DeserializeOwned + Clone + 'static>(chunk: &Chunk) -> Rc<Vec<Option<T>>> {
    let key = (TypeId::of::<T>(), Arc::as_ptr(chunk) as usize);
    if let Some(held) = TYPED.with(|typed| typed.borrow().get(&key).and_then(|(_, held)| held.clone().downcast::<Vec<Option<T>>>().ok())) {
        return held;
    }
    let held = Rc::new(chunk.iter().map(|record| T::deserialize(record).ok()).collect::<Vec<_>>());
    TYPED.with(|typed| {
        let mut typed = typed.borrow_mut();
        if typed.len() >= CACHE_ENTRIES * 4 { typed.clear(); }
        typed.insert(key, (chunk.clone(), held.clone() as Rc<dyn Any>));
    });
    held
}

fn moved(record: &Value, ids: &HashSet<&str>, matrix: &[f64]) -> Option<Value> {
    let named = record["id"].as_str().is_some_and(|id| ids.contains(id)) || record["groups"].as_array().is_some_and(|groups| groups.iter().any(|group| group["id"].as_str().is_some_and(|id| ids.contains(id))));
    if !named || matrix.len() != 6 { return None; }
    let held = record["transform"].as_array()?.iter().map(Value::as_f64).collect::<Option<Vec<_>>>()?;
    if held.len() != 6 { return None; }
    let [a, b, c, d, e, f] = [matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5]];
    let mut record = record.clone();
    record["transform"] = serde_json::json!([a * held[0] + c * held[1], b * held[0] + d * held[1], a * held[2] + c * held[3], b * held[2] + d * held[3], a * held[4] + c * held[5] + e, b * held[4] + d * held[5] + f]);
    Some(record)
}

fn assemble<T: DeserializeOwned + Clone + 'static>(chunks: &[Chunk], overlay: &[Value]) -> Vec<T> {
    let mut replacements: HashMap<&str, Vec<&Value>> = HashMap::new();
    let mut moves: Vec<(HashSet<&str>, Vec<f64>)> = Vec::new();
    let mut appended = Vec::new();
    for record in overlay {
        if record["role"] == "move" {
            let ids = record["ids"].as_array().map(|ids| ids.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
            let matrix = record["matrix"].as_array().map(|matrix| matrix.iter().filter_map(Value::as_f64).collect()).unwrap_or_default();
            moves.push((ids, matrix));
        } else if let (true, Some(id)) = (record["replaces"] == true, record["id"].as_str()) {
            replacements.entry(id).or_default().push(record);
        } else {
            appended.push(record);
        }
    }
    let mut out = Vec::new();
    let mut trailing = Vec::new();
    let mut placed = HashSet::new();
    for chunk in chunks {
        let held = typed::<T>(chunk);
        for (record, layer) in chunk.iter().zip(held.iter()) {
            let id = record["id"].as_str().unwrap_or_default();
            if id == SELECTION_RECORD {
                trailing.extend(layer.clone());
                continue;
            }
            if let Some((id, replacement)) = replacements.get_key_value(id) {
                if placed.insert(*id) { out.extend(replacement.iter().filter_map(|record| T::deserialize(*record).ok())); }
                continue;
            }
            match moves.iter().find_map(|(ids, matrix)| moved(record, ids, matrix)) {
                Some(record) => out.extend(T::deserialize(&record).ok()),
                None => out.extend(layer.clone()),
            }
        }
    }
    for record in overlay {
        let Some(id) = record["id"].as_str().filter(|_| record["replaces"] == true) else { continue };
        if !placed.contains(id) { out.extend(T::deserialize(record).ok()); }
    }
    out.extend(appended.into_iter().filter_map(|record| T::deserialize(record).ok()));
    out.extend(trailing);
    out
}

/// 📚️ The layer records of a canvas in paint order, as `T`: of a manifest surface from the chunks that arrived with the
/// overlay applied, else parsed from the plain arrays. Assembled once per publication.
pub fn canvas_layers<T: DeserializeOwned + Clone + 'static>(canvas: &ui_scene::Canvas2dScene) -> Rc<Vec<T>> {
    let key = (TypeId::of::<T>(), canvas.layers_json.clone());
    let overlay = canvas.overlay_layers_json.as_ref();
    if let Some(held) = PICTURES.with(|pictures| pictures.borrow().get(&key).filter(|(held, _)| held.as_ref() == overlay).and_then(|(_, layers)| layers.clone().downcast::<Vec<T>>().ok())) {
        return held;
    }
    let layers = Rc::new(match surface_of(&canvas.layers_json) {
        Some(surface) => {
            let chunks = SURFACES.with(|surfaces| surfaces.borrow().get(&surface).map(|surface| surface.chunks.clone())).unwrap_or_default();
            assemble::<T>(&chunks, &overlay.map(|overlay| records(overlay)).unwrap_or_default())
        }
        None => records(&canvas.folded_layers_json()).iter().filter_map(|record| T::deserialize(record).ok()).collect(),
    });
    PICTURES.with(|pictures| {
        let mut pictures = pictures.borrow_mut();
        if pictures.len() >= CACHE_ENTRIES { pictures.clear(); }
        pictures.insert(key, (overlay.cloned(), layers.clone() as Rc<dyn Any>));
    });
    layers
}

/// 🔢️ Roughly how many records a canvas paints, without assembling its picture: a plain array by its length, a manifest
/// surface by the records that arrived.
pub fn canvas_layer_count(canvas: &ui_scene::Canvas2dScene) -> usize {
    let overlay = canvas.overlay_layers_json.as_ref().map_or(0, String::len) / 64;
    overlay + surface_of(&canvas.layers_json).map_or(canvas.layers_json.len() / 64, |surface| SURFACES.with(|surfaces| surfaces.borrow().get(&surface).map_or(0, |surface| surface.chunks.iter().map(|chunk| chunk.len()).sum())))
}

/// 🪪️ The meta records of a canvas, without assembling its picture: a manifest surface carries them in its overlay.
pub fn canvas_meta_layers(canvas: &ui_scene::Canvas2dScene) -> Vec<Value> {
    let source = match surface_of(&canvas.layers_json) {
        Some(_) => canvas.overlay_layers_json.as_deref().map(records).unwrap_or_default(),
        None => records(&canvas.folded_layers_json()),
    };
    source.into_iter().filter(|record| record["role"] == "meta").collect()
}

#[cfg(test)]
#[path = "../🧪️tests/🧊️canvas-content/🦀️.rs"]
mod tests;
