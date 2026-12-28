//! 🖌️ Paint, editor and composite: the paint2d and text editor scene sync, the engine scene sync and paint staging, the raster composite progress and the engine raster key. See [`super`].

use super::*;

//#region 🧩️EngineSurfaceAttach
/** 🎨️ The canvas-theme document both `RasterHost::set_canvas_theme_from_json` and
 * `EditorHost::set_canvas_theme_from_json` read — the wgpu twin of `syncSessionCanvasTheme`
 * (`@semio-tech/ui-styling`), which reads the same CSS custom properties React's hosts do.
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `syncSessionCanvasTheme(session)` */
fn engine_canvas_theme_json(theme: &Theme) -> String {
    let rgba8 = |color: Rgba| json!([(color.r * 255.0).round() as u16, (color.g * 255.0).round() as u16, (color.b * 255.0).round() as u16, (color.a * 255.0).round() as u16]);
    json!({
        "rasterClear": rgba8(theme.canvas_clear),
        "gridMinorStroke": rgba8(theme.separator),
        "labelFill": rgba8(theme.text),
        "labelFillHovered": rgba8(theme.text_element),
        "labelHalo": rgba8(theme.panel),
        "nodeFillHovered": rgba8(theme.text_element),
        "nodeFillSelected": rgba8(theme.accent),
    })
    .to_string()
}

/** 🖌️ Feeds one `Paint2dScene` into a live [`RasterHost`], field by field, applying only what
 * changed — the wgpu twin of `Paint2dCanvasSurface`'s `syncAll` effect: document, then assets, then
 * utility/brush, then interaction, then the camera (fitted for the navigator view mode, taken from
 * the scene when authored).
 *
 * @see `🧱️elements/🖌️Paint2dHost/🟦️.tsx` — `syncAll` */
