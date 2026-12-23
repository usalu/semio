//! 🎞️ Shared read-only Raster scene projection.

use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterLayerNode;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;
use semio_framework_pack_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;
use std::sync::{Arc, Weak};

/// 📡️ Document JSON for the WASM compositor, omitting embedded assets — mirrors premigration
/// `rasterDocumentToSyncJson`. Stays app-level next to {@link raster_scene}, its only caller.
///
/// 🛡️ Built field by field rather than from `RasterSnapshot`'s own `ToValue`, because the compositor
/// reads its pixels from `assetsJson` (resolved content) and must not also carry the `assets` HANDLE
/// pool. The layer forest itself — including a group's children and an adjustment's `params` owned
/// map — goes through the artifact's real derived codec.
pub fn document_sync_json(document: &RasterSnapshot) -> String {
    let mut fields = vec![("schema".to_string(), semio_framework_value::DslValue::String(document.schema.clone())), ("id".to_string(), semio_framework_value::DslValue::String(document.id.clone()))];
    if let Some(title) = &document.title {
        fields.push(("title".to_string(), semio_framework_value::DslValue::String(title.clone())));
    }
    fields.push(("canvas".to_string(), semio_framework_value::ToValue::to_value(&document.canvas)));
    if !document.guides.is_empty() {
        fields.push(("guides".to_string(), semio_framework_value::DslValue::Array(document.guides.iter().map(semio_framework_value::ToValue::to_value).collect())));
    }
    fields.push(("layers".to_string(), semio_framework_value::DslValue::Array(document.layers.iter().map(semio_framework_value::ToValue::to_value).collect())));
    semio_framework_pack_json::from_dsl_value(&semio_framework_value::DslValue::Object(fields)).to_string()
}

/// 🗃️ One image already encoded for a scene, kept while a snapshot still owns its decoded content and the memo has room.
struct EncodedImage {
    owner: Weak<SemioImageSnapshot>,
    data: Arc<str>,
    reference: String,
    used: u64,
}

/// 🧺️ Base64 bytes the memo keeps beyond the images of the latest projection: what undo, redo and a second window return to.
const IDLE_ENCODING_BUDGET: usize = 32 * 1024 * 1024;

/// ♻️ Drops the encodings no snapshot owns any more, then, oldest first, those the projection `tick` did not name until
/// they fit `budget`. The named ones stay whatever they weigh.
fn evict(memo: &mut BTreeMap<String, EncodedImage>, tick: u64, budget: usize) {
    memo.retain(|_, entry| entry.owner.strong_count() > 0);
    let mut idle: usize = memo.values().filter(|entry| entry.used != tick).map(|entry| entry.data.len()).sum();
    while idle > budget {
        let Some((digest, length)) = memo.iter().filter(|(_, entry)| entry.used != tick).min_by_key(|(_, entry)| entry.used).map(|(digest, entry)| (digest.clone(), entry.data.len())) else { return };
        memo.remove(&digest);
        idle -= length;
    }
}

#[path = "🕰️superseded/🦀️.rs"]
mod superseded;

