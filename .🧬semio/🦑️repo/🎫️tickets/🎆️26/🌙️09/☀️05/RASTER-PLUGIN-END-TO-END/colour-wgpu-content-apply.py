"""Applies the native wgpu half of design-image-content-publication-2026-12-23.md.

Run with `python3 -I colour-wgpu-content-apply.py [--check]`. Every anchor must occur exactly once; nothing is
written unless every edit, new file and lock entry is valid. Exit 1: an anchor is missing or ambiguous. Exit 2:
already applied.
"""

import json
import pathlib
import sys

CHECK = "--check" in sys.argv[1:]
ROOT = next(folder for folder in pathlib.Path(__file__).resolve().parents if (folder / "Cargo.lock").is_file() and (folder / "🧰️framework").is_dir())

FW = "🧰️framework"
UI = f"{FW}/🔨️modules/🖱️ui"
ENG = f"{FW}/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
EL = f"{ENG}/🧱️elements"
TG = f"{ENG}/🎯️targets/🧊️wgpu"
SURFACE = f"{FW}/🔨️modules/🗺️surface/🎨️paint"

WR = f"{UI}/🧬️contract/🚚️window-resource"
TREE = f"{UI}/🌳️retained/🌳️tree"
ATTACH = f"{EL}/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🧩️engine-surface-attach"
PAINT_ATTACH = f"{ATTACH}/🖌️paint-editor-and-composite/🦀️.rs"
REGISTRY = f"{EL}/⚙️EngineCanvas/🎯️targets/🧊️wgpu/🗂️engine-surface-registry"
ENTRY = f"{EL}/🎞️Scenes/🎯️targets/🧊️wgpu/🎨️scene-render-entry/🦀️.rs"
INTRO = f"{EL}/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection"
LAWS = f"{EL}/⚙️EngineCanvas/🧪️tests/🖌️wgpu-paint2d-engine"
LAW = f"{LAWS}/🚚️image-content-laws"

EDITS = []


def replace(path, old, new):
    EDITS.append((path, old, new))


def after(path, anchor, added):
    EDITS.append((path, anchor, anchor + added))


def before(path, anchor, added):
    EDITS.append((path, anchor, added + anchor))


STORE = f"{WR}/🧊️content-store/🦀️.rs"
after(STORE, "    done: HashSet<String>,\n", "    retries: HashMap<String, u8>,\n")
replace(STORE, "gone: HashSet::new(), done: HashSet::new() }", "gone: HashSet::new(), done: HashSet::new(), retries: HashMap::new() }")
after(STORE, "        self.gone.clear();\n", "        self.retries.clear();\n")
before(STORE, "    /// 📨️ The next `(resource key, page)` requests in manifest order, within the contract's batch limits.\n", """    /// 🫴️ Takes a body another holder already has, so it is never asked for.
    pub fn hold(&mut self, reference: &str, body: Arc<T>) {
        for key in keys(reference) {
            self.readers.remove(key);
            self.texts.remove(key);
            self.done.insert(key.to_owned());
        }
        self.parsed.insert(reference.to_owned(), body);
    }

    /// 📊️ Bytes arrived and bytes named by the newest manifest.
    pub fn progress(&self) -> (usize, usize) {
        let mut seen = HashSet::new();
        let (mut received, mut total) = (0, 0);
        for entry in &self.entries {
            for key in keys(&entry.reference) {
                if !seen.insert(key) { continue; }
                let Some(resource) = self.resource(key) else { continue };
                let bytes = resource.bytes as usize;
                total += bytes;
                received += if self.parsed.contains_key(&entry.reference) || self.texts.contains_key(key) { bytes } else { self.readers.get(key).map_or(0, WindowResourceReader::completed_bytes) };
            }
        }
        (received, total)
    }

    /// 🗂️ The parsed body of one reference, `None` until every part of it arrived.
    pub fn body(&self, reference: &str) -> Option<Arc<T>> {
        self.parsed.get(reference).cloned()
    }

    /// 🔁️ Asks every `gone` part again, each at most `limit` times for one manifest; call once for every new publication, before its frames are accepted.
    pub fn retry_gone(&mut self, limit: u8) {
        let retries = &mut self.retries;
        self.gone.retain(|part| {
            let tried = retries.entry(part.clone()).or_default();
            if *tried >= limit { return true; }
            *tried += 1;
            false
        });
    }

    /// 🕳️ Whether a part of `reference` stayed `gone` through `limit` retries.
    pub fn exhausted(&self, reference: &str, limit: u8) -> bool {
        keys(reference).any(|key| self.gone.contains(key) && self.retries.get(key).copied().unwrap_or(0) >= limit)
    }

""")
before(f"{WR}/🧪️tests/🧊️content-store/🦀️.rs", "#[test]\nfn manifests_load_in_batches_keep_stale_chunks_and_parse_each_body_once() {\n", """#[test]
fn a_gone_answer_is_asked_again_a_bounded_number_of_times_and_a_held_body_is_not_asked_for() {
    let large = ["a", "b"].map(|fill| fill.repeat(800 * 1024));
    let mut store = SceneContentStore::<String>::new("window", "surface");
    store.want(large.iter().enumerate().map(|(index, body)| ContentEntry { name: index.to_string(), reference: window_content_key(body) }).collect());
    assert_eq!(store.progress(), (0, 1600 * 1024));
    store.hold(&window_content_key(&large[1]), std::sync::Arc::new(large[1].clone()));
    assert_eq!((store.batch().len(), store.progress()), (1, (800 * 1024, 1600 * 1024)));
    let request = store.batch()[0].0.clone();
    let gone = format!("{request} gone\\n");
    for _ in 0..2 {
        store.accept(&gone, |text| Some(text.to_owned()));
        assert!(store.batch().iter().all(|(key, _)| *key != request));
        assert!(!store.exhausted(&window_content_key(&large[0]), 2));
        store.retry_gone(2);
        assert!(store.batch().iter().any(|(key, _)| *key == request));
    }
    store.accept(&gone, |text| Some(text.to_owned()));
    store.retry_gone(2);
    assert!(store.batch().iter().all(|(key, _)| *key != request));
    assert!(store.exhausted(&window_content_key(&large[0]), 2));
    assert!(store.body(&window_content_key(&large[0])).is_none());
}

""")

after(f"{TREE}/🍃️nodes/🦀️.rs", '#[path = "🧊️canvas-content/🦀️.rs"]\npub mod canvas_content;\n', """
#[path = "🎨️paint-content/🦀️.rs"]
pub mod paint_content;
""")
after(f"{TREE}/🦀️.rs", "pub use semio_ui_retained_tree_tree::canvas_content;\n", "pub use semio_ui_retained_tree_tree::paint_content;\n")
after(f"{TREE}/🔀️reconcile/🦀️.rs", "optional_contract_label, receive_manifest, ", "receive_paint, ")

ROUTING = f"{TREE}/🔀️reconcile/🧾️record-routing-and-actions/🦀️.rs"
replace(ROUTING, """    let carrier = record.children.iter().filter_map(|id| document.record(*id)).find(|child| child.key.as_str() == ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY).and_then(|child| lane_payload(document, child));
    scene.layers_json = crate::canvas_content::receive_canvas_manifest(window, record.key.as_str(), &scene.layers_json, carrier.as_deref());
}
""", """    scene.layers_json = crate::canvas_content::receive_canvas_manifest(window, record.key.as_str(), &scene.layers_json, content_carrier(document, record).as_deref());
}

fn content_carrier(document: &UiDocumentTree, record: &UiNodeRecord) -> Option<String> {
    record.children.iter().filter_map(|id| document.record(*id)).find(|child| child.key.as_str() == ui_contract::window_resource::WINDOW_RESOURCE_CONTENT_BODY_KEY).and_then(|child| lane_payload(document, child))
}

fn paged_paint_lanes(document: &UiDocumentTree, record: &UiNodeRecord, declared: &[ui_scene::SceneLaneRef]) -> Vec<crate::paint_content::PagedPaintLane> {
    let mut lanes = Vec::new();
    for child in record.children.iter().filter_map(|id| document.record(*id)) {
        let Some(lane) = ui_scene::Paint2dSceneLane::from_body_key(child.key.as_str()) else { continue };
        let Some(reference) = declared.iter().find(|entry| entry.lane == lane.name()) else { continue };
        let segments: Vec<_> = child.children.iter().filter_map(|id| document.record(*id)).collect();
        if !segments.iter().any(|segment| ui_contract::window_resource::WindowResourcePage::parse(segment.key.as_str()).is_some()) { continue; }
        let pages = segments.iter().map(|segment| (segment.key.as_str().to_owned(), lane_payload(document, segment).unwrap_or_default())).collect();
        lanes.push(crate::paint_content::PagedPaintLane { body_key: lane.body_key(), hash: reference.hash.clone(), bytes: reference.bytes as usize, pages });
    }
    lanes
}

/// 🎨️ Hands a paint surface's publication to its content store: paged lanes are filled with their last whole text, the
/// assets lane says which pictures arrived, and a `progress` lane changes exactly when the surface has to paint or ask again.
pub(super) fn receive_paint(document: &UiDocumentTree, record: &UiNodeRecord, window: &str, scene: &mut ui_scene::Paint2dScene) {
    let paged = paged_paint_lanes(document, record, &scene.lanes);
    let carrier = content_carrier(document, record);
    let fields = crate::paint_content::PaintFields { document: &mut scene.document_sync_json, assets: &mut scene.assets_json, selection: &mut scene.pixel_selection_json };
    let revision = crate::paint_content::receive_paint_publication(window, record.key.as_str(), &paged, fields, carrier.as_deref());
    if revision > 0 {
        scene.lanes.push(ui_scene::SceneLaneRef { lane: "progress".into(), bytes: revision, hash: String::new() });
    }
}
""")