fn sync_raster_engine(host: &mut RasterHost, cache: &mut RasterSyncCache, paint: &semio_ui_declaration::ui::Paint2dScene, theme: &Theme, width: u32, height: u32) -> bool {
    let mut changed = false;
    let size_key = format!("{width}x{height}");
    if cache.size_key.as_deref() != Some(size_key.as_str()) {
        host.set_size(width, height, 1.0);
        cache.size_key = Some(size_key);
        changed = true;
    }
    let theme_json = engine_canvas_theme_json(theme);
    if cache.theme_json.as_deref() != Some(theme_json.as_str()) {
        let _ = host.set_canvas_theme_from_json(&theme_json);
        cache.theme_json = Some(theme_json);
        changed = true;
    }
    let document_changed = cache.document_sync_json.as_deref() != Some(paint.document_sync_json.as_str());
    if !paint.assets_json.is_empty() && (document_changed || cache.assets_json.as_deref() != Some(paint.assets_json.as_str())) {
        let names: Vec<(String, String)> = paint2d_asset_rows(&paint.assets_json).iter().map(|(key, row)| (key.clone(), paint2d_asset_digest(row))).collect();
        host.name_pictures(names.iter().map(|(key, name)| (key.as_str(), name.as_str())));
    }
    if document_changed {
        let renamed = paint2d_renamed_keys(cache.document_sync_json.as_deref().unwrap_or_default(), &paint.document_sync_json);
        let _ = host.sync_document_json(&paint.document_sync_json);
        for (previous, next) in renamed {
            paint2d_carry_picture(host, cache, &previous, next);
        }
        cache.document_sync_json = Some(paint.document_sync_json.clone());
        changed = true;
    }
    if !paint.assets_json.is_empty() && (document_changed || cache.assets_json.as_deref() != Some(paint.assets_json.as_str())) {
        sync_raster_images(host, cache, paint);
        cache.assets_json = Some(paint.assets_json.clone());
        changed = true;
    }
    changed |= show_due_placeholders(host, cache, theme, semio_renderer_wgpu_host_base::app_now_ms());
    if cache.active_utility.as_deref() != Some(paint.active_utility.as_str()) {
        host.set_active_utility(&paint.active_utility);
        cache.active_utility = Some(paint.active_utility.clone());
        changed = true;
    }
    if let Ok(color) = u32::from_str_radix(paint.brush_color.trim_start_matches('#'), 16) {
        let brush = (paint.brush_size, paint.brush_opacity, color, paint.brush_hardness);
        if cache.brush != Some(brush) {
            host.set_brush_size(paint.brush_size as f32);
            host.set_brush_opacity(paint.brush_opacity as f32);
            host.set_brush_color([(color >> 16) as u8, (color >> 8) as u8, color as u8, 255]);
            host.set_brush_hardness(paint.brush_hardness as f32);
            cache.brush = Some(brush);
            changed = true;
        }
    }
    if let Some(target)=match paint.paint_target.as_str(){"pixels"=>Some(PaintTarget::Pixels),"mask"=>Some(PaintTarget::Mask),_=>None}{
        if cache.paint_target!=Some(target){host.set_paint_target(target);cache.paint_target=Some(target);changed=true;}
    }
    host.set_eyedropper(paint.editing_options.paint_tools.eyedropper_sample_all,paint.editing_options.paint_tools.eyedropper_sample_size);
    if let Ok(value)=u8::try_from(paint.mask_value){if cache.mask_value!=Some(value){host.set_mask_value(value);cache.mask_value=Some(value);changed=true;}}
    if cache.selection_json.as_deref() != Some(paint.selection_json.as_str()) || cache.hovered_id.as_deref() != paint.hovered_id.as_deref() {
        let selected: Vec<String> = serde_json::from_str(&paint.selection_json).unwrap_or_default();
        host.sync_interaction(&selected, paint.hovered_id.as_deref());
        cache.selection_json = Some(paint.selection_json.clone());
        cache.hovered_id = paint.hovered_id.clone();
        changed = true;
    }
    changed |= host.set_pixel_selection(paint.pixel_selection_json.as_deref());
    let tools = &paint.editing_options.paint_tools;
    let stops: Vec<(u32, [u8; 4])> = tools.gradient_stops.iter().filter_map(|stop| u32::from_str_radix(stop.color.trim_start_matches('#'), 16).ok().map(|rgba| (stop.at, rgba.to_be_bytes()))).collect();
    changed |= host.set_paint_tool_options(tools.gradient_shape == "radial", tools.gradient_dither, &stops, &tools.tonal_range);
    changed |= host.set_shape_kind(&tools.shape_kind);
    changed |= host.set_shape_sides(tools.shape_sides);
    let aids = &paint.editing_options.view_aids;
    let chrome = paint.view_mode != "navigator" && paint.view_mode != "viewer";
    changed |= host.set_view_aids(semio_framework_surface::paint::RasterViewAids { rulers: chrome && aids.rulers, grid: chrome && aids.grid, grid_spacing: aids.grid_spacing, guides: chrome && aids.guides, snapping: aids.snapping });
    changed |= host.set_auto_select(aids.auto_select);
    let navigator = paint.view_mode == "navigator";
    if cache.view_mode.as_deref() != Some(paint.view_mode.as_str()) {
        host.set_show_selection_chrome(paint.view_mode != "navigator" && paint.view_mode != "viewer");
        cache.view_mode = Some(paint.view_mode.clone());
        changed = true;
    }
    let camera_json = if navigator && paint.camera_json.is_empty() { host.navigator_fit_camera_json(f64::from(width), f64::from(height)) } else { paint.camera_json.clone() };
    if cache.camera_json.as_deref() != Some(camera_json.as_str()) {
        if let Some((x, y, zoom)) = engine_camera_from_json(&camera_json) {
            host.set_camera(x, y, zoom);
        }
        cache.camera_json = Some(camera_json);
        changed = true;
    }
    changed
}

/** 🔀️ Lets `next`, the key a place names now, show what `previous` showed or is still decoding, until its own picture
 * arrives. A flat picture stays flat, and a wait that already runs keeps running. */