thread_local! {
    static SUPERSEDED_IMAGES: RefCell<superseded::Superseded> = RefCell::new(superseded::Superseded::default());
    static ENCODED_IMAGES: RefCell<BTreeMap<String, EncodedImage>> = const { RefCell::new(BTreeMap::new()) };
    static PUBLISHED_IMAGES: RefCell<BTreeMap<(String, String), VecDeque<String>>> = const { RefCell::new(BTreeMap::new()) };
    static PROJECTIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
thread_local! {
    static IMAGE_ENCODES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 🔢️ Images this thread has PNG-encoded, and the encodings it still holds.
#[cfg(test)]
pub(crate) fn scene_image_census() -> (usize, usize) {
    (IMAGE_ENCODES.get(), ENCODED_IMAGES.with_borrow(BTreeMap::len))
}

/// 🪙️ The base64 encoded image of `digest` — a key that changes exactly when the visible pixels change — as a JSON string, and its content reference; encoded and hashed on first sight only.
fn encoded_image(memo: &mut BTreeMap<String, EncodedImage>, tick: u64, digest: &str, image: &Arc<SemioImageSnapshot>) -> Option<(Arc<str>, String)> {
    if let Some(entry) = memo.get_mut(digest) {
        entry.owner = Arc::downgrade(image);
        entry.used = tick;
        return Some((entry.data.clone(), entry.reference.clone()));
    }
    let asset = crate::raster_asset_from_semio_image_snapshot(image).ok()?;
    #[cfg(test)]
    IMAGE_ENCODES.set(IMAGE_ENCODES.get() + 1);
    let data: Arc<str> = format!("\"{}\"", semio_framework_value::bytes::encode_base64(asset.data.as_slice())).into();
    let reference = semio_plugin::SceneContent::default().insert(data.clone()).ok()?;
    memo.insert(digest.to_owned(), EncodedImage { owner: Arc::downgrade(image), data: data.clone(), reference: reference.clone(), used: tick });
    Some((data, reference))
}

/// 🧾️ One image of a projection, with the image key and digest its entry names and its pixels once they are here.
struct ProjectedImage<'a> {
    asset_id: &'a str,
    digest: &'a str,
    pixels: Option<ProjectedPixels>,
}

/// 🖼️ The size, JSON data text and content reference of a materialized image.
struct ProjectedPixels {
    width: u32,
    height: u32,
    data: Arc<str>,
    reference: String,
}

/// 🗂️ The images of `document.assets` in asset id order; a handle without materialized content is pending.
fn projected_images(document: &RasterSnapshot) -> Vec<ProjectedImage<'_>> {
    let tick = PROJECTIONS.get() + 1;
    PROJECTIONS.set(tick);
    ENCODED_IMAGES.with_borrow_mut(|memo| {
        let resolved: BTreeMap<&str, ProjectedImage<'_>> = document.assets.keys().filter_map(|asset_id| {
            let handle = document.assets.get(asset_id)?;
            let pixels = match handle.local_owner::<SemioImageSnapshot>() {
                Some(image) => {
                    let (data, reference) = encoded_image(memo, tick, &handle.child_id, &image)?;
                    Some(ProjectedPixels { width: image.width, height: image.height, data, reference })
                }
                None => None,
            };
            Some((asset_id.as_str(), ProjectedImage { asset_id: asset_id.as_str(), digest: handle.child_id.as_str(), pixels }))
        }).collect();
        evict(memo, tick, IDLE_ENCODING_BUDGET.saturating_sub(SUPERSEDED_IMAGES.with_borrow(superseded::Superseded::held_bytes)));
        resolved.into_values().collect()
    })
}

/// 🧩️ The assets lane `{ assetId: { digest, mime, width, height, <member> } }` of `images`, `member` writing the last member of one
/// entry. A pending image keeps its entry as `{ digest, mime, pending: true }`, so no host takes it for removed.
fn assets_lane(images: &[ProjectedImage<'_>], capacity: usize, member: impl Fn(&mut String, &ProjectedPixels)) -> String {
    let quoted = |text: &str| semio_framework_pack_json::to_string(&Value::String(text.to_owned()));
    let mut json = String::with_capacity(2 + capacity);
    json.push('{');
    for image in images {
        if json.len() > 1 {
            json.push(',');
        }
        let _ = write!(json, "{}:{{\"digest\":{},\"mime\":\"image/png\",", quoted(image.asset_id), quoted(image.digest));
        match &image.pixels {
            Some(pixels) => {
                let _ = write!(json, "\"width\":{},\"height\":{},", pixels.width, pixels.height);
                member(&mut json, pixels);
            }
            None => json.push_str("\"pending\":true"),
        }
        json.push('}');
    }
    json.push('}');
    json
}

/// 🫳️ The assets lane that carries every image inline as `data`.
fn inline_assets_lane(images: &[ProjectedImage<'_>]) -> String {
    assets_lane(images, images.iter().map(|image| image.pixels.as_ref().map_or(0, |pixels| pixels.data.len()) + 192).sum(), |json, pixels| {
        let _ = write!(json, "\"data\":{}", pixels.data);
    })
}

/// 🧩️ Names every image of `document.assets` by the `digest` of its child handle, as
/// `{ assetId: { digest, mime, width, height, data } }`; `mime` says how `data` is encoded. The image of a digest is encoded once and
/// reused while a snapshot owns that content and it fits [`IDLE_ENCODING_BUDGET`]; a handle without materialized content is pending.
///
/// @see the paint host's image ledger (`🖌️Paint2dHost/🖼️images`), which decodes a digest only when its canvas lacks it
pub fn assets_json_from_document(document: &RasterSnapshot) -> String {
    inline_assets_lane(&projected_images(document))
}

/// 🧠️ Image digests remembered per window and surface as already published: what undo, redo and a toggled layer return to.
const REMEMBERED_IMAGES: usize = 256;

/// 🗒️ Records `shown` as published in `published`, oldest first, and returns those it did not hold. It keeps the last
/// `capacity` digests, and never fewer than `shown`.
fn remember<'a>(published: &mut VecDeque<String>, shown: &BTreeSet<&'a str>, capacity: usize) -> BTreeSet<&'a str> {
    let held: BTreeSet<&str> = published.iter().map(String::as_str).collect();
    let fresh = shown.iter().copied().filter(|digest| !held.contains(digest)).collect();
    published.retain(|digest| !shown.contains(digest.as_str()));
    published.extend(shown.iter().map(|digest| (*digest).to_owned()));
    let excess = published.len().saturating_sub(capacity.max(shown.len()));
    published.drain(..excess);
    fresh
}

