//! 🃏️ Layout's side of the card host: the display record of a card frame, the text shaping it lends to card jobs and the
//! canvas nodes it paints.

use super::*;
use semio_s_artifact_layout_card_host::contract::{CardAsset, CardIssue, CardOutline, CardSegment, CardServices, CardSeverity};
use semio_s_artifact_layout_card_host::{canvas, shared, CardFinished, CardKey, CardView, CARD_TURN_UNITS};
use semio_framework_value::retirement::arc_custody::ArcLease;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;
use ui_render::GlyphStep;

pub use semio_s_artifact_layout_card_host as host;

/// 🧮️ Job turns a surface that cannot yield spends on one card before it lends what it has.
const SYNCHRONOUS_TURNS: usize = 8;

/// 🔗️ The links of one snapshot by id, indexed once for all its cards; the first of two equal ids wins.
pub struct CardLinks<'a> {
    doc: &'a LayoutSnapshot,
    rows: HashMap<&'a str, usize>,
}

impl<'a> CardLinks<'a> {
    /// 📏️ Whether the kept original of link `id` prints at 150 ppi or more when fitted into `size` points; its preview,
    /// which the card job measures, says nothing about that.
    pub fn original_prints_sharp(&self, id: &str, size: [f64; 2]) -> bool {
        self.rows.get(id).and_then(|index| self.doc.links.get(*index)).is_some_and(|link| {
            link.hash.starts_with("blake3:") && 72.0 * (f64::from(link.width) / size[0]).max(f64::from(link.height) / size[1]) >= 150.0
        })
    }

    /// 🏗️ Indexes every link of `doc`.
    pub fn new(doc: &'a LayoutSnapshot) -> Self {
        let mut rows = HashMap::with_capacity(doc.links.len());
        for (index, link) in doc.links.iter().enumerate() {
            rows.entry(link.id.as_str()).or_insert(index);
        }
        Self { doc, rows }
    }
}

thread_local! {
    static SOURCES: RefCell<HashMap<u64, (Arc<String>, u64)>> = RefCell::default();
    static PASS: Cell<u64> = const { Cell::new(0) };
    static REQUESTED: Cell<bool> = const { Cell::new(false) };
    static REFRESH: RefCell<BTreeSet<u32>> = RefCell::default();
}

/// 🎬️ Starts one render: idle card jobs are cancelled and data no display list holds any more is dropped.
pub fn begin_pass() {
    let pass = PASS.get() + 1;
    PASS.set(pass);
    SOURCES.with_borrow_mut(|sources| sources.retain(|_, (source, used)| Arc::strong_count(source) > 1 || pass - *used < 3));
    shared(|host| host.begin_pass());
}

/// 📎️ The one shared copy of the linked data `hash`, copied out of the snapshot only when it is new.
fn source(hash: u64, url: &str) -> Arc<String> {
    SOURCES.with_borrow_mut(|sources| {
        let (source, used) = sources.entry(hash).or_insert_with(|| (Arc::new(url.to_owned()), 0));
        *used = PASS.get();
        source.clone()
    })
}

/// 🔔️ Notes that a render lent an unfinished card, so it has to be repeated without user input.
pub fn request_refresh() {
    REQUESTED.set(true);
}

/// 📮️ Hands the noted request to the app `instance` whose render made it.
pub fn assign_refresh(instance: u32) {
    if REQUESTED.replace(false) {
        REFRESH.with_borrow_mut(|instances| instances.insert(instance));
    }
}

/// ⏳️ Whether `instance` still has to be rendered again.
pub fn refresh_pending(instance: u32) -> bool {
    REFRESH.with_borrow(|instances| instances.contains(&instance))
}

/// 📬️ Acknowledges the refresh of `instance`.
pub fn take_refresh(instance: u32) -> bool {
    REFRESH.with_borrow_mut(|instances| instances.remove(&instance))
}

/// 🃏️ One placed card: what decides its drawing, and the frame that only places it.
#[derive(Clone, Debug, semio_framework_value::RetireOwned)]
pub struct DisplayCard {
    pub object_id: String,
    pub bounds: [f64; 5],
    pub kind: String,
    pub content: String,
    pub asset: Option<ArcLease<String>>,
    pub asset_hash: u64,
    pub pixels_per_unit: f32,
    pub stack: u32,
    pub link_index: Option<usize>,
    pub original: Option<(String, String)>,
}

