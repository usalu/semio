//! 📏 Incremental, immutable quote for the current typed Canvas layer retirement.

use super::{CanvasGumballValue, CanvasLayer};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CanvasLayerQuote {
    pub items: usize,
    pub release_bytes: usize,
    pub maximum_depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanvasLayerBatchQuote {
    pub copied_items: usize,
    pub copied_bytes: usize,
    pub work_units: usize,
    pub release_bytes: usize,
    pub maximum_depth: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasLayerQuoteError { Capacity, ZeroSizedElement }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasLayerQuoteStep { Pending, Complete(CanvasLayerQuote) }

#[derive(Clone, Copy, Default)]
struct Position { phase: u8, outer: usize, inner: usize }

/// 🪡 Keeps the exact original layer immutably borrowed across bounded quote turns.
pub struct CanvasLayerQuoteCursor<'a> {
    layer: &'a CanvasLayer,
    position: Position,
    quote: CanvasLayerQuote,
    failed: Option<CanvasLayerQuoteError>,
}

impl CanvasLayerQuote {
    /// 🧾 Quotes the current painter wrapper, given its target-specific receipt header size.
    pub fn painter_batch(self, header_bytes: usize) -> Result<CanvasLayerBatchQuote, CanvasLayerQuoteError> {
        Ok(CanvasLayerBatchQuote {
            copied_items: self.items.checked_mul(2).ok_or(CanvasLayerQuoteError::Capacity)?,
            copied_bytes: self.items.checked_mul(header_bytes).ok_or(CanvasLayerQuoteError::Capacity)?,
            work_units: self.items,
            release_bytes: self.release_bytes,
            maximum_depth: self.maximum_depth,
        })
    }

    fn add(&mut self, items: usize, bytes: usize) -> Result<(), CanvasLayerQuoteError> {
        let count = self.items.checked_add(items).ok_or(CanvasLayerQuoteError::Capacity)?;
        let release = self.release_bytes.checked_add(bytes).ok_or(CanvasLayerQuoteError::Capacity)?;
        self.items = count;
        self.release_bytes = release;
        if items != 0 { self.maximum_depth = 4; }
        Ok(())
    }

    fn string(&mut self, value: Option<&String>) -> Result<(), CanvasLayerQuoteError> {
        let capacity = value.map_or(0, String::capacity);
        self.add(usize::from(capacity != 0), capacity)
    }

    fn vector<T>(&mut self, value: Option<&Vec<T>>) -> Result<(), CanvasLayerQuoteError> {
        if size_of::<T>() == 0 { return Err(CanvasLayerQuoteError::ZeroSizedElement) }
        let Some(value) = value else { return Ok(()) };
        let units = value.len().checked_add(usize::from(value.capacity() != 0)).ok_or(CanvasLayerQuoteError::Capacity)?;
        let bytes = value.capacity().checked_mul(size_of::<T>()).ok_or(CanvasLayerQuoteError::Capacity)?;
        self.add(units, bytes)
    }
}

impl<'a> CanvasLayerQuoteCursor<'a> {
    /// 🌱 Starts without traversing or copying the borrowed layer.
    pub fn new(layer: &'a CanvasLayer) -> Self {
        Self { layer, position: Position::default(), quote: CanvasLayerQuote { items: 1, release_bytes: 0, maximum_depth: 1 }, failed: None }
    }

    /// 🧩 Visits at most one fixed-size field, group, stop, clip header or segment.
    pub fn step(&mut self) -> Result<CanvasLayerQuoteStep, CanvasLayerQuoteError> {
        if let Some(error) = self.failed { return Err(error) }
        if self.position.phase == 37 { return Ok(CanvasLayerQuoteStep::Complete(self.quote)) }
        let layer = self.layer;
        let mut position = self.position;
        let mut quote = self.quote;
        let result = (|| -> Result<(), CanvasLayerQuoteError> {
            match position.phase {
                0 => quote.string(Some(&layer.kind))?,
                1 => quote.string(Some(&layer.id))?,
                2 => quote.string(Some(&layer.name))?,
                3 => quote.string(layer.data_url.as_ref())?,
                4 => quote.string(layer.role.as_ref())?,
                5 => quote.string(layer.utility.as_ref())?,
                6 => quote.string(layer.blend_mode.as_ref())?,
                7 => quote.string(layer.fill_rule.as_ref())?,
                8 => quote.vector(layer.points.as_ref())?,
                9 => quote.vector(layer.seams.as_ref())?,
                10 => quote.vector(layer.transform.as_ref())?,
                11 => quote.vector(layer.clip_polygons.as_ref())?,
                12 => { quote.vector(layer.segments.as_ref())?; position.outer = 0; },
                13 => {
                    if let Some(segment) = layer.segments.as_ref().and_then(|v| v.get(position.outer)) {
                        quote.string(Some(&segment.kind))?;
                        position.outer = position.outer.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
                        self.position = position; self.quote = quote; return Ok(());
                    }
                },
                14 => { quote.vector(Some(&layer.groups))?; position.outer = 0; },
                15 => {
                    if let Some(group) = layer.groups.get(position.outer) {
                        quote.string(Some(&group.id))?; quote.string(Some(&group.blend_mode))?;
                        position.outer = position.outer.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
                        self.position = position; self.quote = quote; return Ok(());
                    }
                },
                16 => quote.string(layer.fill.as_ref().and_then(|f| f.kind.as_ref()))?,
                17 => quote.vector(layer.fill.as_ref().and_then(|f| f.color.as_ref()))?,
                18 => { quote.vector(layer.fill.as_ref().map(|f| &f.stops))?; position.outer = 0; },
                19 => {
                    if let Some(stop) = layer.fill.as_ref().and_then(|f| f.stops.get(position.outer)) {
                        quote.vector(stop.color.as_ref())?;
                        position.outer = position.outer.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
                        self.position = position; self.quote = quote; return Ok(());
                    }
                },
                20 => quote.vector(layer.stroke.as_ref().and_then(|s| s.color.as_ref()))?,
                21 => quote.vector(layer.stroke.as_ref().and_then(|s| s.dash.as_ref()))?,
                22 => quote.string(layer.stroke.as_ref().and_then(|s| s.cap.as_ref()))?,
                23 => quote.string(layer.stroke.as_ref().and_then(|s| s.join.as_ref()))?,
                24 => quote.string(layer.image.as_ref().and_then(|i| i.asset_id.as_ref()))?,
                25 => quote.string(layer.image.as_ref().and_then(|i| i.src.as_ref()))?,
                26 => quote.string(layer.text.as_ref().and_then(|t| t.content.as_ref()))?,
                27 => { quote.vector(layer.clip_paths.as_ref())?; position.outer = 0; },
                28 => {
                    if let Some(clip) = layer.clip_paths.as_ref().and_then(|v| v.get(position.outer)) {
                        quote.vector(Some(&clip.segments))?; quote.string(clip.fill_rule.as_ref())?;
                        position.inner = 0; position.phase = 29;
                        self.position = position; self.quote = quote; return Ok(());
                    }
                    position.phase = 29;
                },
                29 => {
                    if let Some(clip) = layer.clip_paths.as_ref().and_then(|v| v.get(position.outer)) {
                        if let Some(segment) = clip.segments.get(position.inner) {
                            quote.string(Some(&segment.kind))?;
                            position.inner = position.inner.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
                            self.position = position; self.quote = quote; return Ok(());
                        }
                        position.outer = position.outer.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
                        position.phase = 28; self.position = position; self.quote = quote; return Ok(());
                    }
                },
                30..=33 => {
                    if let CanvasGumballValue::Valid(meta) = &layer.gumball {
                        if let Some(actions) = meta.gesture_actions.as_ref() {
                            let value = match position.phase { 30 => &actions.translate, 31 => &actions.rotate, 32 => &actions.scale, _ => &actions.abort };
                            quote.string(Some(value))?;
                        }
                    }
                },
                34 => {
                    if let CanvasGumballValue::Valid(meta) = &layer.gumball { quote.vector(Some(&meta.selection_ids))?; }
                    position.outer = 0;
                },
                35 => {
                    if let CanvasGumballValue::Valid(meta) = &layer.gumball {
                        if let Some(value) = meta.selection_ids.get(position.outer) {
                            quote.string(Some(value))?;
                            position.outer = position.outer.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
                            self.position = position; self.quote = quote; return Ok(());
                        }
                    }
                },
                36 => if let CanvasGumballValue::Valid(meta) = &layer.gumball { quote.vector(Some(&meta.bodies))?; },
                _ => return Err(CanvasLayerQuoteError::Capacity),
            }
            position.phase = position.phase.checked_add(1).ok_or(CanvasLayerQuoteError::Capacity)?;
            self.position = position; self.quote = quote;
            Ok(())
        })();
        if let Err(error) = result { self.failed = Some(error); return Err(error) }
        if self.position.phase == 37 { Ok(CanvasLayerQuoteStep::Complete(self.quote)) } else { Ok(CanvasLayerQuoteStep::Pending) }
    }
}