replace(f"{TREE}/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs", """ui_scene::Paint2dSceneLane::name));
                scene.lanes = declared;
""", """ui_scene::Paint2dSceneLane::name));
                scene.lanes = declared;
                receive_paint(document, record, surface, &mut scene);
""")

replace(f"{EL}/🎞️Scenes/🎯️targets/🧊️wgpu/🗃️scene-state/🦀️.rs", "canvas_layers, canvas_meta_layers, retire_canvas_content};\n", """canvas_layers, canvas_meta_layers, retire_canvas_content};
pub use semio_ui_retained_tree::paint_content::{paint_content_asked, paint_content_asks, paint_image_notice, paint_image_status, paint_loading, paint_loading_action, paint_loading_button_contains, retire_paint_content, stage_paint_image_notice, toggle_paint_loading, PaintImageNotice, PaintImageState};
""")
after(f"{EL}/🗣️Interpreter/🎯️targets/🧊️wgpu/🖼️ui-image-loading/🚚️window-source/🦀️.rs",
      "    semio_renderer_wgpu_scene_state::retire_canvas_content(window);\n",
      "    semio_renderer_wgpu_scene_state::retire_paint_content(window);\n")

INTERACTION = f"{EL}/🗣️Interpreter/🎯️targets/🧊️wgpu/🖱️scene-interaction/🦀️.rs"
after(INTERACTION, "                    request_canvas_content(&mut ctx, self.window_id, self.window_generation, surface_key);\n                }\n",
      """                if let Some(surface_key) = scene.pane_id.as_deref().filter(|_| scene.paint_2d.is_some()) {
                    request_paint_content(&mut ctx, self.window_id, self.window_generation, surface_key);
                }
""")
before(INTERACTION, "/// 🧲️ Hands a World3d surface the `delta`", """/// 📮️ Publishes the page requests a paint surface still waits for; an unpublished one is retried on the next paint.
fn request_paint_content(ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64, surface_key: &str) {
    publish_paint_content_asks(ctx.input, window, generation, surface_key);
}

fn publish_paint_content_asks(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, window: &str, generation: u64, surface_key: &str) {
    use ui_contract::window_resource::WindowResource;
    for ask in semio_renderer_wgpu_scene_state::paint_content_asks(window, surface_key) {
        let Some(resource) = WindowResource::parse_request_key(&ask.key) else { continue };
        if !semio_renderer_wgpu_scene_canvas2d::ui_image_loading::publish_window_resource_page_into(input, window, generation, &ask.owner, resource, ask.page) {
            break;
        }
        semio_renderer_wgpu_scene_state::paint_content_asked(window, surface_key, &ask);
    }
}

/// ⏹️ Cancels or resumes the loading of one paint surface and publishes the requests that follow.
pub(crate) fn press_paint_loading(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>, window: &str, generation: u64, surface_key: &str) -> bool {
    if !semio_renderer_wgpu_scene_state::toggle_paint_loading(window, surface_key) {
        return false;
    }
    publish_paint_content_asks(input, window, generation, surface_key);
    true
}

""")
before(INTERACTION, "                SceneIntentEvent::PointerDown { x, y, button, modifiers } => semio_renderer_wgpu_engine_board::paint2d::paint2d_pointer_button_into(scene,",
       """                SceneIntentEvent::PointerDown { x, y, button: 0, .. } if semio_renderer_wgpu_scene_state::paint_loading_button_contains(window_id, &scene.host_id, x, y).is_some() => {
                    if let Some(surface_key) = semio_renderer_wgpu_scene_state::paint_loading_button_contains(window_id, &scene.host_id, x, y) {
                        press_paint_loading(input, window_id, engine.surface_generation(window_id).unwrap_or_default(), &surface_key);
                    }
                    Ok(true)
                }
""")

SOURCE = f"{EL}/🗣️Interpreter/🎯️targets/🧊️wgpu/🖼️ui-image-loading/🚚️window-source/🦀️.rs"
replace(SOURCE, """pub fn publish_window_resource_page(ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64, owner: &str, resource: WindowResource, index: u32) -> bool {
    let generation""", """pub fn publish_window_resource_page(ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64, owner: &str, resource: WindowResource, index: u32) -> bool {
    publish_window_resource_page_into(ctx.input, window, generation, owner, resource, index)
}

/// 📮️ [`publish_window_resource_page`] for a caller that holds only the input authority.
pub fn publish_window_resource_page_into(input: &mut semio_ui_wgpu_input::InputState<semio_ui_declaration::layout::ActionDescriptor>, window: &str, generation: u64, owner: &str, resource: WindowResource, index: u32) -> bool {
    let generation""")
replace(SOURCE, """    ctx.input
        .publish_action("framework", WINDOW_RESOURCE_REQUEST_ACTION_ID""", """    input
        .publish_action("framework", WINDOW_RESOURCE_REQUEST_ACTION_ID""")
replace(f"{EL}/🗣️Interpreter/🎯️targets/🧊️wgpu/🖼️ui-image-loading/🦀️.rs", "publish_window_resource_page, render_window_image_resource", "publish_window_resource_page, publish_window_resource_page_into, render_window_image_resource")

ENGINE = f"{EL}/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine"
before(f"{ENGINE}/📕️close-scene-pointer-and-dispatch/🦀️.rs", "        semio_renderer_wgpu_engine_board::paint2d::paint2d_key_into(scene,&target.window_id,key,locale,input)\n",
       """        if key.key=="Escape"&&scene.pane_id.as_deref().and_then(|surface_key|semio_renderer_wgpu_scene_state::paint_loading(&scene.surface_id,surface_key)).is_some_and(|loading|loading.running&&!loading.cancelled){
            return Ok(crate::scene_interaction::press_paint_loading(input,&scene.surface_id,target.window_generation,scene.pane_id.as_deref().unwrap_or_default()));
        }
""")
before(f"{ENGINE}/♿️accessibility-dispatch-and-focus/🦀️.rs", "    let map_retry = UI_ENGINE.with(|cell| {\n", """    if let Some(host_id) = node_key.strip_suffix(".paint.images.toggle").filter(|_| scene_virtual_accessibility_node_id(node_key) == node_id) {
        if UI_ENGINE.with(|cell| cell.borrow().surface_generation(window_id)) != Some(window_generation) {
            return None;
        }
        if matches!(event, semio_ui_wgpu_events::AccessibilityUiEvent::Activate) {
            if let Some(notice) = semio_renderer_wgpu_scene_state::paint_image_notice(window_id, host_id) {
                crate::scene_interaction::press_paint_loading(input, window_id, window_generation, &notice.surface_key);
            }
        }
        return Some(Vec::new());
    }
""")

