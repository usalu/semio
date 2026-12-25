//! 🃏️ Card frames of an export: the exact drawing runs one job turn a time, then its primitives join the paint plan.

use super::*;
use semio_s_artifact_layout_card_host::contract::drawing::placement;
use semio_s_artifact_layout_card_host::encode::base64;
use semio_s_artifact_layout_card_host::contract::CardAsset;
use semio_s_artifact_layout_card_host::paint::{self, image_map, CardPaint, CardRaster, CardShape};
use semio_s_artifact_layout_layout_engine::scene::cards::{advance_exact_with, host, DisplayCard};
use semio_s_artifact_layout_layout_io::card_scene::{drawing_key, CardDrawings};
use std::collections::VecDeque;

/// 🎨️ One card primitive the encoders read by index.
pub(super) struct ExportCard {
    pub(super) paint: CardPaint,
    pub(super) raster: CardRaster,
    pub(super) form: Option<usize>,
}

/// 🫧️ One translucent group as the PDF writes it, a transparency group form: the planned paints from its `Open` to its
/// `Close`, and the plan item its `Open` became.
pub(super) struct CardForm {
    pub(super) open: usize,
    pub(super) end: usize,
    pub(super) alpha: f32,
    pub(super) page: [f64; 2],
    pub(super) source: usize,
}

/// 📀️ The stored original of the card being drawn, copied a chunk a turn.
struct CardOriginal {
    link: usize,
    id: String,
    path: String,
    proxy_hash: u64,
    bytes: Vec<u8>,
    ready: bool,
}

/// 🗂️ The card being drawn, its primitives still to be planned, and every planned one.
#[derive(Default)]
pub(super) struct ExportCards {
    pending: Option<DisplayCard>,
    original: Option<CardOriginal>,
    fallbacks: Vec<String>,
    collecting: bool,
    drawings: CardDrawings,
    queue: VecDeque<CardPaint>,
    pub(super) planned: Vec<ExportCard>,
    pub(super) forms: Vec<CardForm>,
    open: Vec<usize>,
    page: [f64; 2],
    scale: f64,
    frame: String,
    /// 🧻️ The PNG row as it was below each open group.
    pub(super) below: Vec<Vec<u8>>,
}

impl ExportCards {
    /// 🔍️ Plans the next cards' primitives in pixels of `scale` per page unit.
    pub(super) fn scaled(&mut self, scale: f64) -> &mut Self {
        self.scale = scale;
        self
    }

    pub(super) fn begin(&mut self, card: DisplayCard, page: [f64; 2], doc: &LayoutSnapshot, originals: bool) {
        self.page = page;
        self.collecting = false;
        self.draw(card, doc, originals);
    }

    /// 🧺️ Draws `card` for a writer that takes whole drawings instead of plan items.
    pub(super) fn collect(&mut self, card: DisplayCard, doc: &LayoutSnapshot, originals: bool) {
        self.collecting = true;
        self.draw(card, doc, originals);
    }

    pub(super) fn take_drawings(&mut self) -> CardDrawings {
        std::mem::take(&mut self.drawings)
    }

    fn draw(&mut self, mut card: DisplayCard, doc: &LayoutSnapshot, originals: bool) {
        self.original = None;
        self.frame.clone_from(&card.object_id);
        if let Some((index, link)) = card.link_index.filter(|_| originals).and_then(|index| Some((index, doc.links.get(index)?))) {
            if let Some(hex) = link.hash.strip_prefix("blake3:") {
                if hex.len() == 64 && link.state.as_deref() == Some("ready") && link.artifact_kind.is_empty() && link.artifact_ref.is_empty() {
                    self.original = Some(CardOriginal { link: index, id: link.id.clone(), path: link.path.clone(), proxy_hash: card.asset_hash, bytes: Vec::new(), ready: false });
                    card.use_original(&link.hash);
                } else {
                    self.fell_back(link.id.clone());
                }
            }
        }
        self.pending = Some(card);
    }

    pub(super) fn fell_back(&mut self, link: String) {
        if !self.fallbacks.contains(&link) {
            self.fallbacks.push(link);
        }
    }

    /// 🧭️ The link whose stored original the card being drawn still waits for.
    pub(super) fn wanted_original(&self) -> Option<usize> {
        self.original.as_ref().filter(|original| !original.ready).map(|original| original.link)
    }

    pub(super) fn original_length(&self) -> usize {
        self.original.as_ref().map_or(0, |original| original.bytes.len())
    }

