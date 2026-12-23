//! 🔎️ Tree row pictures of pages, frame kinds and card kinds: cached by content and made within a budget per render.

use super::cards;
use semio_framework_ui_row_thumbnail::{Cache, Cells, SIDE, data_url, sample};
use semio_s_artifact_layout_card_host::contract::descriptor::CardDescriptor;
use semio_s_artifact_layout_card_host::contract::laws::rasterize;
use semio_s_artifact_layout_card_host::contract::CardAsset;
use semio_s_artifact_layout_card_host::{CardKey, shared};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_model::{Frame, LayoutBounds, Page, resolve_page_sources};
use std::sync::Mutex;

/// 🎟️ Pictures one render may draw; a row left over keeps its icon until the next render.
pub const THUMBNAILS_PER_RENDER: usize = 64;
const CARD_COLUMNS: usize = 32;
const CARD_SETTLE_TURNS: usize = 4096;
const PAPER: [f32; 3] = [1.0, 1.0, 1.0];
const OUTLINED: [f32; 4] = [0.62, 0.66, 0.74, 1.0];
const TEXT: [f32; 4] = [0.32, 0.32, 0.36, 1.0];
const IMAGE: [f32; 4] = [0.85, 0.45, 0.2, 1.0];
const CARD: [f32; 4] = [0.45, 0.3, 0.75, 1.0];

static CACHE: Mutex<Cache> = Mutex::new(Cache::new(512));

fn cached(key: &str, budget: &mut usize, make: impl FnOnce() -> Option<String>) -> Option<String> {
    CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).resolve(key, budget, make)
}

fn paint(frame: &Frame) -> [f32; 4] {
    match frame {
        Frame::Rect { fill, stroke, .. } => fill.or(*stroke).unwrap_or(OUTLINED),
        Frame::Text { .. } => TEXT,
        Frame::Image { .. } => IMAGE,
        Frame::Card { .. } => CARD,
    }
}

fn drawn<'a>(doc: &'a LayoutSnapshot, page: &'a Page) -> impl Iterator<Item = (&'a Frame, LayoutBounds)> {
    let parent_layers = page.parent_page_id.as_deref().and_then(|id| doc.parent_pages.iter().find(|parent| parent.id == id)).map_or(&[][..], |parent| parent.layers.as_slice());
    resolve_page_sources(doc, page, None, |_, _| true).into_iter().filter_map(move |item| {
        let layers = if item.parent { parent_layers } else { &page.layers };
        (item.visible() && !layers.iter().any(|layer| layer.id == item.frame.layer_id() && !layer.visible)).then(|| (item.frame, item.bounds().clone()))
    })
}

/// 🗺️ The page fitted into the square: every frame a turned block in the colour of its kind, text as alternate rows.
pub fn page_cells(doc: &LayoutSnapshot, page: &Page) -> Cells {
    let mut cells = [[0; 4]; SIDE * SIDE];
    let long = page.width.max(page.height);
    if !(long > 0.0 && long.is_finite()) {
        return cells;
    }
    let scale = SIDE as f64 / long;
    let origin = [(SIDE as f64 - page.width * scale) * 0.5, (SIDE as f64 - page.height * scale) * 0.5];
    let span = |low: f64, high: f64| (low.floor().clamp(0.0, SIDE as f64) as usize)..(high.ceil().clamp(0.0, SIDE as f64) as usize);
    let mut colors = [PAPER; SIDE * SIDE];
    for (frame, bounds) in drawn(doc, page) {
        let [width, height] = [bounds.width * scale, bounds.height * scale];
        let centre = [origin[0] + bounds.x * scale + width * 0.5, origin[1] + bounds.y * scale + height * 0.5];
        let (sin, cos) = bounds.rotation.sin_cos();
        let reach = [(width * cos.abs() + height * sin.abs()) * 0.5, (width * sin.abs() + height * cos.abs()) * 0.5];
        let [red, green, blue, alpha] = paint(frame);
        let rows = span(centre[1] - reach[1], centre[1] + reach[1]);
        let first = rows.start;
        for row in rows {
            if matches!(frame, Frame::Text { .. }) && (row - first) % 2 == 1 {
                continue;
            }
            for column in span(centre[0] - reach[0], centre[0] + reach[0]) {
                let inside = [[0.25, 0.25], [0.75, 0.25], [0.25, 0.75], [0.75, 0.75]].into_iter().filter(|[dx, dy]| {
                    let offset = [column as f64 + dx - centre[0], row as f64 + dy - centre[1]];
                    (offset[0] * cos + offset[1] * sin).abs() <= width * 0.5 && (offset[1] * cos - offset[0] * sin).abs() <= height * 0.5
                }).count();
                let cover = alpha.clamp(0.0, 1.0) * inside as f32 / 4.0;
                colors[row * SIDE + column].iter_mut().zip([red, green, blue]).for_each(|(target, channel)| *target += (channel - *target) * cover);
            }
        }
    }
    let inked = [span(origin[0], origin[0] + page.width * scale), span(origin[1], origin[1] + page.height * scale)];
    for row in inked[1].clone() {
        for column in inked[0].clone() {
            let [red, green, blue] = colors[row * SIDE + column].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8);
            cells[row * SIDE + column] = [red, green, blue, 255];
        }
    }
    cells
}