DOCK = f"{EL}/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/⚓️dock/🪟️tree-windows/🦀️.rs"
replace(DOCK, "kind == semio_ui_declaration::ui::SurfaceKind::World3d || (", "matches!(kind, semio_ui_declaration::ui::SurfaceKind::World3d | semio_ui_declaration::ui::SurfaceKind::Paint2d) || (")
replace(DOCK, "let offset = if kind == semio_ui_declaration::ui::SurfaceKind::Canvas2d {", "let offset = if matches!(kind, semio_ui_declaration::ui::SurfaceKind::Canvas2d | semio_ui_declaration::ui::SurfaceKind::Paint2d) {")
before(f"{TG}/⚓️shell-dock/🧪️tests/🦀️.rs", '#[cfg(not(target_arch = "wasm32"))]\n#[test]\nfn denied_canvas_removes_an_existing_resource_advertisement() {\n', """#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_paint_body_advertises_that_it_receives_content() {
    use semio_framework::ViewModel;
    use ui_contract::window_resource::{WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET, WINDOW_RESOURCE_SCENE_SUPPORT_KEY};
    let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("paint".into());
    assert!(super::advertise_native_scene_resources(&mut view, "paint", "raster.composite", semio_ui_declaration::ui::SurfaceKind::Paint2d, false));
    assert!(view.tree_windows.iter().any(|row| row.node_key == WINDOW_RESOURCE_SCENE_SUPPORT_KEY && row.offset == WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET));
}

""")

after(f"{SURFACE}/📥️image-upload/🦀️.rs", "    pub fn uploads_pending(&self)->bool{!self.uploads.is_empty()}\n", """    /// 🩶️ Gives `key` a flat picture of `width`×`height` until its own arrives, and answers that picture's identity.
    pub fn show_placeholder_key(&mut self,key:&str,width:u32,height:u32,rgba:[u8;4])->Option<usize>{
        let pixels=(width as usize).checked_mul(height as usize).filter(|pixels|(1..=16777216).contains(pixels))?;
        self.buffers.paint.insert(key.to_owned(),Arc::new(PixelImage {width,height,pixels:rgba.repeat(pixels)}));
        self.images_changed();
        self.image_key_identity(key)
    }
    /// 🪪️ Names the picture `key` shows now; it changes exactly when another picture is installed.
    pub fn image_key_identity(&self,key:&str)->Option<usize>{self.buffers.paint.get(key).map(|image|Arc::as_ptr(image) as usize)}
""")

CACHE = f"{REGISTRY}/🗃️sync-caches-and-surface-helpers/🦀️.rs"
after(CACHE, "    pub assets_json: Option<String>,\n", """    pub asset_digests: std::collections::BTreeMap<String, String>,
    pub placeholders: std::collections::BTreeMap<String, (Option<usize>, bool)>,
""")
after(CACHE, "        && cache.assets_json.is_none()\n", "        && cache.asset_digests.is_empty()\n        && cache.placeholders.is_empty()\n")
after(f"{REGISTRY}/🧯️surface-retirement-ladder/🦀️.rs", "            || Self::close_string(&mut cache.assets_json)\n",
      "            || cache.asset_digests.pop_first().is_some()\n            || cache.placeholders.pop_first().is_some()\n")

after(f"{ATTACH}/🦀️.rs", "    sync_paint2d_scene, sync_text_editor_scene, RasterCompositeProgress,", " paint2d_missing_images,")

replace(PAINT_ATTACH, """    if cache.document_sync_json.as_deref() != Some(paint.document_sync_json.as_str()) {
        let _ = host.sync_document_json(&paint.document_sync_json);
        cache.document_sync_json = Some(paint.document_sync_json.clone());
        changed = true;
    }
    if cache.assets_json.as_deref() != Some(paint.assets_json.as_str()) {
        let previous = paint2d_asset_rows(cache.assets_json.as_deref().unwrap_or_default());
        let next = paint2d_asset_rows(&paint.assets_json);
        for key in previous.keys().filter(|key| !next.contains_key(*key)) {
            host.release_image_key(key);
        }
        for (key, row) in next.iter().filter(|(key, row)| previous.get(*key) != Some(*row)) {
            if let Some(bytes) = paint2d_asset_bytes(row) {
                let _ = host.begin_upload_image_key(key, &bytes);
            }
        }
        cache.assets_json = Some(paint.assets_json.clone());
        changed = true;
    }
""", """    let document_changed = cache.document_sync_json.as_deref() != Some(paint.document_sync_json.as_str());
    if document_changed {
        let renamed = paint2d_renamed_keys(cache.document_sync_json.as_deref().unwrap_or_default(), &paint.document_sync_json);
        let _ = host.sync_document_json(&paint.document_sync_json);
        for (previous, next) in renamed {
            if cache.asset_digests.contains_key(&next) {
                continue;
            }
            let Some(digest) = cache.asset_digests.get(&previous).cloned() else { continue };
            if host.share_image_key(&previous, &next) {
                cache.asset_digests.insert(next, digest);
            }
        }
        cache.document_sync_json = Some(paint.document_sync_json.clone());
        changed = true;
    }
    if !paint.assets_json.is_empty() && (document_changed || cache.assets_json.as_deref() != Some(paint.assets_json.as_str())) {
        sync_raster_images(host, cache, paint, theme);
        cache.assets_json = Some(paint.assets_json.clone());
        changed = true;
    }
""")
replace(PAINT_ATTACH, """/** 🖼️ `Paint2dScene.assets_json`'s `{ key: { mime, data } }` rows by key; empty when there are none. */
""", """/** 🖼️ Uploads every picture the host lacks, releases the keys that no row and no layer names and shows a flat
 * picture for a pixel layer whose own has not arrived; a key whose next picture is still arriving keeps its previous one. */
fn sync_raster_images(host: &mut RasterHost, cache: &mut RasterSyncCache, paint: &semio_ui_declaration::ui::Paint2dScene, theme: &Theme) {
    let rows = paint2d_asset_rows(&paint.assets_json);
    for (key, row) in &rows {
        let digest = paint2d_asset_digest(row);
        if cache.asset_digests.get(key) == Some(&digest) {
            continue;
        }
        let source = cache.asset_digests.iter().find(|(_, held)| **held == digest).map(|(source, _)| source.clone());
        let taken = source.is_some_and(|source| host.share_image_key(&source, key)) || paint2d_asset_bytes(row).is_some_and(|bytes| host.begin_upload_image_key(key, &bytes).is_ok());
        if taken {
            cache.asset_digests.insert(key.clone(), digest);
        }
    }
    let named = paint2d_image_keys(&paint.document_sync_json);
    let unnamed: Vec<String> = cache.asset_digests.keys().chain(cache.placeholders.keys()).filter(|key| !rows.contains_key(key.as_str()) && !named.values().any(|held| held == *key)).cloned().collect();
    for key in unnamed {
        host.release_image_key(&key);
        cache.asset_digests.remove(&key);
        cache.placeholders.remove(&key);
    }
    let muted = [theme.muted.r, theme.muted.g, theme.muted.b, theme.muted.a].map(|channel| (channel * 255.0).round() as u8);
    for (_, key) in named.iter().filter(|(site, _)| !site.contains('/')) {
        let row = rows.get(key);
        let unavailable = row.is_none_or(paint2d_asset_unavailable);
        if let Some(placeholder) = cache.placeholders.get_mut(key) {
            placeholder.1 = unavailable;
            continue;
        }
        if host.image_key_identity(key).is_some() {
            continue;
        }
        let extent = |name: &str| row.and_then(|row| row.get(name)).and_then(Value::as_u64).and_then(|extent| u32::try_from(extent).ok()).unwrap_or(512);
        let shown = host.show_placeholder_key(key, extent("width"), extent("height"), muted);
        cache.placeholders.insert(key.clone(), (shown, unavailable));
    }
}

/// ⏳️ How many pictures of an attached paint surface are still missing and whether one of them cannot arrive.
pub fn paint2d_missing_images(host_id: &str) -> Option<(usize, bool)> {
    ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let entry = registry.get_mut(host_id)?;
        let host = entry.raster_host.as_ref()?;
        let placeholders = &mut entry.raster_sync_cache.placeholders;
        placeholders.retain(|key, (shown, _)| host.image_key_identity(key) == *shown);
        (!placeholders.is_empty()).then(|| (placeholders.len(), placeholders.values().any(|(_, unavailable)| *unavailable)))
    })
}

/** 🗺️ The image key every layer and mask of a document names, by the place that names it. */
fn paint2d_image_keys(document: &str) -> std::collections::BTreeMap<String, String> {
    let mut sites = std::collections::BTreeMap::new();
    let mut pending = vec![(String::new(), serde_json::from_str::<Value>(document).unwrap_or_default())];
    while let Some((site, value)) = pending.pop() {
        match value {
            Value::Object(members) => {
                let site = members.get("id").and_then(Value::as_str).map_or(site, str::to_owned);
                for (name, member) in members {
                    if name != "imageKey" {
                        pending.push((format!("{site}/{name}"), member));
                    } else if let Value::String(key) = member {
                        sites.insert(site.clone(), key);
                    }
                }
            }
            Value::Array(items) => pending.extend(items.into_iter().map(|item| (site.clone(), item))),
            _ => {}
        }
    }
    sites
}

/** 🔀️ The places of a document that name another image key than before. */
fn paint2d_renamed_keys(previous: &str, next: &str) -> Vec<(String, String)> {
    let next = paint2d_image_keys(next);
    paint2d_image_keys(previous).into_iter().filter_map(|(site, held)| next.get(&site).filter(|key| **key != held).map(|key| (held, key.clone()))).collect()
}

/** 🪪️ The opaque name of one row's picture; it changes exactly when the visible pixels do. */
fn paint2d_asset_digest(row: &Value) -> String {
    ["digest", "content", "data"].iter().find_map(|name| row.get(*name).and_then(Value::as_str)).map_or_else(|| row.to_string(), str::to_owned)
}

/** 🕳️ Whether a row can never deliver its picture to this renderer. */
fn paint2d_asset_unavailable(row: &Value) -> bool {
    row.get("mime").and_then(Value::as_str) != Some("image/png") || row.get("data").is_none() && row.get("content").is_none() || row.get("lost").and_then(Value::as_bool) == Some(true)
}

/** 🖼️ `Paint2dScene.assets_json`'s `{ key: { digest, mime, width, height, content | data } }` rows by key; empty when there are none. */
""")
replace(PAINT_ATTACH, """/** 🧊️ The raw bytes of one asset row — the wgpu twin of `base64ToBytes(asset.data)` in `syncAll`'s asset loop. */
fn paint2d_asset_bytes(row: &Value) -> Option<Vec<u8>> {
    let data = row.get("data").and_then(Value::as_str)?;
""", """/** 🧊️ The encoded bytes of one row whose `mime` this renderer decodes, from its inline `data` or the content that arrived — the wgpu twin of `base64ToBytes(asset.data)` in `syncAll`'s asset loop. */
fn paint2d_asset_bytes(row: &Value) -> Option<Vec<u8>> {
    if row.get("mime").and_then(Value::as_str) != Some("image/png") {
        return None;
    }
    let held = ["digest", "content"].iter().find_map(|name| row.get(*name).and_then(Value::as_str)).and_then(semio_ui_retained_tree::paint_content::paint_asset_content);
    let data = row.get("data").and_then(Value::as_str).or(held.as_deref().map(String::as_str))?;
""")
before(ENTRY, "                ctx.draw.pop_scissor();\n                if !painted {\n",
       "                paint_paint2d_image_status(ctx, scene, bounds, hosts.chrome_labels.german);\n")
