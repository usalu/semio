//! ♻️ Retire typed fields of one original Canvas layer without recursively dropping unknown JSON.

use semio_framework_job::{RetainedCloneGrant, RetainedCloneProgress};
use std::mem::{ManuallyDrop, size_of};

/// ❓ Describes JSON ownership which cannot yet be retired using public allocator information.
#[derive(Debug, PartialEq, Eq)]
pub enum CanvasLayerRetirementBlocker {
    JsonArray { elements: usize, backing_bytes: usize },
    JsonObject { entries: usize },
    JsonNumber,
    Capacity,
}

enum CanvasLayerWork<'a> {
    String(&'a mut String), Numbers(&'a mut Vec<f64>), Points(&'a mut Vec<[f64; 2]>),
    Bytes(&'a mut Vec<u8>), Polygons(&'a mut Vec<[[f64; 2]; 4]>),
    Segments(&'a mut Vec<crate::canvas2d_paint::ScenePathSegment>),
    Groups(&'a mut Vec<CanvasGroup>), Stops(&'a mut Vec<CanvasGradientStopJson>),
    Clips(&'a mut Vec<CanvasClipPathJson>),
}

fn vec_release<T>(value: &Vec<T>) -> Option<usize> {
    if value.is_empty() { value.capacity().checked_mul(size_of::<T>()) } else { Some(0) }
}

impl CanvasLayerWork<'_> {
    fn release(&self) -> Option<usize> {
        match self {
            Self::String(value) => Some(value.capacity()), Self::Numbers(value) => vec_release(value),
            Self::Points(value) => vec_release(value), Self::Bytes(value) => vec_release(value),
            Self::Polygons(value) => vec_release(value), Self::Segments(value) => vec_release(value),
            Self::Groups(value) => vec_release(value), Self::Stops(value) => vec_release(value), Self::Clips(value) => vec_release(value),
        }
    }
    fn retire(self) {
        macro_rules! vector { ($value:expr) => { if $value.is_empty() { drop(std::mem::take($value)); } else { $value.pop(); } }; }
        match self {
            Self::String(value) => drop(std::mem::take(value)), Self::Numbers(value) => vector!(value),
            Self::Points(value) => vector!(value), Self::Bytes(value) => vector!(value), Self::Polygons(value) => vector!(value),
            Self::Segments(value) => vector!(value), Self::Groups(value) => vector!(value), Self::Stops(value) => vector!(value), Self::Clips(value) => vector!(value),
        }
    }
}

fn canvas_layer_next_work(layer: &mut CanvasLayer) -> Option<CanvasLayerWork<'_>> {
    macro_rules! string { ($value:expr) => { if $value.capacity() != 0 { return Some(CanvasLayerWork::String($value)); } }; }
    macro_rules! optional_string { ($value:expr) => { if let Some(value) = $value.as_mut() { string!(value); } }; }
    macro_rules! vector { ($value:expr, $kind:ident) => { if !$value.is_empty() || $value.capacity() != 0 { return Some(CanvasLayerWork::$kind($value)); } }; }
    macro_rules! optional_vector { ($value:expr, $kind:ident) => { if let Some(value) = $value.as_mut() { vector!(value, $kind); } }; }
    macro_rules! segments { ($value:expr) => {
        if $value.last().is_some_and(|segment| segment.kind.capacity() != 0) { return Some(CanvasLayerWork::String(&mut $value.last_mut().expect("segment").kind)); }
        vector!($value, Segments);
    }; }
    string!(&mut layer.kind); string!(&mut layer.id); string!(&mut layer.name);
    optional_string!(layer.data_url); optional_string!(layer.role); optional_string!(layer.utility);
    optional_string!(layer.blend_mode); optional_string!(layer.fill_rule);
    optional_vector!(layer.points, Points); optional_vector!(layer.seams, Bytes); optional_vector!(layer.transform, Numbers); optional_vector!(layer.clip_polygons, Polygons);
    if let Some(value) = layer.segments.as_mut() { segments!(value); }
    if layer.groups.last().is_some_and(|group| group.id.capacity() != 0) { return Some(CanvasLayerWork::String(&mut layer.groups.last_mut().expect("group").id)); }
    if layer.groups.last().is_some_and(|group| group.blend_mode.capacity() != 0) { return Some(CanvasLayerWork::String(&mut layer.groups.last_mut().expect("group").blend_mode)); }
    vector!(&mut layer.groups, Groups);
    if let Some(fill) = layer.fill.as_mut() {
        optional_string!(fill.kind); optional_vector!(fill.color, Numbers);
        if fill.stops.last().and_then(|stop| stop.color.as_ref()).is_some_and(|color| !color.is_empty() || color.capacity() != 0) {
            return Some(CanvasLayerWork::Numbers(fill.stops.last_mut().expect("stop").color.as_mut().expect("color")));
        }
        vector!(&mut fill.stops, Stops);
    }
    if let Some(stroke) = layer.stroke.as_mut() {
        optional_vector!(stroke.color, Numbers); optional_vector!(stroke.dash, Numbers); optional_string!(stroke.cap); optional_string!(stroke.join);
    }
    if let Some(image) = layer.image.as_mut() { optional_string!(image.asset_id); optional_string!(image.src); }
    if let Some(text) = layer.text.as_mut() { optional_string!(text.content); }
    if let Some(clips) = layer.clip_paths.as_mut() {
        if clips.last().is_some_and(|clip| !clip.segments.is_empty() || clip.segments.capacity() != 0) { segments!(&mut clips.last_mut().expect("clip").segments); }
        if clips.last().is_some_and(|clip| clip.fill_rule.as_ref().is_some_and(|rule| rule.capacity() != 0)) { return Some(CanvasLayerWork::String(clips.last_mut().expect("clip").fill_rule.as_mut().expect("rule"))); }
        vector!(clips, Clips);
    }
    if let Some(serde_json::Value::String(value)) = layer.gumball.as_mut() { string!(value); }
    None
}