fn paint2d_carry_picture(host: &mut RasterHost, cache: &mut RasterSyncCache, previous: &str, next: String) {
    if cache.asset_digests.contains_key(&next) {
        return;
    }
    if let Some(waiting) = cache.awaited.get(previous).copied() {
        cache.awaited.insert(next.clone(), waiting);
    }
    let digest = cache.asset_digests.get(previous).cloned();
    let flat = cache.placeholders.get(previous).copied();
    if (digest.is_none() && flat.is_none()) || !host.share_image_key(previous, &next) {
        return;
    }
    if let Some((_, unavailable)) = flat {
        cache.placeholders.insert(next.clone(), (host.image_key_identity(&next), unavailable));
    }
    if let Some(digest) = digest {
        cache.asset_digests.insert(next, digest);
    }
}

/** 🖼️ Uploads every picture the host lacks, releases the keys that no row and no layer names and notes which pictures the
 * surface waits for. The first picture of a layer or mask that had none is not waited for: nothing is missing until it
 * arrives, so it stays transparent.
 *
 * @see `🧱️elements/🖌️Paint2dHost/🖼️images/🟦️.ts` — `Paint2dImageLedger` */
fn sync_raster_images(host: &mut RasterHost, cache: &mut RasterSyncCache, paint: &semio_ui_declaration::ui::Paint2dScene) {
    let rows = paint2d_asset_rows(&paint.assets_json);
    for (key, row) in &rows {
        let digest = paint2d_asset_digest(row);
        if cache.asset_digests.get(key) == Some(&digest) {
            continue;
        }
        let source = cache.asset_digests.iter().find(|(_, held)| **held == digest).map(|(source, _)| source.clone());
        let taken = source.is_some_and(|source| host.share_image_key(&source, key)) || paint2d_asset_bytes(row).is_some_and(|bytes| host.begin_upload_named_image_key(key, &digest, &bytes).is_ok());
        if taken {
            cache.asset_digests.insert(key.clone(), digest);
        } else if let Some(previous) = row.get("previous").and_then(Value::as_str).filter(|previous| cache.asset_digests.get(key).map(String::as_str) != Some(*previous)) {
            if paint2d_content_bytes(row, previous).is_some_and(|bytes| host.begin_upload_named_image_key(key, previous, &bytes).is_ok()) {
                cache.asset_digests.insert(key.clone(), previous.to_owned());
            }
        }
    }
    let slots = paint2d_image_slots(&paint.document_sync_json);
    let unnamed: Vec<String> = cache.asset_digests.keys().chain(cache.placeholders.keys()).filter(|key| !rows.contains_key(key.as_str()) && !slots.values().any(|held| held == *key)).cloned().collect();
    for key in unnamed {
        host.release_image_key(&key);
        cache.asset_digests.remove(&key);
        cache.placeholders.remove(&key);
    }
    cache.unpainted = slots.iter().filter(|(slot, key)| !key.is_empty() && cache.slots.get(*slot).is_some_and(String::is_empty) && host.image_key_identity(key).is_none()).map(|(_, key)| key.clone()).collect();
    let now = semio_renderer_wgpu_host_base::app_now_ms();
    let mut awaited = std::collections::BTreeMap::new();
    for (_, key) in slots.iter().filter(|(slot, key)| slot.starts_with("pixels:") && !key.is_empty()) {
        let row = rows.get(key);
        let unavailable = row.is_none_or(paint2d_asset_unavailable);
        if let Some(placeholder) = cache.placeholders.get_mut(key) {
            placeholder.1 = unavailable;
            continue;
        }
        if cache.unpainted.contains(key) || host.image_key_identity(key).is_some() {
            continue;
        }
        let extent = |name: &str| row.and_then(|row| row.get(name)).and_then(Value::as_u64).and_then(|extent| u32::try_from(extent).ok()).unwrap_or(512);
        let due = cache.awaited.get(key).map_or(now + PAINT2D_PLACEHOLDER_DELAY_MS, |waiting| waiting.3);
        awaited.insert(key.clone(), (extent("width"), extent("height"), unavailable, due));
    }
    cache.awaited = awaited;
    cache.slots = slots
        .into_iter()
        .map(|(slot, key)| {
            let shown = key.is_empty() || host.image_key_identity(&key).is_some();
            let kept = if shown { key } else { cache.slots.get(&slot).cloned().unwrap_or(key) };
            (slot, kept)
        })
        .collect();
}

