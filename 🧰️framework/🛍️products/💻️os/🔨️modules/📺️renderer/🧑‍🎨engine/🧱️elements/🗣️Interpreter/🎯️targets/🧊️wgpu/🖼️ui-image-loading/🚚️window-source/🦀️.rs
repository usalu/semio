use super::*;
use semio_ui_contract::window_resource::{WindowResource, WindowResourcePage, WindowResourceReader, WINDOW_RESOURCE_REQUEST_ACTION_ID, WINDOW_RESOURCE_REQUEST_OWNER_ARG};
use semio_ui_declaration::ui::UiImageNode;
use semio_ui_wgpu_hosting::scene_slots::{ScenePaintCursor, ScenePaintStep};
use std::{collections::HashMap, sync::{atomic::{AtomicBool, Ordering}, mpsc::TryRecvError}};
use crate::raster_decode_worker::{DecodedRaster as Decoded, RasterDecodeHandle as DecodeHandle, wake_raster_frame};

use crate::{RasterTileBatch, RasterTileLayout, RasterTileUploadError};

type Owner = (String, u64, String);

struct ImageResource {
    resource: WindowResource,
    requested: u32,
    paint_revision: u64,
    display: Display,
}

enum Display {
    Fetching(WindowResourceReader),
    Decoding(DecodeHandle),
    Staging(RasterTileBatch),
    Ready(RasterTileLayout),
    Failed,
}

static IMAGE_RESOURCES: WorkerCell<HashMap<Owner, ImageResource>> = WorkerCell::new(Default::default);
const WINDOW_RESOURCE_RESIDENT_BYTES: usize = 4 * semio_ui_contract::window_resource::WINDOW_RESOURCE_MAX_BYTES;

/// 📨️ Sends a window resource page request through the renderer's input authority.
pub fn publish_window_resource_page(ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64, owner: &str, resource: WindowResource, index: u32) -> bool {
    publish_window_resource_page_into(ctx.input, window, generation, owner, resource, index)
}

/// 📮️ [`publish_window_resource_page`] for a caller that holds only the input authority.
pub fn publish_window_resource_page_into(input: &mut semio_ui_wgpu_input::InputState<semio_ui_declaration::layout::ActionDescriptor>, window: &str, generation: u64, owner: &str, resource: WindowResource, index: u32) -> bool {
    let generation = generation.to_string();
    let key = resource.request_key();
    let fields = [("windowId", window), ("windowGeneration", generation.as_str()), (WINDOW_RESOURCE_REQUEST_OWNER_ARG, owner), ("resourceKey", key.as_str())];
    let bytes = "framework".len() + WINDOW_RESOURCE_REQUEST_ACTION_ID.len() + "page".len() + fields.iter().map(|(name, value)| name.len() + value.len()).sum::<usize>();
    input
        .publish_action("framework", WINDOW_RESOURCE_REQUEST_ACTION_ID, bytes, |builder, _| {
            builder.begin_object(None)?;
            for (name, value) in fields {
                builder.string(Some(name), value)?;
            }
            builder.number(Some("page"), f64::from(index))?;
            builder.end_container()
        })
        .is_ok()
}

fn decode(source: &str, cancelled: &AtomicBool) -> Option<Decoded> {
    let cancelled = || cancelled.load(Ordering::Acquire);
    if cancelled() {
        return None;
    }
    if source.starts_with("data:image/svg+xml") {
        let bytes = parse_svg_data_url_bytes(source)?;
        return rasterize_svg_to_rgba(std::str::from_utf8(&bytes).ok()?);
    }
    use semio_framework_pixels::image_decoding::{EncodedDecodeLimits, decode_encoded_blocking};
    let (media, data) = source.split_once(',')?;
    if !matches!(media, "data:image/png;base64" | "data:image/jpeg;base64" | "data:image/gif;base64") {
        return None;
    }
    let bytes = semio_framework_io_base64::base64_standard_decode(data).ok()?;
    let image = decode_encoded_blocking(bytes, EncodedDecodeLimits::MAXIMUM, &cancelled).ok()?.image;
    Some((image.pixels, image.width, image.height))
}

fn decode_in_background(source: &str) -> Option<DecodeHandle> {
    let source = source.to_owned();
    DecodeHandle::spawn(move |cancelled| decode(&source, cancelled))
}

