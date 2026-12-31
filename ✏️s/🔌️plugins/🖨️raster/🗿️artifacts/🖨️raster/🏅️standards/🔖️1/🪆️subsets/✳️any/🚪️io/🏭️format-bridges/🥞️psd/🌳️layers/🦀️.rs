//! 🌳️ Projects validated Photoshop layer order into Raster's native insertion order.
use super::{extent, RasterPsdImportError, MAX_DEPTH, RASTER_PSD_MAXIMUM_EDITABLE_RECORDS};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_raster_raster_model::{
    RasterBlendMode, RasterCanvas, RasterLayerMask, RasterLayerNode, RasterTransform,
    RASTER_MAXIMUM_COORDINATE, RASTER_OWNED_FIELD_BYTES,
};
use semio_s_artifact_raster_raster_mutations::{CreateLayer, RasterMutation};
use semio_s_artifact_stdio_psd::PsdRect;
use semio_s_artifact_stdio_psd_document_pixels::{PsdLayerKind, PsdPixelBlend, PsdSemanticLayer};
use std::mem::size_of;

/// 🧭️ A validated PSD layer record kind in its original source order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub enum RasterPsdLayerEvent {
    Pixel,
    GroupStart,
    GroupEnd,
}

/// 📍️ One native layer insertion, with the original record index identifying its parent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_value::RetireOwned)]
pub struct RasterPsdLayerPlacement {
    pub ordinal: usize,
    pub parent: Option<usize>,
    pub index: usize,
    pub kind: RasterPsdLayerEvent,
}

/// 🪪️ A caller-owned insertion that could not be consumed.
pub struct RasterPsdLayerInsertionRefusal {
    pub parent: Option<(usize, String)>,
    pub layer: Box<RasterLayerNode>,
}

impl RasterPsdLayerPlacement {
    /// 📦️ Moves an already paid layer and proven parent binding into the normal Raster mutation.
    pub fn into_create_layer(self, parent: Option<(usize, String)>, layer: Box<RasterLayerNode>)
        -> Result<RasterMutation, RasterPsdLayerInsertionRefusal>
    {
        let compatible = match (self.kind, layer.as_ref()) {
            (RasterPsdLayerEvent::Pixel, RasterLayerNode::Pixel { .. }) => true,
            (RasterPsdLayerEvent::GroupStart, RasterLayerNode::Group { children, .. }) => children.is_empty(),
            _ => false,
        };
        if !compatible || parent.as_ref().map(|(ordinal, _)| *ordinal) != self.parent {
            return Err(RasterPsdLayerInsertionRefusal { parent, layer });
        }
        Ok(RasterMutation::CreateLayer(CreateLayer { parent_id: parent.map(|(_, id)| id), index: self.index, layer }))
    }
}

/// 🚫️ Refusal before an event becomes part of the private projected insertion stream.
#[derive(Debug)]
pub enum RasterPsdLayerProjectionError {
    Extent,
    Order,
    Topology,
    Stopped,
    Authority(ValueError),
}

impl From<ValueError> for RasterPsdLayerProjectionError {
    fn from(error: ValueError) -> Self {
        Self::Authority(error)
    }
}

/// 🧵️ Reads the validated bottom-up records backwards to emit each reached parent before its children.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdLayerProjection {
    parents: [usize; MAX_DEPTH],
    depth: usize,
    remaining: usize,
    root_index: usize,
    stopped: bool,
}

impl RasterPsdLayerProjection {
    /// 🗺️ Places new imported roots above existing roots without scanning the existing tree.
    pub fn new(records: usize, root_index: usize) -> Result<Self, RasterPsdLayerProjectionError> {
        if records == 0 || records > RASTER_PSD_MAXIMUM_EDITABLE_RECORDS || root_index.checked_add(records).is_none() {
            return Err(RasterPsdLayerProjectionError::Extent);
        }
        Ok(Self { parents: [0; MAX_DEPTH], depth: 0, remaining: records, root_index, stopped: false })
    }

    /// 🔢️ The next source ordinal that can advance the projection.
    pub fn next_ordinal(&self) -> Option<usize> {
        if self.stopped { None } else { self.remaining.checked_sub(1) }
    }

    /// ✅️ All validated records have been visited and their nested groups are closed.
    pub fn is_complete(&self) -> bool {
        !self.stopped && self.remaining == 0 && self.depth == 0
    }