impl DisplayCard {
    /// 🏗️ The record of the card frame `id` showing `link`; many cards of one snapshot share a [`CardLinks`] instead.
    pub fn new(doc: &LayoutSnapshot, id: &str, bounds: &LayoutBounds, kind: &str, content: &str, link_id: Option<&str>) -> Self {
        let rows = link_id.and_then(|id| doc.links.iter().position(|link| link.id == id).map(|index| (doc.links[index].id.as_str(), index))).into_iter().collect();
        Self::linked(&CardLinks { doc, rows }, id, bounds, kind, content, link_id)
    }

    /// 🔗️ [`Self::new`] looking the link up in the snapshot's index.
    pub fn linked(links: &CardLinks<'_>, id: &str, bounds: &LayoutBounds, kind: &str, content: &str, link_id: Option<&str>) -> Self {
        let link_index = link_id.and_then(|id| links.rows.get(id).copied());
        let linked = link_index.and_then(|index| links.doc.links.get(index)).and_then(|link| Some((link, link.proxy_data_url.as_deref().filter(|url| !url.is_empty())?)));
        let asset_hash = linked.map_or(0, |(link, url)| fingerprint(link.hash.bytes().chain(url.len().to_le_bytes()).chain(url.bytes().rev().take(64))));
        let asset = linked.map(|(_, url)| ArcLease::new(source(asset_hash, url)));
        let original = link_index.and_then(|index| links.doc.links.get(index))
            .filter(|link| kind == "image" && link.state.as_deref() == Some("ready") && link.hash.starts_with("blake3:"))
            .map(|link| (link.id.clone(), link.hash.clone()));
        Self { object_id: id.into(), bounds: [bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation], kind: kind.into(), content: content.into(), asset, asset_hash, pixels_per_unit: 2.0, stack: 0, link_index, original }
    }

    /// 📀️ Makes the stored original `hash` the asset this card is drawn from.
    pub fn use_original(&mut self, hash: &str) {
        self.asset_hash = fingerprint(hash.bytes().chain(*b"original"));
    }

    /// 🔑️ The preview key: everything but the position and the rotation.
    pub fn key(&self) -> CardKey {
        CardKey::preview(&self.kind, &self.content, self.asset_hash, [self.bounds[2], self.bounds[3]], f64::from(self.pixels_per_unit))
    }

    /// 🎯️ The export key.
    pub fn exact_key(&self) -> CardKey {
        CardKey::exact(&self.kind, &self.content, self.asset_hash, [self.bounds[2], self.bounds[3]])
    }

    /// 📎️ The linked bytes, decoded only when a job opens.
    pub fn asset_bytes(&self) -> Option<CardAsset> {
        let (header, payload) = self.asset.as_ref()?.get().ok()?.split_once(',')?;
        let mime = header.strip_prefix("data:")?.strip_suffix(";base64")?;
        Some(CardAsset { mime: mime.into(), bytes: semio_framework_io_base64::base64_standard_decode(payload).ok()? })
    }
}

fn readable(card: &DisplayCard, bytes: Option<CardAsset>) -> Result<Option<CardAsset>, CardIssue> {
    match bytes {
        None if card.asset.is_some() => Err(CardIssue { code: "card.asset-broken", severity: CardSeverity::Error, en: "The linked file is damaged and cannot be read.".into(), de: "Die verknüpfte Datei ist beschädigt und kann nicht gelesen werden.".into() }),
        bytes => Ok(bytes),
    }
}

/// 🔍️ Names the original on every picture node of a card, gray and faded as its `content` says.
fn with_original(nodes: &[String], (link, hash): &(String, String), content: &str) -> Rc<[String]> {
    let fields: serde_json::Value = serde_json::from_str(content).unwrap_or_default();
    let grayscale = fields.get("grayscale").and_then(serde_json::Value::as_bool).unwrap_or(false);
    let opacity = fields.get("opacity").and_then(serde_json::Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0);
    let selector = serde_json::json!({ "linkId": link, "hash": hash, "grayscale": grayscale, "opacity": opacity });
    nodes.iter().map(|node| match node.strip_prefix('{') {
        Some(rest) if node.contains(",\"image\":{\"src\":") => format!("{{\"documentOriginal\":{selector},{rest}"),
        _ => node.clone(),
    }).collect()
}

fn fingerprint(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3))
}

/// 🔤️ Shapes card text with the engine's fonts; the font engine is born on the first line of text.
#[derive(Default)]
pub struct LayoutCardServices {
    engine: RefCell<Option<LayoutEngine>>,
}