fn canvas_layer_next_release(layer: &CanvasLayer) -> Result<Option<usize>, CanvasLayerRetirementBlocker> {
    macro_rules! string { ($value:expr) => { if $value.capacity() != 0 { return Ok(Some($value.capacity())); } }; }
    macro_rules! optional_string { ($value:expr) => { if let Some(value) = $value.as_ref() { string!(value); } }; }
    macro_rules! vector { ($value:expr) => { if !$value.is_empty() || $value.capacity() != 0 { return vec_release($value).map(Some).ok_or(CanvasLayerRetirementBlocker::Capacity); } }; }
    macro_rules! optional_vector { ($value:expr) => { if let Some(value) = $value.as_ref() { vector!(value); } }; }
    macro_rules! segments { ($value:expr) => {
        if let Some(segment) = $value.last() { string!(&segment.kind); }
        vector!($value);
    }; }
    string!(&layer.kind); string!(&layer.id); string!(&layer.name);
    optional_string!(layer.data_url); optional_string!(layer.role); optional_string!(layer.utility);
    optional_string!(layer.blend_mode); optional_string!(layer.fill_rule);
    optional_vector!(layer.points); optional_vector!(layer.seams); optional_vector!(layer.transform); optional_vector!(layer.clip_polygons);
    if let Some(value) = layer.segments.as_ref() { segments!(value); }
    if let Some(group) = layer.groups.last() { string!(&group.id); string!(&group.blend_mode); }
    vector!(&layer.groups);
    if let Some(fill) = layer.fill.as_ref() {
        optional_string!(fill.kind); optional_vector!(fill.color);
        if let Some(stop) = fill.stops.last() { optional_vector!(stop.color); }
        vector!(&fill.stops);
    }
    if let Some(stroke) = layer.stroke.as_ref() {
        optional_vector!(stroke.color); optional_vector!(stroke.dash); optional_string!(stroke.cap); optional_string!(stroke.join);
    }
    if let Some(image) = layer.image.as_ref() { optional_string!(image.asset_id); optional_string!(image.src); }
    if let Some(text) = layer.text.as_ref() { optional_string!(text.content); }
    if let Some(clips) = layer.clip_paths.as_ref() {
        if let Some(clip) = clips.last() { segments!(&clip.segments); optional_string!(clip.fill_rule); }
        vector!(clips);
    }
    if let Some(serde_json::Value::String(value)) = layer.gumball.as_ref() { string!(value); }
    Ok(None)
}