    /// ⏱️ Places one paid source record, advancing no state on a short grant.
    pub fn advance(&mut self, ordinal: usize, kind: RasterPsdLayerEvent, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<Option<(Option<RasterPsdLayerPlacement>, RetainedCloneProgress)>, RasterPsdLayerProjectionError>
    {
        if self.stopped {
            return Err(RasterPsdLayerProjectionError::Stopped);
        }
        if self.next_ordinal() != Some(ordinal) {
            return Err(RasterPsdLayerProjectionError::Order);
        }
        let next_depth = match kind {
            RasterPsdLayerEvent::Pixel => self.depth,
            RasterPsdLayerEvent::GroupStart if self.depth < self.parents.len() => self.depth + 1,
            RasterPsdLayerEvent::GroupEnd if self.depth > 0 => self.depth - 1,
            _ => return Err(RasterPsdLayerProjectionError::Topology),
        };
        if next_depth > ordinal {
            return Err(RasterPsdLayerProjectionError::Topology);
        }
        let copied_bytes = size_of::<RasterPsdLayerPlacement>() + 3 * size_of::<usize>();
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_copy_bytes < copied_bytes || grant.maximum_depth < 2 || !effect.performed(1)? {
            return Ok(None);
        }
        let parent = self.depth.checked_sub(1).map(|index| self.parents[index]);
        let placement = (kind != RasterPsdLayerEvent::GroupEnd).then_some(RasterPsdLayerPlacement {
            ordinal, parent, index: if parent.is_some() { 0 } else { self.root_index }, kind,
        });
        if kind == RasterPsdLayerEvent::GroupStart {
            self.parents[self.depth] = ordinal;
        }
        self.depth = next_depth;
        self.remaining = ordinal;
        Ok(Some((placement, RetainedCloneProgress { copied_items: 1, copied_bytes, ..Default::default() })))
    }

    /// 🛑️ Cancels private ordering without advancing another source record.
    pub fn cancel(&mut self) {
        self.stopped = true;
    }
}

/// 📐️ Converts PSD image-space bounds to Raster's canvas-space layer center.
pub fn raster_psd_pixel_frame(canvas: RasterCanvas, rect: PsdRect) -> Result<(u32, u32, RasterTransform), RasterPsdImportError> {
    let (width, height, _) = extent(rect)?;
    let left = canvas.x + f64::from(rect.left);
    let right = canvas.x + f64::from(rect.right);
    let top = canvas.y + f64::from(rect.top);
    let bottom = canvas.y + f64::from(rect.bottom);
    if [left, right, top, bottom].iter().any(|value| !value.is_finite() || value.abs() > RASTER_MAXIMUM_COORDINATE) {
        return Err(RasterPsdImportError::Limit);
    }
    let transform = RasterTransform { x: (left + right) / 2.0, y: (top + bottom) / 2.0, ..RasterTransform::default() };
    Ok((width as u32, height as u32, transform))
}

/// 🏷️ Already retained layer identity, display name, parent identity and native image keys.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdLayerNames {
    pub id: String,
    pub name: String,
    pub parent: Option<(usize, String)>,
    pub image: Option<String>,
    pub mask: Option<String>,
}

/// 🚫️ Refusal before the private native layer is inserted into the transaction.
#[derive(Debug)]
pub enum RasterPsdLayerBuildError {
    Identity,
    Geometry(RasterPsdImportError),
    Occupied,
    Stopped,
    Authority(ValueError),
}

impl From<ValueError> for RasterPsdLayerBuildError {
    fn from(error: ValueError) -> Self {
        Self::Authority(error)
    }
}

/// 🧱️ Builds one native create-layer row from a validated event and paid identities.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdLayerWork {
    placement: RasterPsdLayerPlacement,
    names: Option<RasterPsdLayerNames>,
    frame: Option<(u32, u32, RasterTransform)>,
    visible: bool,
    opacity: u8,
    blend: RasterBlendMode,
    mask_enabled: Option<bool>,
    stopped: bool,
}