impl CardServices for LayoutCardServices {
    fn outline(&self, text: &str, family: &str, size: f64) -> Option<CardOutline> {
        if !(size > 0.0 && size.is_finite()) {
            return None;
        }
        let mut engine = self.engine.borrow_mut();
        let engine = engine.get_or_insert_with(LayoutEngine::new);
        let family = match family {
            "serif" => FontFamilyChoice::Serif,
            "monospace" => FontFamilyChoice::Monospace,
            "sans-serif" => FontFamilyChoice::SansSerif,
            _ => FontFamilyChoice::Custom(engine.font),
        };
        let style = TextRunStyle { base: TextStyle { family, size_px: size as f32 }, weight: 400.0, line_height_relative: 1.0, letter_spacing_px: 0.0, alignment: TextAlignment::Left };
        let shaped = engine.text.shape_paragraph(text, &style, f32::MAX);
        let baseline = shaped.glyphs.first().map_or(0.0, |glyph| glyph.y);
        let mut segments = Vec::new();
        for glyph in &shaped.glyphs {
            let at = |[x, y]: [f32; 2]| [f64::from(glyph.x + x), f64::from(glyph.y - baseline - y)];
            segments.extend(engine.text.glyph_outline(glyph.font, glyph.glyph_id, size as f32).into_iter().flatten().map(|step| match step {
                GlyphStep::Move(to) => CardSegment::Move { to: at(to) },
                GlyphStep::Line(to) => CardSegment::Line { to: at(to) },
                GlyphStep::Quad(ctrl, to) => CardSegment::Quad { ctrl: at(ctrl), to: at(to) },
                GlyphStep::Cubic(ctrl1, ctrl2, to) => CardSegment::Cubic { ctrl1: at(ctrl1), ctrl2: at(ctrl2), to: at(to) },
                GlyphStep::Close => CardSegment::Close,
            }));
        }
        Some(CardOutline { segments, advance: f64::from(shaped.glyphs.iter().map(|glyph| glyph.advance).sum::<f32>().max(shaped.width)), ascent: f64::from(shaped.ascent), descent: f64::from(shaped.descent) })
    }
}

thread_local! {
    static SERVICES: LayoutCardServices = LayoutCardServices::default();
}

/// 🤝️ Lends the card services of this thread.
pub fn services<R>(run: impl FnOnce(&LayoutCardServices) -> R) -> R {
    SERVICES.with(run)
}

/// 👣️ One job turn for the preview of `card` in the shared host.
pub fn advance(card: &DisplayCard) -> CardView {
    services(|services| shared(|host| host.advance_from(&card.key(), || readable(card, card.asset_bytes()), CARD_TURN_UNITS, services)))
}

fn png(width: u32, height: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    semio_framework_pixels::encode_png(&semio_framework_pixels::RasterImage { width, height, pixels: pixels.to_vec() }).ok()
}

/// 🖼️ The canvas nodes of what `view` can show, a neutral placeholder while it can show nothing.
pub fn view_layers(card: &DisplayCard, view: &CardView) -> Rc<[String]> {
    let [x, y, width, height, rotation] = card.bounds;
    let finished = view.finished.clone().unwrap_or_else(|| pending_placeholder([width, height]));
    let nodes = canvas::layers(&card.object_id, &finished, [x, y, width, height], rotation, png);
    match &card.original {
        Some(original) => with_original(&nodes, original, &card.content),
        None => nodes,
    }
}

fn pending_placeholder(size: [f64; 2]) -> Rc<CardFinished> {
    CardFinished::placeholder(size, CardIssue { code: "card.pending", severity: CardSeverity::Warning, en: "The card is being drawn".into(), de: "Die Karte wird gezeichnet".into() })
}

/// 🖼️ The canvas nodes of `card` for a surface that cannot yield.
pub fn layers(card: &DisplayCard) -> Rc<[String]> {
    let mut view = advance(card);
    for _ in 1..SYNCHRONOUS_TURNS {
        if view.status.done() {
            break;
        }
        view = advance(card);
    }
    view_layers(card, &view)
}

/// 🖨️ The exact drawing of `card` for an export, one job turn a call; `None` while it is still running.
pub fn advance_exact(card: &DisplayCard) -> Option<Rc<CardFinished>> {
    advance_exact_with(card, || card.asset_bytes())
}

/// 📀️ [`advance_exact`] with the bytes `asset` lends when the job opens.
pub fn advance_exact_with(card: &DisplayCard, asset: impl FnOnce() -> Option<CardAsset>) -> Option<Rc<CardFinished>> {
    let view = services(|services| shared(|host| host.advance_from(&card.exact_key(), || readable(card, asset()), CARD_TURN_UNITS, services)));
    view.status.done().then_some(view.finished).flatten()
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