before(ENTRY, "/// 🧾️ Backdrop, message glyphs, button fill, icon and label glyphs.\n", """/// 🩶️ Shows, in the label language, that a paint surface still misses a picture, how far it is and the control that
/// stops or resumes it, and stages all of it for the pointer and the accessibility projection.
fn paint_paint2d_image_status(ctx: &mut FrameworkWidgetContext<'_>, scene: &UiComponentSceneNode, bounds: Rect, german: bool) {
    use semio_renderer_wgpu_scene_state::PaintImageState;
    let surface_key = scene.pane_id.clone().unwrap_or_default();
    let unavailable = semio_renderer_wgpu_engine_attach::engine_surface_attach::paint2d_missing_images(&scene.host_id).is_some_and(|(_, unavailable)| unavailable);
    let loading = semio_renderer_wgpu_scene_state::paint_loading(&scene.surface_id, &surface_key);
    let state = match loading {
        Some(loading) if loading.cancelled => Some(PaintImageState::Cancelled),
        Some(loading) if loading.running => Some(PaintImageState::Loading),
        Some(_) => Some(PaintImageState::Unavailable),
        None => unavailable.then_some(PaintImageState::Unavailable),
    };
    let notice = state.filter(|_| ctx.draw.try_reserve_retained_items(256).is_ok()).map(|state| {
        let theme = ctx.theme;
        let percent = loading.filter(|loading| state != PaintImageState::Unavailable && loading.total > 0).map(|loading| (loading.received * 100 / loading.total).min(100) as u8);
        let status = semio_renderer_wgpu_scene_state::paint_image_status(german, state);
        let message = percent.map_or_else(|| status.to_owned(), |percent| format!("{status} {percent} %"));
        let action = (state != PaintImageState::Unavailable).then(|| semio_renderer_wgpu_scene_state::paint_loading_action(german, state == PaintImageState::Cancelled));
        let size = ctx.atlas.measure_text(&message, theme.font_size_small);
        let label = action.map(|action| ctx.atlas.measure_text(action, theme.font_size_small));
        let pad = theme.padding_standard;
        let height = theme.control_height + pad * 2.0;
        let button_width = label.map_or(0.0, |label| label.0 + pad * 2.0);
        let width = size.0 + pad * 2.0 + label.map_or(0.0, |_| button_width + theme.gap_standard);
        let rect = [bounds.x + pad, bounds.y + bounds.h - height - pad, width, height];
        ctx.draw.push_rounded(rect, theme.background, theme.border_radius);
        semio_ui_wgpu_widget_kit::draw_text(ctx, &message, rect[0] + pad, rect[1] + (height + size.1) * 0.5, theme.font_size_small, theme.text_muted);
        if let Some(percent) = percent {
            ctx.draw.push_rounded([rect[0] + pad, rect[1] + height - pad * 0.5, size.0 * f32::from(percent) / 100.0, pad * 0.25], theme.accent, theme.border_radius);
        }
        let button = action.zip(label).map(|(action, label)| {
            let button = [rect[0] + width - pad - button_width, rect[1] + pad, button_width, theme.control_height];
            ctx.draw.push_rounded(button, theme.button, theme.border_radius);
            semio_ui_wgpu_widget_kit::draw_text(ctx, action, button[0] + pad, button[1] + (button[3] + label.1) * 0.5, theme.font_size_small, theme.text);
            (action, button)
        });
        semio_renderer_wgpu_scene_state::PaintImageNotice { surface_key: surface_key.clone(), message, rect, percent, button }
    });
    semio_renderer_wgpu_scene_state::stage_paint_image_notice(&scene.surface_id, &scene.host_id, notice);
}

""")

after(f"{INTRO}/🦀️.rs", "use map_unavailable_accessibility::append_map_unavailable_accessibility_nodes;\n", """
#[path = "🖼️paint-image-accessibility/🦀️.rs"]
mod paint_image_accessibility;
use paint_image_accessibility::append_paint_image_accessibility_nodes;
""")
after(f"{INTRO}/📤️editor-accessibility-frame-stats-and-exports/🦀️.rs", "                append_map_unavailable_accessibility_nodes(tree, &mut nodes);\n",
      "                append_paint_image_accessibility_nodes(tree, &mut nodes);\n")

RETAINED_DEP = 'semio-ui-retained-tree = { path = "../../../../../../../../../../🔨️modules/🖱️ui/🌳️retained/🌳️tree/📦️packages/🦀️rust" }\n'
before(f"{TG}/🔗️engine-attach/📦️packages/🦀️rust/Cargo.toml", "semio-ui-theme = { path = ", RETAINED_DEP)
before(f"{TG}/🪜️engine-attach-tests-2/📦️packages/🦀️rust/Cargo.toml", "semio-ui-scene-plane = { path = ",
       RETAINED_DEP + 'ui_contract = { path = "../../../../../../../../../../🔨️modules/🖱️ui/🧬️contract/📦️packages/🦀️rust", package = "semio-ui-contract" }\n')

LOCK = {
    "semio-renderer-wgpu-engine-attach": ["semio-ui-retained-tree"],
    "semio-renderer-wgpu-engine-attach-tests-2": ["semio-ui-contract", "semio-ui-retained-tree"],
}