impl RasterPsdLayerWork {
    /// 📐️ Connects the event's signed rectangle and mask state with its exact layer placement.
    pub fn new(
        event: &PsdSemanticLayer,
        placement: RasterPsdLayerPlacement,
        canvas: RasterCanvas,
        names: RasterPsdLayerNames,
    ) -> Result<Self, (RasterPsdLayerBuildError, RasterPsdLayerNames)> {
        let kind = match event.kind() {
            PsdLayerKind::Pixel => RasterPsdLayerEvent::Pixel,
            PsdLayerKind::GroupStart => RasterPsdLayerEvent::GroupStart,
            PsdLayerKind::GroupEnd => RasterPsdLayerEvent::GroupEnd,
        };
        let pixel = kind == RasterPsdLayerEvent::Pixel;
        let mask_enabled = event.mask().map(|mask| !mask.disabled);
        let id_fields = [Some(names.id.as_str()), names.parent.as_ref().map(|(_, id)| id.as_str()), names.image.as_deref(), names.mask.as_deref()];
        if kind == RasterPsdLayerEvent::GroupEnd || event.index() != placement.ordinal || kind != placement.kind
            || names.parent.as_ref().map(|(ordinal, _)| *ordinal) != placement.parent
            || names.image.is_some() != pixel || names.mask.is_some() != mask_enabled.is_some()
            || !pixel && mask_enabled.is_some() || names.name.len() > RASTER_OWNED_FIELD_BYTES
            || id_fields.into_iter().flatten().any(|id| id.is_empty() || id.len() > RASTER_OWNED_FIELD_BYTES)
        {
            return Err((RasterPsdLayerBuildError::Identity, names));
        }
        let frame = if pixel {
            match raster_psd_pixel_frame(canvas, event.rect()) {
                Ok(frame) => Some(frame),
                Err(error) => return Err((RasterPsdLayerBuildError::Geometry(error), names)),
            }
        } else {
            None
        };
        Ok(Self { placement, names: Some(names), frame, visible: event.visible(), opacity: event.opacity(), blend: match event.blend() { PsdPixelBlend::Normal => RasterBlendMode::Normal, PsdPixelBlend::Multiply => RasterBlendMode::Multiply, PsdPixelBlend::Screen => RasterBlendMode::Screen }, mask_enabled, stopped: false })
    }

    /// ⛽️ Quotes the one layer box and the already paid fields moving into it.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.stopped || self.names.is_none() {
            return RetirementDemand::default();
        }
        RetirementDemand {
            copy_bytes: size_of::<RasterPsdLayerNames>() + size_of::<RasterLayerNode>() + size_of::<RasterMutation>(),
            capacity_bytes: size_of::<RasterLayerNode>(), depth: 2, ..Default::default()
        }
    }

    /// 📤️ Moves one layer into a vacant private transaction slot without duplicating text or assets.
    pub fn advance(&mut self, output: &mut Option<RasterMutation>, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<RetainedCloneProgress, RasterPsdLayerBuildError>
    {
        if self.stopped || self.names.is_none() {
            return Err(RasterPsdLayerBuildError::Stopped);
        }
        if output.is_some() {
            return Err(RasterPsdLayerBuildError::Occupied);
        }
        let demand = self.next_demand();
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand)
            || effect.actual().is_some() || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        let RasterPsdLayerNames { id, name, parent, image, mask } = self.names.take().expect("checked private Photoshop names");
        let layer = if let Some((width, height, transform)) = self.frame.take() {
            let mask = mask.zip(self.mask_enabled).map(|(key, enabled)| RasterLayerMask {
                enabled, linked: true, invert: false, width: Some(width), height: Some(height),
                image_key: Some(key), transform: RasterTransform::default()
            });
            RasterLayerNode::Pixel {
                id, name, visible: self.visible, locked: false, clipping: false, alpha_locked: false,
                opacity: f32::from(self.opacity) / 255.0, blend_mode: self.blend, transform, mask,
                width: Some(width), height: Some(height), image_key: image, content: None, style: None
            }
        } else {
            RasterLayerNode::Group {
                id, name, visible: self.visible, locked: false, clipping: false, opacity: f32::from(self.opacity) / 255.0,
                blend_mode: RasterBlendMode::Normal, transform: RasterTransform::default(),
                mask: None, children: Vec::new(), style: None
            }
        };
        *output = Some(RasterMutation::CreateLayer(CreateLayer {
            parent_id: parent.map(|(_, id)| id), index: self.placement.index, layer: Box::new(layer)
        }));
        *effect.actual() = Some(demand.capacity_bytes);
        Ok(RetainedCloneProgress {
            copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: demand.capacity_bytes, ..Default::default()
        })
    }

    /// 🛑️ Keeps paid but unpublished names available to retire.
    pub fn cancel(&mut self) {
        self.stopped = true;
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