/// 👀️ Adds the asset ids the visible layers of `layers` paint from, their enabled masks included.
fn visible_assets<'a>(layers: &'a [RasterLayerNode], assets: &mut BTreeSet<&'a str>) {
    for layer in layers {
        let (mask, image, children) = match layer {
            RasterLayerNode::Pixel { visible: true, image_key, mask, .. } => (mask.as_ref(), image_key.as_deref(), None),
            RasterLayerNode::Group { visible: true, mask, children, .. } => (mask.as_ref(), None, Some(children)),
            _ => continue,
        };
        assets.extend(image);
        assets.extend(mask.filter(|mask| mask.enabled).and_then(|mask| mask.image_key.as_deref()));
        if let Some(children) = children { visible_assets(children, assets); }
    }
}

/// 🎰️ Adds the image key every pixel layer and mask of `layers` paints from, by `pixels:<layer>` or `mask:<layer>`.
fn image_slots<'a>(layers: &'a [RasterLayerNode], slots: &mut Vec<(String, &'a str)>) {
    for layer in layers {
        let (id, image, mask, children) = match layer {
            RasterLayerNode::Pixel { id, image_key, mask, .. } => (id, image_key.as_deref(), mask.as_ref(), None),
            RasterLayerNode::Group { id, mask, children, .. } => (id, None, mask.as_ref(), Some(children)),
            _ => continue,
        };
        slots.extend(image.map(|image| (format!("pixels:{id}"), image)));
        slots.extend(mask.and_then(|mask| mask.image_key.as_deref()).map(|image| (format!("mask:{id}"), image)));
        if let Some(children) = children { image_slots(children, slots); }
    }
}

/// 🙋️ The content keys (`<digest>.<bytes>`) `requests` asks of the surface `surface_id`.
fn asked_content(requests: &semio_plugin::WindowResourceRequests<'_>, surface_id: &str) -> BTreeSet<String> {
    use semio_plugin::plugin_app_close_prelude::window_resource::{WindowResource, WINDOW_RESOURCE_CONTENT_BODY_KEY};
    let owner = WindowResource::owner_digest(requests.window_id, &format!("{surface_id}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}"));
    requests.requests.iter().filter(|request| request.body_key == requests.body_key && request.open.is_none() && request.rows == 1)
        .filter_map(|request| WindowResource::parse_request_key(&request.node_key).filter(|resource| resource.owner == owner))
        .map(|resource| format!("{:016x}.{}", resource.digest, resource.bytes))
        .collect()
}