/// 📦 Owns a layer until all typed fields and any separately handled JSON have retired.
pub struct CanvasLayerRetirement { layer: ManuallyDrop<CanvasLayer>, terminal: bool }

impl CanvasLayerRetirement {
    /// 📥 Transfers the original layer without cloning it.
    pub fn new(layer: CanvasLayer) -> Self { Self { layer: ManuallyDrop::new(layer), terminal: false } }
    /// 🏁 Reports whether the original layer has been fully retired.
    pub fn is_empty(&self) -> bool { self.terminal }
    /// 📏 Quotes the next typed unit or reports an unsupported JSON owner without changing it.
    pub fn next_demand(&self) -> Result<RetainedCloneGrant, CanvasLayerRetirementBlocker> {
        if self.terminal { return Ok(RetainedCloneGrant::default()); }
        if let Some(release) = canvas_layer_next_release(&self.layer)? {
            return Ok(RetainedCloneGrant { maximum_items: 1, maximum_release_bytes: release, maximum_depth: 4, ..Default::default() });
        }
        match self.layer.gumball.as_ref() {
            Some(serde_json::Value::Array(values)) => Err(CanvasLayerRetirementBlocker::JsonArray { elements: values.len(), backing_bytes: values.capacity().checked_mul(size_of::<serde_json::Value>()).ok_or(CanvasLayerRetirementBlocker::Capacity)? }),
            Some(serde_json::Value::Object(values)) => Err(CanvasLayerRetirementBlocker::JsonObject { entries: values.len() }),
            Some(serde_json::Value::Number(_)) => Err(CanvasLayerRetirementBlocker::JsonNumber),
            _ => Ok(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() }),
        }
    }
    /// 🧩 Releases one quoted typed allocation or empty item, retaining unsupported JSON.
    pub fn close_step(&mut self, grant: RetainedCloneGrant) -> Result<(bool, RetainedCloneProgress), CanvasLayerRetirementBlocker> {
        let demand = self.next_demand()?;
        if self.terminal { return Ok((true, RetainedCloneProgress::default())); }
        if grant.maximum_items < demand.maximum_items || grant.maximum_release_bytes < demand.maximum_release_bytes || grant.maximum_depth < demand.maximum_depth { return Ok((false, RetainedCloneProgress::default())); }
        if let Some(work) = canvas_layer_next_work(&mut self.layer) {
            if demand.maximum_depth != 4 || work.release() != Some(demand.maximum_release_bytes) { return Err(CanvasLayerRetirementBlocker::Capacity); }
            work.retire();
        } else {
            if demand.maximum_depth != 1 || demand.maximum_release_bytes != 0 { return Err(CanvasLayerRetirementBlocker::Capacity); }
            unsafe { ManuallyDrop::drop(&mut self.layer) }; self.terminal = true;
        }
        Ok((self.terminal, RetainedCloneProgress { copied_items: 1, released_bytes: demand.maximum_release_bytes, ..Default::default() }))
    }
}

impl Drop for CanvasLayerRetirement {
    fn drop(&mut self) {
        if !self.terminal && !std::thread::panicking() { panic!("Canvas layer abandoned before retirement"); }
    }
}