/** 🩶️ Gives a flat picture to every key whose own has been awaited for [`PAINT2D_PLACEHOLDER_DELAY_MS`]; `true` when one
 * was given. */
fn show_due_placeholders(host: &mut RasterHost, cache: &mut RasterSyncCache, theme: &Theme, now: f64) -> bool {
    let due: Vec<String> = cache.awaited.iter().filter(|(key, waiting)| waiting.3 <= now || host.image_key_identity(key).is_some()).map(|(key, _)| key.clone()).collect();
    let muted = [theme.muted.r, theme.muted.g, theme.muted.b, theme.muted.a].map(|channel| (channel * 255.0).round() as u8);
    let mut given = false;
    for key in due {
        let Some((width, height, unavailable, _)) = cache.awaited.remove(&key) else { continue };
        if host.image_key_identity(&key).is_some() {
            continue;
        }
        let shown = host.show_placeholder_key(&key, width, height, muted);
        cache.placeholders.insert(key, (shown, unavailable));
        given = true;
    }
    given
}

/// ⏱️ How long a picture may take before its layer gets a flat one, so that a fast load never flickers.
pub const PAINT2D_PLACEHOLDER_DELAY_MS: f64 = 300.0;

thread_local! {
    static PLACEHOLDER_DEADLINES: std::cell::RefCell<std::collections::HashMap<String, f64>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// ⏰️ When the next flat picture of an attached paint surface is due, so an idle renderer wakes for it; a deadline that
/// passed is answered once.
pub fn paint2d_placeholder_deadline_ms() -> Option<f64> {
    let now = semio_renderer_wgpu_host_base::app_now_ms();
    PLACEHOLDER_DEADLINES.with(|cell| {
        let mut deadlines = cell.borrow_mut();
        let next = deadlines.values().copied().reduce(f64::min);
        deadlines.retain(|_, due| *due > now);
        next
    })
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

/** 🗺️ The image key every layer and mask of a document paints from, by the place that names it; a pixel layer or a mask
 * without an image is listed with an empty key. */
fn paint2d_image_slots(document: &str) -> std::collections::BTreeMap<String, String> {
    let document = serde_json::from_str::<Value>(document).unwrap_or_default();
    let mut slots = std::collections::BTreeMap::new();
    let mut pending: Vec<&Value> = document.get("layers").and_then(Value::as_array).into_iter().flatten().collect();
    while let Some(layer) = pending.pop() {
        let id = layer.get("id").and_then(Value::as_str).unwrap_or_default();
        let key = layer.get("imageKey").and_then(Value::as_str);
        if key.is_some() || layer.get("kind").and_then(Value::as_str) == Some("pixel") {
            slots.insert(format!("pixels:{id}"), key.unwrap_or_default().to_owned());
        }
        let mask = layer.get("mask").and_then(|mask| mask.get("imageKey")).and_then(Value::as_str);
        slots.insert(format!("mask:{id}"), mask.unwrap_or_default().to_owned());
        pending.extend(layer.get("children").and_then(Value::as_array).into_iter().flatten());
    }
    slots
}

/** 🔀️ The places of a document that name another image key than before. */
fn paint2d_renamed_keys(previous: &str, next: &str) -> Vec<(String, String)> {
    let next = paint2d_image_slots(next);
    paint2d_image_slots(previous).into_iter().filter_map(|(slot, held)| next.get(&slot).filter(|key| !held.is_empty() && !key.is_empty() && **key != held).map(|key| (held, key.clone()))).collect()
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
fn paint2d_asset_rows(assets_json: &str) -> serde_json::Map<String, Value> {
    match serde_json::from_str::<Value>(assets_json) {
        Ok(Value::Object(rows)) => rows,
        _ => serde_json::Map::new(),
    }
}

/** 🧊️ The encoded bytes of one row whose `mime` this renderer decodes, from its inline `data` or the content that arrived — the wgpu twin of `base64ToBytes(asset.data)` in `syncAll`'s asset loop. */
fn paint2d_asset_bytes(row: &Value) -> Option<Vec<u8>> {
    if row.get("mime").and_then(Value::as_str) != Some("image/png") {
        return None;
    }
    let held = ["digest", "content"].iter().find_map(|name| row.get(*name).and_then(Value::as_str)).and_then(semio_ui_retained_tree::paint_content::paint_asset_content);
    paint2d_png_bytes(row.get("data").and_then(Value::as_str).or(held.as_deref().map(String::as_str))?)
}

/** 🕰️ The encoded bytes of the arrived content `digest` that a row shows while its newest content is still coming. */
fn paint2d_content_bytes(row: &Value, digest: &str) -> Option<Vec<u8>> {
    if row.get("mime").and_then(Value::as_str) != Some("image/png") {
        return None;
    }
    paint2d_png_bytes(&semio_ui_retained_tree::paint_content::paint_asset_content(digest)?)
}

/** 🔓️ The PNG bytes of a base64 text, with or without its data URL head. */
fn paint2d_png_bytes(data: &str) -> Option<Vec<u8>> {
    let payload = data.rsplit_once("base64,").map_or(data, |(_, tail)| tail);
    semio_framework_io_base64::base64_standard_decode(payload).ok()
}

/// 🖌️ Attaches — and re-feeds — the `RasterHost` behind one `SurfaceKind::Paint2d` scene.
pub fn sync_paint2d_scene(scene: &UiComponentSceneNode, bounds: Rect, theme: &Theme) -> bool {
    let Some(paint) = scene.paint_2d.as_ref() else {
        return false;
    };
    let width = bounds.w.max(1.0) as u32;
    let height = bounds.h.max(1.0) as u32;
    let Some(_snapshot) = ensure_engine_surface(&scene.host_id, &scene.surface_id, width, height) else { return false };
    ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let Some(entry) = registry.get_mut(&scene.host_id) else {
            return false;
        };
        let created = entry.raster_host.is_none();
        if created {
            entry.raster_host = Some(RasterHost::new());
        }
        let Some(host) = entry.raster_host.as_mut() else {
            return false;
        };
        if sync_raster_engine(host, &mut entry.raster_sync_cache, paint, theme, width, height) || created {
            entry.scene_revision = entry.scene_revision.wrapping_add(1);
        }
        let due = entry.raster_sync_cache.awaited.values().map(|waiting| waiting.3).reduce(f64::min);
        PLACEHOLDER_DEADLINES.with(|cell| match due {
            Some(due) => {
                cell.borrow_mut().insert(scene.host_id.clone(), due);
            }
            None => {
                cell.borrow_mut().remove(&scene.host_id);
            }
        });
        true
    })
}

/** ✍️ Attaches — and re-feeds — the `EditorHost` behind one `SurfaceKind::TextEditor` scene. The
 * host is the SAME one `text_editor_pointer_button_into`/`text_editor_apply_key_into` mutate, so a
 * keystroke and the glyphs it produces are one object, not a render copy of a model. */
pub fn sync_text_editor_scene(scene: &UiComponentSceneNode, bounds: Rect, theme: &Theme) -> bool {
    let Some(editor) = scene.text_editor.as_ref() else {
        return false;
    };
    let width = bounds.w.max(1.0) as u32;
    let height = bounds.h.max(1.0) as u32;
    let Some(_snapshot) = ensure_engine_surface(&scene.host_id, &scene.surface_id, width, height) else { return false };
    let Ok(scene_json) = serde_json::to_string(editor) else {
        return false;
    };
    ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let Some(entry) = registry.get_mut(&scene.host_id) else {
            return false;
        };
        let created = entry.editor.is_none();
        if created {
            entry.editor = Some(EditorHost::new());
        }
        let Some(host) = entry.editor.as_mut() else {
            return false;
        };
        let mut changed = created;
        let size_key = format!("{width}x{height}");
        if entry.editor_sync_cache.size_key.as_deref() != Some(size_key.as_str()) {
            host.set_size(width, height, 1.0);
            entry.editor_sync_cache.size_key = Some(size_key);
            changed = true;
        }
        let theme_json = engine_canvas_theme_json(theme);
        if entry.editor_sync_cache.theme_json.as_deref() != Some(theme_json.as_str()) {
            let _ = host.set_canvas_theme_from_json(&theme_json);
            entry.editor_sync_cache.theme_json = Some(theme_json);
            changed = true;
        }
        if entry.editor_sync_cache.scene_json.as_deref() != Some(scene_json.as_str()) {
            let explicit = text_editor_explicit_draft_settings(scene).is_some();
            let external = if explicit && entry.editor_delivery.explicit_dirty {
                if editor.buffer == host.text() {
                    entry.editor_delivery.explicit_dirty = false;
                    entry.editor_delivery.explicit_base = Some(editor.buffer.clone());
                    entry.editor_delivery.explicit_changes = Vec::new();
                    entry.editor_delivery.explicit_conflict = false;
                    entry.editor_delivery.explicit_past.clear();
                    entry.editor_delivery.explicit_future.clear();
                    entry.editor_delivery.explicit_snapshot = Some(editor.buffer.clone());
                    entry.editor_delivery.explicit_publication = None;
                    entry.editor_delivery.explicit_active = None;
                    entry.editor_delivery.explicit_error = None;
                    true
                } else {
                    if entry.editor_delivery.explicit_base.as_deref() != Some(editor.buffer.as_str()) {
                        entry.editor_delivery.explicit_conflict = true;
                    }
                    false
                }
            } else if explicit {
                entry.editor_delivery.explicit_base = Some(editor.buffer.clone());
                entry.editor_delivery.explicit_changes = Vec::new();
                entry.editor_delivery.explicit_conflict = false;
                entry.editor_delivery.explicit_snapshot = Some(editor.buffer.clone());
                entry.editor_delivery.explicit_error = None;
                true
            } else {
                entry.editor_delivery.reconcile_buffer(&editor.buffer)
            };
            if let Err(fault) = synchronize_text_editor_host(host, editor, external) {
                engine_canvas_fault_log(&format!("[text-editor] surface {} refused its scene — {fault}", scene.host_id));
            }
            entry.editor_sync_cache.scene_json = Some(scene_json);
            changed = true;
        }
        if changed {
            entry.scene_revision = entry.scene_revision.wrapping_add(1);
        }
        true
    })
}