impl ImageResource {
    fn new(resource: WindowResource, paint_revision: u64) -> Self {
        Self { resource, requested: 0, paint_revision, display: Display::Fetching(WindowResourceReader::new(resource)) }
    }

    fn request(&mut self, ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64, image: &str, page: u32) -> bool {
        if self.requested == page {
            return true;
        }
        if !publish_window_resource_page(ctx, window, generation, image, self.resource, page) {
            return false;
        }
        self.requested = page;
        true
    }
}

fn raster_key(generation: u64, resource: WindowResource, index: usize) -> String {
    format!("{}:{generation}:{index}", resource.request_key())
}

fn stage_raster(window: &str, generation: u64, resource: WindowResource, display: &mut Display) {
    let Display::Staging(batch) = display else { return; };
    let accepted = batch.stage_next(|index, tile, pixels| {
        crate::queue_decoded_raster_upload_retaining_source(window, raster_key(generation, resource, index), tile.padded_width, tile.padded_height, pixels)
    });
    match accepted {
        Ok(_) => {
            if batch.completed() == batch.count() {
                *display = Display::Ready(batch.layout());
            }
            wake_raster_frame();
        }
        Err(RasterTileUploadError::Sink(RasterUploadRefusal::Busy)) => wake_raster_frame(),
        Err(RasterTileUploadError::Backing | RasterTileUploadError::Sink(RasterUploadRefusal::Invalid(_))) => *display = Display::Failed,
    }
}

/// 🧹️ Releases partial reads and decoding for exactly the window instance being retired.
pub fn close_window_image_resource_step(window: &str, generation: u64) -> bool {
    semio_renderer_wgpu_scene_state::retire_canvas_content(window);
    semio_renderer_wgpu_scene_state::retire_paint_content(window);
    IMAGE_RESOURCES.with(|cell| {
        let mut resources = cell.borrow_mut();
        let key = resources.keys().find(|owner| owner.0 == window && owner.1 == generation).cloned();
        key.is_some_and(|key| resources.remove(&key).is_some())
    })
}

/// 🧽️ Cancels a prior source when the same image returns to the inline path.
pub fn replace_window_image_resource(image: &UiImageNode, ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64) {
    let owner = (window.to_owned(), generation, image.id.clone());
    IMAGE_RESOURCES.with(|cell| {
        let mut resources = cell.borrow_mut();
        if resources.get_mut(&owner).is_some_and(|entry| entry.request(ctx, window, generation, &image.id, 0)) {
            resources.remove(&owner);
        }
    });
}

/// 🧹️ Releases one source omitted from the completed retained paint pass.
pub fn close_hidden_window_image_resource(ctx: &mut FrameworkWidgetContext<'_>, window: &str, generation: u64, paint_revision: u64) -> bool {
    IMAGE_RESOURCES.with(|cell| {
        let mut resources = cell.borrow_mut();
        let Some(owner) = resources.iter().find(|(owner, entry)| owner.0 == window && owner.1 == generation && entry.paint_revision != paint_revision).map(|(owner, _)| owner.clone()) else {
            return false;
        };
        if !resources.get_mut(&owner).is_some_and(|entry| entry.request(ctx, window, generation, &owner.2, 0)) {
            return false;
        }
        resources.remove(&owner);
        true
    })
}