fn page_key(doc: &LayoutSnapshot, page: &Page) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut mix = |value: u64| hash = (hash ^ value).wrapping_mul(0x100_0000_01b3);
    mix(page.width.to_bits());
    mix(page.height.to_bits());
    for (frame, bounds) in drawn(doc, page) {
        [bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation].into_iter().for_each(|value| mix(value.to_bits()));
        mix(u64::from(matches!(frame, Frame::Text { .. })));
        paint(frame).into_iter().for_each(|channel| mix(u64::from(channel.to_bits())));
    }
    format!("page.{hash:016x}")
}

/// 📄️ The miniature of `page`, drawn again only when what it shows changed.
pub fn page_thumbnail(doc: &LayoutSnapshot, page: &Page, budget: &mut usize) -> Option<String> {
    cached(&page_key(doc, page), budget, || Some(data_url(&page_cells(doc, page))))
}

fn sample_asset(descriptor: &CardDescriptor) -> Option<CardAsset> {
    descriptor.media.iter().find_map(|media| {
        let bytes = match media.mime {
            "image/png" => {
                let pixels = (0..64u32).flat_map(|at| [(at % 8 * 36) as u8, (at / 8 * 36) as u8, 180, 255]).collect();
                semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: 8, height: 8, pixels }).ok()?
            }
            "image/svg+xml" => br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="#2b6cb0" d="M8 1 15 15H1Z"/></svg>"##.to_vec(),
            "model/obj" => b"v 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nv 0 0 1\nv 1 0 1\nv 1 1 1\nv 0 1 1\nf 1 2 3 4\nf 5 6 7 8\nf 1 2 6 5\nf 2 3 7 6\nf 3 4 8 7\nf 4 1 5 8\n".to_vec(),
            _ => return None,
        };
        Some(CardAsset { mime: media.mime.into(), bytes })
    })
}

fn card_cells(descriptor: &CardDescriptor) -> Option<Cells> {
    let size = descriptor.default_size;
    let asset = sample_asset(descriptor);
    let key = CardKey::preview(descriptor.kind, "", u64::from(asset.is_some()), size, CARD_COLUMNS as f64 / size[0].max(1.0));
    let view = cards::services(|services| shared(|host| host.settle(&key, || asset, CARD_SETTLE_TURNS, services)));
    let colors = rasterize(&view.finished?.drawing, CARD_COLUMNS);
    let pixels: Vec<u8> = colors.chunks_exact(3).flat_map(|color| [color[0], color[1], color[2], 1.0].map(|channel| (channel.clamp(0.0, 1.0) * 255.0).round() as u8)).collect();
    sample(&pixels, CARD_COLUMNS, pixels.len() / 4 / CARD_COLUMNS)
}

/// 🃏️ A real drawing of a sample card of the kind.
pub fn card_thumbnail(descriptor: &CardDescriptor, budget: &mut usize) -> Option<String> {
    cached(&format!("card.{}", descriptor.kind), budget, || card_cells(descriptor).map(|cells| data_url(&cells)))
}

/// 🧱️ The miniature of a sample of a built-in kind: an empty page, or a page holding one `rect` or `text` frame.
pub fn kind_thumbnail(kind: &str, budget: &mut usize) -> Option<String> {
    cached(&format!("kind.{kind}"), budget, || {
        let mut doc = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
        let mut page = doc.pages.first()?.clone();
        let template = page.frames.iter().find(|frame| matches!(frame, Frame::Text { .. }))?.clone();
        let layer_id = template.layer_id().to_string();
        let bounds = LayoutBounds { x: page.width * 0.125, y: page.height * 0.25, width: page.width * 0.75, height: page.height * 0.5, rotation: 0.0 };
        let frame = match kind {
            "rect" => Some(Frame::Rect { id: "sample".into(), layer_id, bounds, locked: None, visible: None, fill: Some([0.55, 0.62, 0.75, 1.0]), stroke: None }),
            "text" => {
                let mut frame = template;
                if let Frame::Text { bounds: target, .. } = &mut frame {
                    *target = bounds;
                }
                Some(frame)
            }
            "page" => None,
            _ => return None,
        };
        page.parent_page_id = None;
        page.frames = frame.into_iter().collect();
        doc.background_drawing = None;
        Some(data_url(&page_cells(&doc, &page)))
    })
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