/// 🧩️ THE production attach entry: one call, every `SurfaceKind` whose engine host the wgpu shell
/// composites through a vello texture. Called from the retained scene paint
/// (`scenes::render_component_scene_step`), so a window's first painted frame after `SurfaceVisible`
/// is the frame its host is constructed on, and every later frame re-feeds only what moved.
/// `SurfaceKind::World3d` is NOT here: its host is `World3dState`, which lives in the shell's own
/// `world3d_states` (the pick/asset/authority ladders address it there) and paints a real 3-D pass
/// into the window draw list instead of a vello raster — `scenes` attaches it against that map and
/// records it through [`register_engine_surface`] like every other kind.
pub fn sync_engine_scene(scene: &UiComponentSceneNode, window_id: &str, bounds: Rect, theme: &Theme) -> bool {
    match scene.component_kind {
        SurfaceKind::NodeGraph => sync_node_graph_scene(scene, window_id, bounds, theme.panel),
        SurfaceKind::TiledMap => sync_tiled_map_scene(scene, window_id, bounds, theme),
        SurfaceKind::Board2d => sync_board2d_scene(scene, window_id, bounds, theme),
        SurfaceKind::Paint2d => sync_paint2d_scene(scene, bounds, theme),
        SurfaceKind::TextEditor => sync_text_editor_scene(scene, bounds, theme),
        _ => false,
    }
}