/// 🖼️ Receives an exact source page and stages its tiles through the renderer's existing raster credits.
pub fn render_window_image_resource(image: &UiImageNode, bounds: Rect, ctx: &mut FrameworkWidgetContext<'_>, cursor: &mut ScenePaintCursor, window: &str, generation: u64, paint_revision: u64) -> ScenePaintStep {
    let Some(page) = WindowResourcePage::parse(&image.src) else { return cursor.finish() };
    if !page.resource.matches_owner(window, &image.id) {
        return cursor.finish();
    }
    let owner = (window.to_owned(), generation, image.id.clone());
    let (layout, progress) = IMAGE_RESOURCES.with(|cell| {
        let mut resources = cell.borrow_mut();
        if !resources.contains_key(&owner) && resources.len() >= semio_ui_contract::UI_DOCUMENT_NODES {
            return (None, None);
        }
        let mut resident = 0;
        let mut raster_busy = false;
        for (_, entry) in resources.iter().filter(|(candidate, _)| *candidate != &owner) {
            match &entry.display {
                Display::Fetching(reader) => {
                    if reader.completed_bytes() > 0 {
                        resident += reader.resource().bytes as usize;
                    }
                }
                Display::Decoding(_) | Display::Staging(_) => raster_busy = true,
                Display::Ready(_) | Display::Failed => {}
            }
        }
        let entry = resources.entry(owner).or_insert_with(|| ImageResource::new(page.resource, paint_revision));
        if entry.resource != page.resource {
            if !entry.request(ctx, window, generation, &image.id, 0) {
                return (None, None);
            }
            *entry = ImageResource::new(page.resource, paint_revision);
        }
        entry.paint_revision = paint_revision;
        let next = match &mut entry.display {
            Display::Fetching(reader) => {
                if let Some(text) = image.source_page.as_deref().filter(|_| reader.next() == Some(page.index)) {
                    if reader.completed_bytes() == 0 && resident + page.resource.bytes as usize > WINDOW_RESOURCE_RESIDENT_BYTES {
                        return (None, None);
                    }
                    if reader.accept(page, text).is_err() {
                        entry.display = Display::Failed;
                    }
                }
                match &mut entry.display {
                    Display::Fetching(reader) => {
                        if let Some(next) = reader.next() {
                            (next != page.index).then_some(next)
                        } else {
                            if !raster_busy {
                                if let Some(handle) = reader.complete().and_then(decode_in_background) {
                                    entry.display = Display::Decoding(handle);
                                } else {
                                    wake_raster_frame();
                                }
                            }
                            Some(0)
                        }
                    }
                    _ => Some(0),
                }
            }
            Display::Decoding(handle) => {
                match handle.try_recv() {
                    Ok(Some((pixels, width, height))) if width > 0 && height > 0 => {
                        entry.display = RasterTileBatch::new(width, height, pixels).map_or(Display::Failed, Display::Staging);
                        stage_raster(window, generation, page.resource, &mut entry.display);
                    }
                    Ok(_) | Err(TryRecvError::Disconnected) => entry.display = Display::Failed,
                    Err(TryRecvError::Empty) => {}
                }
                Some(0)
            }
            Display::Staging(_) => {
                stage_raster(window, generation, page.resource, &mut entry.display);
                Some(0)
            }
            Display::Ready(_) | Display::Failed => Some(0),
        };
        if let Some(next) = next {
            entry.request(ctx, window, generation, &image.id, next);
        }
        match &entry.display {
            Display::Ready(layout) => (Some(*layout), None),
            Display::Fetching(reader) => (None, Some(reader.completed_bytes() as f32 / page.resource.bytes as f32 * 0.75)),
            Display::Decoding(_) => {
                wake_raster_frame();
                (None, Some(0.75))
            }
            Display::Staging(batch) => (None, Some(0.75 + batch.completed() as f32 / batch.count() as f32 * 0.25)),
            Display::Failed => (None, None),
        }
    });
    if let Some(layout) = layout {
        let index = cursor.item();
        if index >= layout.count() {
            return cursor.finish();
        }
        if ctx.draw.try_reserve_retained_items(1).is_err() {
            return ScenePaintStep::Fault;
        }
        let target = object_contain_rect(bounds, layout.width() as f32, layout.height() as f32);
        let Some((rect, uv)) = layout.presentation(index, [target.x, target.y, target.w, target.h]) else { return ScenePaintStep::Fault; };
        ctx.draw.push_raster_quad(&raster_key(generation, page.resource, index), rect, uv, 1.0);
        if cursor.advance_item().is_err() {
            return ScenePaintStep::Fault;
        }
        return ScenePaintStep::Pending;
    }
    if let Some(progress) = progress {
        if ctx.draw.try_reserve_retained_items(2).is_err() {
            return ScenePaintStep::Fault;
        }
        let height = bounds.h.min(4.0);
        ctx.draw.push_rounded([bounds.x, bounds.y, bounds.w, height], ctx.theme.muted, ctx.theme.border_radius);
        ctx.draw.push_rounded([bounds.x, bounds.y, bounds.w * progress, height], ctx.theme.accent, ctx.theme.border_radius);
    }
    cursor.finish()
}