after(f"{LAWS}/🦀️.rs", 'include!("🧹️asset-release-laws/🦀️.rs");\n', '\ninclude!("🚚️image-content-laws/🦀️.rs");\n')

NEW = {}

NEW[f"{TREE}/🍃️nodes/🎨️paint-content/🦀️.rs"] = '''//! 🎨️ The content of each mounted paint surface: pictures named by an opaque digest and kept for every surface of the
//! renderer, lanes the publisher pages, what to ask for next and what to show while something is missing.
//!
//! An assets lane that names `content` is answered with the same rows, each saying whether its picture is `ready` or
//! `lost`; a lane with inline `data` passes unchanged.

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
    visible: HashSet<String>,
    publication: Option<String>,
    revision: u32,
    signature: (Vec<(bool, bool)>, Vec<PaintAsk>, bool),
    asked: HashMap<String, PaintAsk>,
    cancelled: bool,
}

impl Surface {
    fn new(window: &str, surface_key: &str) -> Self {
        Self { store: SceneContentStore::new(window, surface_key), lanes: HashMap::new(), entries: Vec::new(), visible: HashSet::new(), publication: None, revision: 0, signature: Default::default(), asked: HashMap::new(), cancelled: false }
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

/// 📥️ Takes one publication of a paint surface: fills paged lanes with their last whole text, marks every assets row and
/// answers the surface's revision, which changes exactly when there is something else to show or to ask for; 0 for a
/// publication that neither names content nor pages a lane.
pub fn receive_paint_publication(window: &str, surface_key: &str, paged: &[PagedPaintLane], fields: PaintFields<'_>, carrier: Option<&str>) -> u32 {
    let key = (window.to_owned(), surface_key.to_owned());
    if paged.is_empty() && !fields.assets.contains("\\"content\\":") {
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
        let document = serde_json::from_str::<Value>(fields.document).unwrap_or_default();
        for layer in document.get("layers").and_then(Value::as_array).into_iter().flatten() {
            visible_images(layer, &mut visible);
        }
        let mut named = rows
            .iter()
            .filter_map(|(key, row)| {
                let reference = row.get("content")?.as_str()?.to_owned();
                let name = row.get("digest").and_then(Value::as_str).unwrap_or(&reference).to_owned();
                Some((!visible.contains(key), ContentEntry { name, reference }))
            })
            .collect::<Vec<_>>();
        named.sort_by_key(|(hidden, _)| *hidden);
        surface.visible = named.iter().filter(|(hidden, _)| !hidden).flat_map(|(_, entry)| entry.reference.split('+').map(str::to_owned)).collect();
        let entries = named.into_iter().map(|(_, entry)| entry).collect::<Vec<_>>();
        if entries != surface.entries {
            surface.cancelled = false;
            surface.entries = entries;
        }
        surface.store.want(surface.entries.clone());
        CACHE.with(|cache| {
            let cache = cache.borrow();
            for entry in &surface.entries {
                if surface.store.body(&entry.reference).is_none() {
                    if let Some((body, _)) = cache.held.get(&entry.name) {
                        surface.store.hold(&entry.reference, body.clone());
                    }
                }
            }
        });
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
            for (row, (ready, lost)) in rows.values_mut().zip(states) {
                if let Some(row) = row.as_object_mut() {
                    row.insert("ready".into(), ready.into());
                    row.insert("lost".into(), lost.into());
                }
            }
            *fields.assets = Value::Object(rows).to_string();
        }
        surface.revision
    });
    let named = SURFACES.with(|surfaces| surfaces.borrow().values().flat_map(|surface| surface.entries.iter().map(|entry| entry.name.clone())).collect::<HashSet<_>>());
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
'''

NEW[f"{INTRO}/🖼️paint-image-accessibility/🦀️.rs"] = '''//! 🖼️ The accessible status, progress and control of a paint surface that still misses a picture. See [`super`].

use super::*;

fn paint_image_node(key: String, role: &str, depth: usize, label: String, rect: [f32; 4]) -> ui_contract::AccessibilityProjectionNode {
    ui_contract::AccessibilityProjectionNode { node_id: scene_virtual_accessibility_node_id(&key), key, role: role.into(), depth, label: Some(label), rect: Some(rect), live: ui_contract::liveness_name(ui_contract::Liveness::Off).into(), ..Default::default() }
}

fn collect_paint_image_nodes(tree: &semio_ui_retained_tree::tree::UiTree, node: NodeId, depth: usize, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    if nodes.len() + 3 > ui_contract::UI_DOCUMENT_NODES {
        return;
    }
    let Some(retained) = tree.node(node) else { return };
    if let UiNode::ComponentScene(scene) = &retained.spec.0 {
        if scene.component_kind == semio_ui_declaration::ui::SurfaceKind::Paint2d && scene.presence.visible() && !semio_renderer_wgpu_scene_state::scene_host_retiring(&scene.host_id) {
            if let Some(notice) = semio_renderer_wgpu_scene_state::paint_image_notice(&scene.surface_id, &scene.host_id) {
                let depth = depth.saturating_add(1);
                let mut status = paint_image_node(format!("{}.paint.images", scene.host_id), "status", depth, notice.message.clone(), notice.rect);
                status.live = ui_contract::liveness_name(ui_contract::Liveness::Polite).into();
                nodes.push(status);
                if let Some(percent) = notice.percent {
                    let mut progress = paint_image_node(format!("{}.paint.images.progress", scene.host_id), "progressbar", depth, notice.message.clone(), notice.rect);
                    (progress.value_min, progress.value_max, progress.value_now, progress.busy) = (Some(0.0), Some(100.0), Some(f64::from(percent)), true);
                    nodes.push(progress);
                }
                if let Some((action, rect)) = notice.button {
                    let mut button = paint_image_node(format!("{}.paint.images.toggle", scene.host_id), "button", depth, action.to_owned(), rect);
                    (button.focusable, button.tabbable, button.actionable) = (true, true, true);
                    nodes.push(button);
                }
            }
        }
    }
    if depth >= semio_ui_wgpu_hosting::accessibility::UI_ACCESSIBILITY_PROJECTION_DEPTH {
        return;
    }
    for child in tree.children(node) {
        collect_paint_image_nodes(tree, child, depth.saturating_add(1), nodes);
    }
}

pub(super) fn append_paint_image_accessibility_nodes(tree: &semio_ui_retained_tree::tree::UiTree, nodes: &mut Vec<ui_contract::AccessibilityProjectionNode>) {
    if let Some(root) = tree.root {
        collect_paint_image_nodes(tree, root, 0, nodes);
    }
}
'''

CONTENT_LAW = f"{TREE}/🍃️nodes/🧪️tests/🎨️paint-content"
CONTENT_FIXTURE = {
    "status": {
        "en": {"loading": "Loading images…", "cancelled": "Loading cancelled", "unavailable": "Image unavailable", "cancel": "Cancel", "retry": "Retry"},
        "de": {"loading": "Bilder werden geladen …", "cancelled": "Laden abgebrochen", "unavailable": "Bild nicht verfügbar", "cancel": "Abbrechen", "retry": "Erneut laden"},
    },
    "window": "paint-window",
    "surface": "composite",
    "pictures": {"under": "aGlkZGVu", "over": "c2hvd24=", "pushed": "cHVzaGVk"},
    "lane": {"filler": "x", "fillerBytes": 300000, "pages": 3},
}
NEW[f"{CONTENT_LAW}/🧫️fixtures/🔣️.json"] = json.dumps(CONTENT_FIXTURE, ensure_ascii=False, indent=1) + "\n"