/// 📮️ Publishes the paint surface `surface_id` of `scene`, whose assets lane is filled from `document`.
///
/// A receiver that asks for content gets `{ assetId: { digest, mime, width, height, content } }`, the images it asks
/// for and, unasked, the images whose `digest` was never published to this surface of its window, those of visible layers
/// first; a receiver that dropped one asks. An image superseded while it is being fetched stays servable
/// ([`superseded`]). Any other receiver gets
/// every image inline, and when such a surface is too large to arrive it gets the notice `too_large` instead.
pub fn publish_raster_scene(surface_id: &str, mut scene: semio_plugin::Paint2dScene, document: &RasterSnapshot, name: &str, too_large: &str, requests: Option<&semio_plugin::WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let kind = semio_plugin::plugin_app_close_prelude::SurfaceKind::Paint2d;
    let images = projected_images(document);
    let Some(requests) = requests.filter(|requests| requests.receives_content()) else {
        scene.assets_json = inline_assets_lane(&images);
        return match semio_plugin::scene_surface_within_limits(surface_id, kind, &scene, name, None)? {
            Some(surface) => Ok(surface),
            None => semio_plugin::built_text_node(semio_ui_locale::Label::data(too_large)).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.fixed-capacity", "raster surface notice admission failed")),
        };
    };
    scene.assets_json = assets_lane(&images, images.len() * 256, |json, pixels| {
        let _ = write!(json, "\"content\":\"{}\"", pixels.reference);
    });
    let mut content = semio_plugin::SceneContent::default();
    for pixels in images.iter().filter_map(|image| image.pixels.as_ref()) {
        content.insert_keyed(pixels.reference.clone(), pixels.data.clone())?;
    }
    let published = (requests.window_id.to_owned(), surface_id.to_owned());
    let mut slots = Vec::new();
    image_slots(&document.layers, &mut slots);
    let offers = slots.into_iter().filter_map(|(slot, asset_id)| {
        let pixels = images.iter().find(|image| image.asset_id == asset_id)?.pixels.as_ref()?;
        Some((slot, superseded::Offer { reference: pixels.reference.clone(), data: pixels.data.clone() }))
    }).collect();
    for held in SUPERSEDED_IMAGES.with_borrow_mut(|surfaces| surfaces.publish(published.clone(), offers, &asked_content(requests, surface_id), IDLE_ENCODING_BUDGET)) {
        content.insert_keyed(held.reference, held.data)?;
    }
    let mut remembered = PUBLISHED_IMAGES.with_borrow(|windows| windows.get(&published).cloned()).unwrap_or_default();
    let fresh = remember(&mut remembered, &images.iter().filter(|image| image.pixels.is_some()).map(|image| image.digest).collect(), REMEMBERED_IMAGES);
    let mut visible = BTreeSet::new();
    visible_assets(&document.layers, &mut visible);
    let mut pushing: Vec<&ProjectedImage<'_>> = images.iter().filter(|image| fresh.contains(image.digest)).collect();
    pushing.sort_by_key(|image| !visible.contains(image.asset_id));
    let asked = requests.with_content_pushed(surface_id, pushing.into_iter().filter_map(|image| image.pixels.as_ref()).map(|pixels| pixels.reference.as_str()));
    let pushed = semio_plugin::WindowResourceRequests { window_id: requests.window_id, body_key: requests.body_key, requests: &asked };
    let pages = semio_plugin::prepare_scene_pages_with_content(surface_id, scene, content, requests.window_id)?;
    let surface = semio_plugin::scene_surface_from_pages(surface_id, kind, &pages, name, None, &pushed)?;
    PUBLISHED_IMAGES.with_borrow_mut(|windows| windows.insert(published, remembered));
    Ok(surface)
}


/// 🖼️ Projects a read-only surface without selection or editing state.
pub fn raster_readonly_scene(document: &RasterSnapshot, view_mode: &str) -> semio_plugin::Paint2dScene {
    semio_plugin::Paint2dScene { assets_json: assets_json_from_document(document), ..raster_readonly_spine(document, view_mode) }
}

/// 🦴️ [`raster_readonly_scene`] with an empty assets lane, which [`publish_raster_scene`] fills.
pub fn raster_readonly_spine(document: &RasterSnapshot, view_mode: &str) -> semio_plugin::Paint2dScene {
    semio_plugin::Paint2dScene {
        selection_cancellation: None, selection_merge: None, composite_window_id: None, composite_camera_json: None,
        document_sync_json: document_sync_json(document), assets_json: String::new(),
        camera_json: semio_framework_pack_json::to_json_string(&semio_s_artifact_raster_raster_model::RasterCamera::default()),
        selection_json: "[]".into(), hovered_id: None, active_utility: "panCanvas".into(),
        brush_size: 24.0, brush_opacity: 1.0, brush_color: "#2878dc".into(), brush_hardness: 1.0,
        paint_target: "pixels".into(), mask_value: 255, fill_tolerance: 24,
        editing_options: semio_plugin::Paint2dEditingOptions { filter_kind: "invert".into(), filter_amount: 0.0, image_grid: semio_plugin::Paint2dImageGrid { x: 0, y: 0, width: 512, height: 512, bilinear: false }, view_aids: Default::default(), paint_tools: Default::default() },
        pixel_selection_json: None, text_edit: None, view_mode: view_mode.into(), composite_viewport_json: None, lanes: Vec::new(),
    }
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