    /// 📥️ Appends the next `count` of `total` original bytes; `true` once all are here.
    pub(super) fn copy_original(&mut self, total: usize, count: usize, read: impl FnOnce(usize, &mut [u8]) -> usize) -> Result<bool, &'static str> {
        let original = self.original.as_mut().ok_or("layout-export-card-original")?;
        let start = original.bytes.len();
        if original.bytes.capacity() < total {
            original.bytes.try_reserve_exact(total - start).map_err(|_| "layout-export-card-original-memory")?;
        }
        original.bytes.resize(start + count, 0);
        if read(start, &mut original.bytes[start..]) != count {
            return Err("layout-export-card-original-range");
        }
        original.ready = original.bytes.len() == total;
        Ok(original.ready)
    }

    /// 🩹️ Draws the card from its preview asset because the stored original is unavailable.
    pub(super) fn reject_original(&mut self) {
        if let (Some(original), Some(card)) = (self.original.take(), self.pending.as_mut()) {
            card.asset_hash = original.proxy_hash;
            self.fell_back(original.id);
        }
    }

    /// ⚠️ The links drawn from their preview asset instead of the stored original.
    pub(super) fn fallbacks(&self) -> &[String] {
        &self.fallbacks
    }

    pub(super) fn is_busy(&self) -> bool {
        self.pending.is_some() || !self.queue.is_empty()
    }

    pub(super) fn is_empty(&self) -> bool {
        !self.is_busy() && self.planned.is_empty() && self.original.is_none() && self.drawings.is_empty()
    }

    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    /// 👣️ Spends one job turn, or hands out the next plan item.
    pub(super) fn advance(&mut self) -> Result<Option<PdfItem>, String> {
        if let Some(card) = &self.pending {
            if self.wanted_original().is_some() {
                return Ok(None);
            }
            let asset = || match &self.original {
                Some(original) => Some(CardAsset { mime: host::media_type(&card.kind, &original.path).into(), bytes: original.bytes.clone() }),
                None => card.asset_bytes(),
            };
            let Some(finished) = advance_exact_with(card, asset) else { return Ok(None) };
            if self.collecting {
                self.drawings.insert(drawing_key(card), finished.drawing.clone());
            } else {
                let [x, y, width, height, rotation] = card.bounds;
                let [x, y, width, height] = [x, y, width, height].map(|value| value * self.scale);
                self.queue = paint::paints(&finished.drawing, &placement(finished.drawing.size, x, y, width, height, rotation)).into();
            }
            (self.pending, self.original) = (None, None);
            return Ok(None);
        }
        let Some(paint) = self.queue.pop_front() else { return Ok(None) };
        let index = self.planned.len();
        let mut form = None;
        let item = match &paint.shape {
            CardShape::Path(_) => PdfItem::Card { card: index },
            CardShape::Open(alpha) => {
                form = Some(self.forms.len());
                self.open.push(self.forms.len());
                self.forms.push(CardForm { open: index, end: index, alpha: *alpha, page: self.page, source: 0 });
                PdfItem::Card { card: index }
            }
            CardShape::Close => {
                let group = self.open.pop().ok_or("layout-export-card-group")?;
                self.forms[group].end = index;
                PdfItem::Card { card: index }
            }
            CardShape::Image(image) => {
                let png = semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width: image.columns, height: image.rows, pixels: image.pixels.clone() }).map_err(|error| error.to_string())?;
                PdfItem::Image { x: 0.0, y: 0.0, width: image.size[0], height: image.size[1], rotation: 0.0, affine: Some(image_map(&paint.map, image)), link: None, placeholder: false, mark: self.frame.clone(), proxy: Some(format!("data:image/png;base64,{}", base64(&png))), raster: Some(PdfRaster { reduced: false, width: image.columns, height: image.rows, resource: None, rgba: RasterStorage::Contiguous(image.pixels.clone()) }), card: Some(index) }
            }
        };
        let raster = CardRaster::new(&paint);
        self.planned.push(ExportCard { paint, raster, form });
        Ok(Some(item))
    }

    pub(super) fn get(&self, index: usize) -> Result<&ExportCard, String> {
        self.planned.get(index).ok_or_else(|| "layout-export-card-missing".into())
    }

    /// 🫧️ The alpha of the group the planned paint `close` ends.
    pub(super) fn alpha_of_close(&self, close: usize) -> Result<f32, String> {
        self.forms.iter().find(|form| form.end == close).map(|form| form.alpha).ok_or_else(|| "layout-export-card-group".into())
    }

    pub(super) fn form(&self, index: usize) -> Result<&CardForm, String> {
        self.forms.get(index).ok_or_else(|| "layout-export-card-group".into())
    }
}