NEW[f"{CONTENT_LAW}/🦀️.rs"] = '''use super::*;
use ui_contract::window_resource::WINDOW_RESOURCE_PAGE_BYTES;

fn fixture() -> Value {
    serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap()
}

fn content(fixture: &Value, picture: &str) -> String {
    serde_json::to_string(fixture["pictures"][picture].as_str().unwrap()).unwrap()
}

fn rows(fixture: &Value, pictures: &[&str]) -> String {
    Value::Object(pictures.iter().map(|picture| ((*picture).to_owned(), serde_json::json!({ "digest": picture, "mime": "image/png", "width": 2, "height": 2, "content": window_content_key(&content(fixture, picture)) }))).collect()).to_string()
}

fn layers(hidden: &str, pictures: &[&str]) -> String {
    serde_json::json!({ "layers": pictures.iter().map(|picture| serde_json::json!({ "kind": "pixel", "id": picture, "imageKey": picture, "visible": *picture != hidden })).collect::<Vec<_>>() }).to_string()
}

fn publish(window: &str, surface: &str, document: &str, assets: &str, carrier: Option<&str>) -> (u32, String) {
    let (mut document, mut assets, mut selection) = (document.to_owned(), assets.to_owned(), None);
    let revision = receive_paint_publication(window, surface, &[], PaintFields { document: &mut document, assets: &mut assets, selection: &mut selection }, carrier);
    (revision, assets)
}

fn ask(window: &str, surface: &str) -> Vec<PaintAsk> {
    let asks = paint_content_asks(window, surface);
    for ask in &asks {
        paint_content_asked(window, surface, ask);
    }
    asks
}

fn frame(resource: WindowResource, index: u32, source: &str) -> String {
    let page = WindowResourcePage { resource, index };
    let text = page.text(source).unwrap();
    format!("{} {}\\n{text}", page.key(), text.len())
}

#[test]
fn visible_pictures_come_first_loading_cancels_pushed_pages_count_and_known_digests_are_never_asked_again() {
    let fixture = fixture();
    let (window, surface) = (fixture["window"].as_str().unwrap(), fixture["surface"].as_str().unwrap());
    for (language, german) in [("en", false), ("de", true)] {
        let words = &fixture["status"][language];
        for (name, state) in [("loading", PaintImageState::Loading), ("cancelled", PaintImageState::Cancelled), ("unavailable", PaintImageState::Unavailable)] {
            assert_eq!(words[name].as_str(), Some(paint_image_status(german, state)));
        }
        assert_eq!((words["cancel"].as_str(), words["retry"].as_str()), (Some(paint_loading_action(german, false)), Some(paint_loading_action(german, true))));
    }
    retire_paint_content(window);
    let document = layers("under", &["under", "over"]);
    let assets = rows(&fixture, &["under", "over"]);
    let (first, _) = publish(window, surface, &document, &assets, None);
    let visible = ask(window, surface);
    assert_eq!(visible.len(), 1);
    assert!(visible[0].key.ends_with(&window_content_key(&content(&fixture, "over"))));
    assert_eq!(paint_loading(window, surface).map(|loading| (loading.received, loading.running, loading.cancelled)), Some((0, true, false)));

    assert!(toggle_paint_loading(window, surface));
    assert_eq!(ask(window, surface), vec![PaintAsk { page: 0, ..visible[0].clone() }]);
    let (cancelled, _) = publish(window, surface, &document, &assets, None);
    assert!(cancelled > first && ask(window, surface).is_empty());
    assert!(toggle_paint_loading(window, surface));
    assert_eq!(ask(window, surface), visible);

    let over = WindowResource::parse_request_key(&visible[0].key).unwrap();
    assert!(over.matches_owner(window, &visible[0].owner));
    let (_, marked) = publish(window, surface, &document, &assets, Some(&frame(over, 1, &content(&fixture, "over"))));
    assert!(marked.contains("\\"ready\\":true"));
    assert!(ask(window, surface).iter().any(|ask| ask.page == 1 && ask.key.ends_with(&window_content_key(&content(&fixture, "under")))));

    let pushed = content(&fixture, "pushed");
    let owner = format!("{surface}/{WINDOW_RESOURCE_CONTENT_BODY_KEY}");
    let unasked = frame(WindowResource::new(window, &owner, &pushed).unwrap(), 1, &pushed);
    publish(window, surface, &layers("", &["over", "pushed"]), &rows(&fixture, &["over", "pushed"]), Some(&unasked));
    assert!(ask(window, surface).iter().all(|ask| ask.page == 0), "a pushed picture is not asked for");
    assert_eq!(paint_asset_content("pushed").as_deref().map(String::as_str), fixture["pictures"]["pushed"].as_str());

    publish(window, surface, &layers("", &["pushed"]), &rows(&fixture, &["pushed"]), None);
    publish(window, surface, &layers("", &["over"]), &rows(&fixture, &["over"]), None);
    assert!(ask(window, surface).is_empty(), "undo asks nothing");
    publish(window, "navigator", &layers("", &["over"]), &rows(&fixture, &["over"]), None);
    assert!(ask(window, "navigator").is_empty(), "another surface asks nothing");
    assert_eq!(paint_loading(window, "navigator"), None);
    retire_paint_content(window);
}

#[test]
fn only_unnamed_contents_leave_the_cache_oldest_first() {
    let mut cache = Cache::default();
    for digest in ["oldest", "named", "newest"] {
        cache.keep(digest, Arc::new("12345678".to_owned()));
    }
    let named = HashSet::from(["named".to_owned()]);
    cache.trim(&named, 8);
    let mut held = cache.held.keys().map(String::as_str).collect::<Vec<_>>();
    held.sort_unstable();
    assert_eq!(held, ["named", "newest"]);
    cache.trim(&named, 0);
    assert_eq!(cache.held.keys().map(String::as_str).collect::<Vec<_>>(), ["named"]);
}

#[test]
fn a_paged_document_lane_is_asked_page_by_page_and_replaces_the_previous_text_only_when_whole() {
    let fixture = fixture();
    let (window, surface) = (fixture["window"].as_str().unwrap(), fixture["surface"].as_str().unwrap());
    retire_paint_content(window);
    let filler = fixture["lane"]["filler"].as_str().unwrap().repeat(fixture["lane"]["fillerBytes"].as_u64().unwrap() as usize);
    let text = serde_json::json!({ "layers": [], "pad": filler }).to_string();
    let body_key = ui_scene::PAINT2D_SCENE_LANE_BODY_KEYS[0];
    let resource = WindowResource::new(window, &format!("{surface}/{body_key}/0"), &text).unwrap();
    assert_eq!(u64::from(resource.pages()), fixture["lane"]["pages"].as_u64().unwrap());
    assert_eq!(resource.pages() as usize, text.len().div_ceil(WINDOW_RESOURCE_PAGE_BYTES));
    let hash = window_content_key(&text).split('.').next().unwrap().to_owned();
    let mut index = 1;
    let mut revisions = Vec::new();
    loop {
        let page = WindowResourcePage { resource, index };
        let lane = PagedPaintLane { body_key, hash: hash.clone(), bytes: text.len(), pages: vec![(page.key(), page.text(&text).unwrap().to_owned())] };
        let (mut document, mut assets, mut selection) = (String::new(), "{}".to_owned(), None);
        revisions.push(receive_paint_publication(window, surface, std::slice::from_ref(&lane), PaintFields { document: &mut document, assets: &mut assets, selection: &mut selection }, None));
        let asks = ask(window, surface);
        if index == resource.pages() {
            assert_eq!(document, text);
            assert!(asks.iter().all(|ask| ask.page == 0));
            assert_eq!(paint_loading(window, surface), None);
            break;
        }
        assert!(document.is_empty());
        index += 1;
        assert_eq!(asks, vec![PaintAsk { key: resource.request_key(), owner: format!("{surface}/{body_key}/0"), page: index }]);
    }
    assert!(revisions.windows(2).all(|pair| pair[0] < pair[1]));
    retire_paint_content(window);
}
'''

NEW[f"{CONTENT_LAW}/🟦️.ts"] = '''/** 🧪️ The React lane reader reassembles the same paged text from the same pages, and lodash cuts them. */
import { expect, test } from "bun:test";
import _ from "lodash";
import { parseWindowResourcePage, windowResourceOwner, windowResourceTextDigest, WINDOW_RESOURCE } from "@semio-tech/ui-contract/window-resource";
import { SceneLaneResourceReader } from "../../../../../../../🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/📥️resources/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

test("a paged document lane is whole after its last page", () => {
  const text = JSON.stringify({ layers: [], pad: fixture.lane.filler.repeat(fixture.lane.fillerBytes) });
  const pages = _.chunk([...text], WINDOW_RESOURCE.pageBytes).map((characters) => characters.join(""));
  expect(pages.length).toBe(fixture.lane.pages);
  const bodyKey = "framework.scene.paint2d.documentSync";
  const hash = windowResourceTextDigest([text]);
  const key = `${WINDOW_RESOURCE.prefix}${windowResourceOwner(fixture.window, `${fixture.surface}/${bodyKey}/0`)}.${hash}.${Buffer.byteLength(text)}`;
  const page = (index: number) => parseWindowResourcePage(`${key}.${index}`)!;
  const reader = new SceneLaneResourceReader({ bodyKey, ref: { lane: "documentSync", bytes: text.length, hash }, segments: [{ carrier: {} as never, page: page(1) }] });
  for (const [at, part] of pages.entries()) {
    expect(reader.text).toBeUndefined();
    expect(reader.request?.index).toBe(at + 1);
    expect(reader.accept(page(at + 1), part)).toBe(true);
  }
  expect(reader.text).toBe(text);
});
'''