/// 🎨️ Paints the attached host through its OWN vector renderer and stages the result as this frame's
/// engine packet — the one paint entry for every vello-composited surface kind.
pub fn stage_engine_scene_paint(scene: &UiComponentSceneNode, bounds: Rect, clear: Rgba) -> bool {
    let width = bounds.w.max(1.0) as u32;
    let height = bounds.h.max(1.0) as u32;
    let staged = ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let identity = registry.identity(&scene.host_id)?;
        let entry = registry.get_mut(&scene.host_id)?;
        let painted = match scene.component_kind {
            SurfaceKind::NodeGraph => match entry.node_graph.as_ref()? {
                NodeGraphEngine::Flow(host) => {
                    let mut painted = canvas::Scene::new();
                    host.paint_scene(&mut painted, width, height, 1.0);
                    painted
                }
                NodeGraphEngine::Dag(host) => {
                    let mut painted = canvas::Scene::new();
                    host.paint_scene(&mut painted, width, height, 1.0);
                    painted
                }
            },
            SurfaceKind::TiledMap => {
                let host = entry.map_host.as_mut()?;
                host.prepare_visible_tiles();
                host.build_vector_scene()
            }
            SurfaceKind::Board2d => {
                let host = entry.board_host.as_ref()?;
                let mut painted = host.build_vector_scene();
                append_board_tool_run_trace(&mut painted, host, entry);
                painted
            }
            SurfaceKind::Paint2d => entry.raster_host.as_mut()?.build_current_scene(),
            SurfaceKind::TextEditor => entry.editor.as_ref()?.build_scene(),
            _ => return None,
        };
        Some(StagedEngineScene {
            surface: EngineSurfaceSnapshot { identity, metrics_generation: entry.metrics_generation },
            document_generation: entry.document_generation,
            scene_revision: entry.scene_revision,
            scene: painted,
            clear: Color::new([clear.r, clear.g, clear.b, clear.a]),
            width,
            height,
        })
    });
    let Some(staged) = staged else {
        return false;
    };
    STAGED_ENGINE_SCENES.with(|cell| cell.borrow_mut().upsert(staged));
    true
}