def step(name, layers, assets, requests, uploads, releases=(), kept=(), placeholders=(), gone=False):
    return {"name": name, "layers": layers, "assets": assets, "requests": requests, "gone": gone, "kept": list(kept), "placeholders": list(placeholders), "uploads": uploads, "releases": list(releases)}


def image(rgba, data):
    return {"width": 2, "height": 2, "rgba": rgba, "data": data}


FIXTURE = {
    "images": {
        "red": image([220, 30, 40, 255], "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAACXBIWXMAAAPoAAAD6AG1e1JrAAAAEUlEQVR4nGO4I6fxH4QZYAwAS9AIhQrLPXUAAAAASUVORK5CYII="),
        "green": image([20, 200, 60, 255], "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAACXBIWXMAAAPoAAAD6AG1e1JrAAAAEUlEQVR4nGMQOWHzH4QZYAwARuQIXUcof8MAAAAASUVORK5CYII="),
        "blue": image([10, 40, 230, 128], "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAACXBIWXMAAAPoAAAD6AG1e1JrAAAAEUlEQVR4nGPg0njWAMIMMAYANTIGYY1E1fkAAAAASUVORK5CYII="),
        "black": image([0, 0, 0, 255], "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEElEQVR4nGNgYGD4D8UQBgAd9AP9yOH2qAAAAABJRU5ErkJggg=="),
        "cyan": image([0, 200, 200, 255], "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEElEQVR4nGNgOHHiPxjDGABWNAo9KqA52QAAAABJRU5ErkJggg=="),
        "white": image([250, 250, 250, 255], "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4nGP49evXfxBmgDEAjUgPtVgjYDkAAAAASUVORK5CYII="),
    },
    "steps": [
        step("open", {"base": "k1", "overlay": "k2"}, {"k1": "red", "k2": "green"}, ["green", "red"], ["k1", "k2"], placeholders=["k1", "k2"]),
        step("paint the base", {"base": "k1", "overlay": "k2"}, {"k1": "blue", "k2": "green"}, ["blue"], ["k1"], kept=["k1", "k2"]),
        step("nothing changed", {"base": "k1", "overlay": "k2"}, {"k1": "blue", "k2": "green"}, [], [], kept=["k1", "k2"]),
        step("duplicate a layer", {"base": "k1", "overlay": "k2", "copy": "k3"}, {"k1": "blue", "k2": "green", "k3": "green"}, [], [], kept=["k1", "k2", "k3"]),
        step("a stroke renames a key", {"base": "k1", "overlay": "k4", "copy": "k3"}, {"k1": "blue", "k4": "black", "k3": "green"}, ["black"], ["k4"], releases=["k2"], kept=["k1", "k3", "k4"]),
        step("a gone answer is asked again", {"base": "k1", "overlay": "k4", "copy": "k3"}, {"k1": "white", "k4": "black", "k3": "green"}, ["white"], ["k1"], kept=["k1", "k3", "k4"], gone=True),
        step("delete two layers", {"base": "k1"}, {"k1": "white"}, [], [], releases=["k3", "k4"], kept=["k1"]),
        step("a new layer arrives later", {"base": "k1", "overlay": "k5"}, {"k1": "white", "k5": "cyan"}, ["cyan"], ["k5"], kept=["k1"], placeholders=["k5"]),
        step("an entry without content", {"base": "k1", "copy": "k6"}, {"k1": "white", "k6": None}, [], [], releases=["k5"], kept=["k1"], placeholders=["k6"]),
        step("undo asks for nothing", {"base": "k1"}, {"k1": "blue"}, [], ["k1"], releases=["k6"], kept=["k1"]),
    ],
}
NEW[f"{LAW}/🧫️fixtures/🔣️.json"] = json.dumps(FIXTURE, ensure_ascii=False, indent=1) + "\n"

NEW[f"{LAW}/🦀️.rs"] = '''/// 🚚️ Content laws of the attached raster host: only missing pictures are requested, a loading key keeps its previous one or
/// shows a flat one, an unchanged digest is never uploaded or asked again, a `gone` answer is asked again and only unnamed keys are released.

#[test]
fn paint2d_content_requests_only_missing_pictures_and_never_empties_a_layer() {
    use semio_renderer_wgpu_engine_attach::engine_surface_attach::paint2d_missing_images;
    use semio_ui_retained_tree::paint_content::{paint_content_asked, paint_content_asks, receive_paint_publication, retire_paint_content, PaintAsk, PaintFields};
    use ui_contract::window_resource::{window_content_key, WindowResource, WindowResourcePage};
    let _serialized = engine_surface_law_guard();
    let (surface_id, pane) = ("paint2d-image-content", "composite");
    drop_engine_surface(surface_id);
    retire_paint_content(surface_id);
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    let content = |image: &str| serde_json::to_string(fixture["images"][image]["data"].as_str().unwrap()).unwrap();
    let names = |value: &Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect::<Vec<_>>();
    let mut scene = paint2d_scene(surface_id, "brush", &[]);
    scene.pane_id = Some(pane.into());
    let publish = |scene: &mut UiComponentSceneNode, assets: &str, carrier: Option<&str>| {
        let paint = scene.paint_2d.as_mut().unwrap();
        paint.assets_json = assets.to_owned();
        receive_paint_publication(surface_id, pane, &[], PaintFields { document: &mut paint.document_sync_json, assets: &mut paint.assets_json, selection: &mut paint.pixel_selection_json }, carrier);
        assert!(sync_engine_scene(scene, "law-window", Rect { x: 0.0, y: 0.0, w: 640.0, h: 480.0 }, &Theme::default()));
    };
    let ask = || {
        let asks = paint_content_asks(surface_id, pane);
        for ask in &asks {
            paint_content_asked(surface_id, pane, ask);
        }
        asks.into_iter().filter(|ask| ask.page > 0).collect::<Vec<PaintAsk>>()
    };
    let requested = |asks: &[PaintAsk]| {
        let mut held = asks.iter().map(|ask| fixture["images"].as_object().unwrap().keys().find(|image| ask.key.ends_with(&window_content_key(&content(image)))).unwrap().clone()).collect::<Vec<_>>();
        held.sort();
        held
    };
    for step in fixture["steps"].as_array().unwrap() {
        let name = step["name"].as_str().unwrap();
        let layers = step["layers"].as_object().unwrap().iter().map(|(id, key)| json!({ "kind": "pixel", "id": id, "imageKey": key, "visible": true, "opacity": 1.0, "blendMode": "normal", "transform": {"x":0.0,"y":0.0,"a":1.0,"b":0.0,"c":0.0,"d":1.0}, "mask": null, "width": 2, "height": 2 })).collect::<Vec<_>>();
        scene.paint_2d.as_mut().unwrap().document_sync_json = json!({ "schema": "raster.document", "layers": layers }).to_string();
        let assets = Value::Object(
            step["assets"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(key, image)| {
                    let row = image.as_str().map_or_else(|| json!({ "mime": "image/png", "width": 2, "height": 2 }), |image| json!({ "digest": image, "mime": "image/png", "width": 2, "height": 2, "content": window_content_key(&content(image)) }));
                    (key.clone(), row)
                })
                .collect(),
        )
        .to_string();
        let before = with_raster_host_mut(surface_id, |host| host.upload_generation()).unwrap_or(0);
        publish(&mut scene, &assets, None);
        with_raster_host_mut(surface_id, |host| {
            for key in names(&step["kept"]) {
                assert!(host.image_key_identity(&key).is_some(), "{name}: {key} keeps a picture");
            }
        });
        assert_eq!(paint2d_missing_images(&scene.host_id).map_or(0, |(count, _)| count), names(&step["placeholders"]).len(), "{name}: flat pictures");
        let asks = ask();
        assert_eq!(requested(&asks), names(&step["requests"]), "{name}: requests");
        if step["gone"].as_bool().unwrap() {
            let gone = asks.iter().map(|ask| format!("{} gone\\n", ask.key)).collect::<String>();
            publish(&mut scene, &assets, Some(&gone));
            assert!(ask().is_empty(), "{name}: released");
            publish(&mut scene, &assets, None);
            assert_eq!(requested(&ask()), names(&step["requests"]), "{name}: asked again");
        }
        if !asks.is_empty() {
            let carrier = asks
                .iter()
                .map(|ask| {
                    let source = content(&requested(std::slice::from_ref(ask))[0]);
                    let page = WindowResourcePage { resource: WindowResource::parse_request_key(&ask.key).unwrap(), index: ask.page };
                    let text = page.text(&source).unwrap();
                    format!("{} {}\\n{text}", page.key(), text.len())
                })
                .collect::<String>();
            publish(&mut scene, &assets, Some(&carrier));
            ask();
        }
        with_raster_host_mut(surface_id, |host| {
            assert_eq!(host.upload_generation() - before, names(&step["uploads"]).len() as u64, "{name}: uploads");
            for key in names(&step["uploads"]) {
                assert!(!host.holds_image_key(&key), "{name}: {key} is queued");
            }
            while host.uploads_pending() {
                host.advance_uploads(65536).unwrap();
            }
            for key in step["layers"].as_object().unwrap().values() {
                assert!(host.image_key_identity(key.as_str().unwrap()).is_some(), "{name}: {key} is never empty");
            }
            for key in names(&step["releases"]) {
                assert!(host.image_key_identity(&key).is_none(), "{name}: {key} is released");
            }
        })
        .expect("the raster host is attached");
        let unavailable = step["assets"].as_object().unwrap().values().filter(|image| image.is_null()).count();
        assert_eq!(paint2d_missing_images(&scene.host_id), (unavailable > 0).then_some((unavailable, true)), "{name}: still missing");
    }
    retire_paint_content(surface_id);
    drop_engine_surface(surface_id);
}
'''

NEW[f"{LAW}/🟦️.ts"] = '''/** 🧪️ The React content store asks for the same pictures the fixture names, lodash derives each step's uploads, releases and
 * missing pictures from its rows, and Sharp decodes every recorded PNG to its colour. */
import { expect, test } from "bun:test";
import _ from "lodash";
import sharp from "sharp";
import { windowResourceTextDigest } from "@semio-tech/ui-contract/window-resource";
import { SceneContentStore } from "../../../../🗣️Interpreter/🚚️surface-scene-lanes/🧊️content/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

type ImageName = keyof typeof fixture.images;

const content = (image: ImageName) => JSON.stringify(fixture.images[image].data);
const reference = (image: ImageName) => `${windowResourceTextDigest([content(image)])}.${Buffer.byteLength(content(image))}`;
const imageOf = (key: string) => (Object.keys(fixture.images) as ImageName[]).find((image) => key.endsWith(reference(image)))!;

test("a surface asks only for missing pictures and keeps or replaces each one", () => {
  const store = new SceneContentStore("paint2d-image-content", "composite");
  const ledger: Record<string, string> = {};
  let layers: Record<string, string> = {};
  const known: string[] = [];
  let flat: string[] = [];
  for (const step of fixture.steps) {
    const assets = step.assets as Record<string, ImageName | null>;
    const next = step.layers as Record<string, string>;
    const named = _.values(next);
    const references = _.uniq(_.compact(_.values(assets)).map(reference));
    store.want(references, step);
    store.retain(known);
    for (const [id, key] of _.toPairs(layers)) {
      const renamed = next[id];
      if (renamed && renamed !== key && !(renamed in ledger) && key in ledger) ledger[renamed] = ledger[key]!;
    }
    for (const [key, image] of _.toPairs(assets)) if (image && _.includes(_.values(ledger), image)) ledger[key] = image;
    const releases = _.union(_.keys(ledger), flat).filter((key) => !(key in assets) && !named.includes(key));
    for (const key of releases) delete ledger[key];
    expect(_.sortBy(releases), step.name).toEqual(step.releases);
    flat = named.filter((key) => !(key in ledger));
    expect(_.sortBy(flat), step.name).toEqual(step.placeholders);
    const asks = () => store.batch().map((request) => imageOf(request.key));
    expect(_.sortBy(asks()), step.name).toEqual(step.requests);
    if (step.gone) {
      store.accept(store.batch().map((request) => `${request.key} gone\\n`).join(""));
      expect(asks(), step.name).toEqual([]);
      store.want(references, {});
      expect(_.sortBy(asks()), step.name).toEqual(step.requests);
    }
    store.accept(store.batch().map((request) => `${request.key}.${request.page} ${Buffer.byteLength(content(imageOf(request.key)))}\\n${content(imageOf(request.key))}`).join(""));
    expect(store.holds(references), step.name).toBe(true);
    known.push(...references);
    const uploads = _.keys(_.pickBy(assets, (image, key) => image !== null && ledger[key] !== image));
    for (const key of uploads) ledger[key] = assets[key]!;
    expect(_.sortBy(uploads), step.name).toEqual(step.uploads);
    layers = next;
  }
});

test("every recorded PNG decodes to its colour", async () => {
  for (const { width, height, rgba, data } of Object.values(fixture.images)) {
    const pixels = await sharp(Buffer.from(data, "base64")).ensureAlpha().raw().toBuffer();
    expect([...pixels]).toEqual(_.flatten(_.times(width * height, () => rgba)));
  }
});
'''


def lock_text(source, failures, applied):
    for package, names in LOCK.items():
        head = f'[[package]]\nname = "{package}"\n'
        if source.count(head) != 1:
            failures.append(f"Cargo.lock: package {package} occurs {source.count(head)} times")
            continue
        start = source.index(head)
        end = source.find("\n[[package]]", start + len(head))
        block = source[start:end if end >= 0 else len(source)]
        opening = "dependencies = [\n"
        if opening not in block:
            failures.append(f"Cargo.lock: {package} lists no dependencies")
            continue
        first = block.index(opening) + len(opening)
        last = block.index("]\n", first) if "]\n" in block[first:] else len(block)
        lines = block[first:last].splitlines(keepends=True)
        for name in names:
            line = f' "{name}",\n'
            if line in lines:
                applied.append(f"Cargo.lock: {package} already lists {name}")
                continue
            at = next((index for index, held in enumerate(lines) if held.strip().strip(',"').split(" ")[0] > name), len(lines))
            lines.insert(at, line)
        source = source[:start] + block[:first] + "".join(lines) + block[last:] + source[start + len(block):]
    return source


def main():
    failures, applied, texts = [], [], {}
    for path, old, new in EDITS:
        target = ROOT / path
        if not target.is_file():
            failures.append(f"missing file: {path}")
            continue
        if path not in texts:
            texts[path] = target.read_bytes().decode("utf-8")
        if new in texts[path]:
            applied.append(f"already applied: {path}: {old.strip().splitlines()[0][:90]}")
        elif texts[path].count(old) != 1:
            failures.append(f"anchor occurs {texts[path].count(old)} times: {path}: {old.strip().splitlines()[0][:110]}")
        else:
            texts[path] = texts[path].replace(old, new, 1)
    for path in NEW:
        if (ROOT / path).exists():
            applied.append(f"already exists: {path}")
        if len(path) > 256:
            failures.append(f"path longer than 256 characters: {path}")
    texts["Cargo.lock"] = lock_text((ROOT / "Cargo.lock").read_bytes().decode("utf-8"), failures, applied)
    for line in applied + failures:
        print(line)
    if applied:
        print(f"refused: {len(applied)} parts are already applied")
        return 2
    if failures:
        print(f"refused: {len(failures)} problems")
        return 1
    theirs = sorted({path for path, _, _ in EDITS if path.startswith(SURFACE) or "/🖌️paint2d/" in path})
    print(f"{len(EDITS)} anchored edits in {len(texts) - 1} files, {len(NEW)} new files, {sum(map(len, LOCK.values()))} lock entries")
    for path in theirs:
        print(f"in a file of the other session: {path}: {sum(1 for held, _, _ in EDITS if held == path)} anchor(s)")
    if CHECK:
        print("check only: nothing written")
        return 0
    for path, text in list(texts.items()) + list(NEW.items()):
        target = ROOT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(text.encode("utf-8"))
    print("applied")
    return 0


sys.exit(main())