#[derive(Clone, Copy)]
pub struct RasterCompositeProgress {
    pub stage: u8,
    pub generation: u64,
    pub completed: u64,
    pub total: u64,
    pub done: bool,
}

/// 🧩️ Advances raster preparation within one frame-build grant, retaining the previous presented image.
pub fn advance_raster_composite(scene: &UiComponentSceneNode) -> RasterCompositeProgress {
    if scene.component_kind != SurfaceKind::Paint2d {
        return RasterCompositeProgress { stage: 1, generation: 0, completed: 0, total: 0, done: true };
    }
    ENGINE_SURFACES.with(|cell| {
        let mut registry = cell.borrow_mut();
        let Some(host) = registry.get_mut(&scene.host_id).and_then(|entry| entry.raster_host.as_mut()) else {
            return RasterCompositeProgress { stage: 1, generation: 0, completed: 0, total: 0, done: true };
        };
        if let Some(paint) = &scene.paint_2d {
            let selection: Vec<String> = serde_json::from_str(&paint.selection_json).unwrap_or_default();
            host.set_composite_view(&paint.view_mode, selection.first().map(String::as_str));
        }
        let stage = u8::from(!host.uploads_pending());
        match host.advance_composite(65536) {
            Ok(progress) => RasterCompositeProgress { stage, generation: host.upload_generation(), completed: progress.completed as u64, total: progress.total as u64, done: progress.done },
            Err(error) => {
                engine_canvas_debug_log(&format!("Raster composite failed: {error}"));
                RasterCompositeProgress { stage: 1, generation: 0, completed: 0, total: 0, done: true }
            }
        }
    })
}

/// 🔑️ The raster key an engine surface's composited texture is published under — the same key
/// `EngineGpuCandidate` reserves through `GpuContext::reserve_engine_texture`, so a retained
/// `push_raster_quad` under it composites the vello-rendered graph into the window's draw list.
pub fn engine_raster_key(surface_id: &str) -> Option<String> {
    EngineSurfaceId::try_from_str(surface_id).ok().map(|id| id.with_raster_key(str::to_owned))
}
//#endregion 🧩️EngineSurfaceAttach
