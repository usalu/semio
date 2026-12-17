//! 🎟️ Incremental ownership for the copied group backdrop and closure parameters.
use super::gpu_device;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct GroupScratchSpec {
    pub width: u32,
    pub height: u32,
    pub format: gpu_device::TextureFormat,
}

impl GroupScratchSpec {
    fn bytes(self, max_dimension: u32) -> Result<u64, &'static str> {
        if self.width == 0 || self.height == 0 || self.width > max_dimension || self.height > max_dimension {
            return Err("group scratch extent exceeds device limits");
        }
        if !matches!(self.format, gpu_device::TextureFormat::Rgba8UnormSrgb | gpu_device::TextureFormat::Bgra8UnormSrgb) {
            return Err("group scratch format is unsupported");
        }
        u64::from(self.width).checked_mul(u64::from(self.height)).and_then(|n| n.checked_mul(4)).and_then(|n| n.checked_add(16)).ok_or("group scratch size overflowed")
    }
}

/// 🧷 Texture, view and uniform are dropped before the issuing session's lease.
pub(super) struct GroupScratch {
    pub spec: GroupScratchSpec,
    pub view: Option<gpu_device::TextureView>,
    pub texture: Option<gpu_device::Texture>,
    pub parameters: Option<gpu_device::Buffer>,
    device: gpu_device::Device,
    _lease: gpu_device::AttachmentMemoryLease,
}

impl GroupScratch {
    /// 🎫 Reserve the physical footprint before allocating; None is retryable pressure.
    pub fn reserve(device: &gpu_device::Device, spec: GroupScratchSpec) -> Result<Option<Self>, String> {
        let bytes = spec.bytes(device.limits().max_texture_dimension_2d).map_err(str::to_owned)?;
        let Some(reservation) = device.reserve_attachment_memory(bytes).map_err(|error| error.to_string())? else {
            device.poll(gpu_device::PollType::Poll).map_err(|error| error.to_string())?;
            return Ok(None);
        };
        Ok(Some(Self { spec, view: None, texture: None, parameters: None, device: device.clone(), _lease: reservation.into_lease() }))
    }

    /// 🪜 Create at most one GPU resource per call.
    pub fn prepare_step(&mut self) -> bool {
        let device = &self.device;
        if self.texture.is_none() {
            let raw = self.spec.format.remove_srgb_suffix();
            self.texture = Some(device.create_texture(&gpu_device::TextureDescriptor {
                label: Some("prepared_group_backdrop"),
                size: gpu_device::Extent3d { width: self.spec.width, height: self.spec.height, depth_or_array_layers: 1 },
                mip_level_count: 1, sample_count: 1, dimension: gpu_device::TextureDimension::D2,
                format: raw, usage: gpu_device::TextureUsages::COPY_DST | gpu_device::TextureUsages::TEXTURE_BINDING,
                view_formats: &[self.spec.format, raw],
            }));
            return false;
        }
        if self.view.is_none() {
            self.view = Some(self.texture.as_ref().unwrap().create_view(&gpu_device::TextureViewDescriptor {
                label: Some("prepared_group_backdrop_view"), format: Some(self.spec.format), dimension: Some(gpu_device::TextureViewDimension::D2), ..Default::default()
            }));
            return false;
        }
        if self.parameters.is_none() {
            self.parameters = Some(device.create_buffer(&gpu_device::BufferDescriptor {
                label: Some("prepared_group_blend_parameters"), size: 16,
                usage: gpu_device::BufferUsages::UNIFORM | gpu_device::BufferUsages::COPY_DST, mapped_at_creation: false,
            }));
            return false;
        }
        true
    }

    pub fn is_ready_for(&self, device: &gpu_device::Device, spec: GroupScratchSpec) -> bool {
        self.device.same_session(device) && self.spec == spec && self.texture.is_some() && self.view.is_some() && self.parameters.is_some()
    }
}

/// 🫥️ Owns the depth targets and their issuing session's completion-retired charge.
pub(super) struct GroupTargetPool {
    pub targets: Vec<Option<super::PreparedGroupTarget>>,
    width: u32,
    height: u32,
    format: gpu_device::TextureFormat,
    depth: usize,
    device: gpu_device::Device,
    _lease: gpu_device::AttachmentMemoryLease,
}

impl GroupTargetPool {
    pub fn reserve(device: &gpu_device::Device, width: u32, height: u32, format: gpu_device::TextureFormat, depth: usize) -> Result<Option<Self>, String> {
        let spec = GroupScratchSpec { width, height, format };
        let target_bytes = spec.bytes(device.limits().max_texture_dimension_2d).map_err(str::to_owned)?;
        let bytes = target_bytes.checked_mul(u64::try_from(depth).map_err(|_| "group depth overflowed")?).ok_or("group target size overflowed")?;
        if depth == 0 { return Err("group target depth must be nonzero".into()); }
        let Some(reservation) = device.reserve_attachment_memory(bytes).map_err(|error| error.to_string())? else {
            device.poll(gpu_device::PollType::Poll).map_err(|error| error.to_string())?;
            return Ok(None);
        };
        Ok(Some(Self { targets: Vec::new(), width, height, format, depth, device: device.clone(), _lease: reservation.into_lease() }))
    }

    /// 🪜 Create at most one depth target per scheduling turn.
    pub fn prepare_step(&mut self) -> Result<bool, String> {
        if self.targets.len() == self.depth { return Ok(true); }
        self.targets.try_reserve_exact(1).map_err(|_| "group target table allocation failed")?;
        let mut target = None;
        super::PreparedGroupTarget::ensure(&self.device, &mut target, self.width, self.height, self.format);
        self.targets.push(target);
        Ok(false)
    }

    pub fn is_ready_for(&self, device: &gpu_device::Device, width: u32, height: u32, format: gpu_device::TextureFormat, depth: usize) -> bool {
        self.device.same_session(device) && self.width == width && self.height == height && self.format == format && self.depth >= depth && self.targets.len() == self.depth
    }
}

/// 🎨 Close a Canvas group against its actual admitted parent and submit immediately.
#[allow(clippy::too_many_arguments, reason = "the executor owns each independent GPU boundary")]
pub(super) fn close_canvas_group(
    device: &gpu_device::Device,
    queue: &gpu_device::Queue,
    pipelines: &super::UiPipelines,
    packet: &super::PreparedRenderPacket,
    pool: &GroupTargetPool,
    scratch: Option<&GroupScratch>,
    layout: &gpu_device::BindGroupLayout,
    pipeline: &gpu_device::RenderPipeline,
    composite: &super::PreparedCompositeTarget,
    group: semio_ui_draw_contract::GroupAlpha,
    level: usize,
    width: u32,
    height: u32,
    scale: f32,
    format: gpu_device::TextureFormat,
) -> Result<(), String> {
    if group.composite_space != semio_ui_draw_contract::GroupCompositeSpace::CanvasSrgb || usize::from(group.depth) != level + 1 { return Err("Canvas group scope was stale".into()); }
    let cut = packet.group_cut.ok_or("Canvas group physical cut was missing")?;
    let demand = packet.group_demand.ok_or("Canvas group demand was missing")?;
    if cut.config.width != width || cut.config.height != height || cut.scale.to_bits() != scale.to_bits()
        || !pool.is_ready_for(device, width, height, format, usize::try_from(demand.peak_depth).map_err(|_| "group depth overflowed")?)
        || level >= usize::try_from(demand.peak_depth).map_err(|_| "group depth overflowed")?
    { return Err("Canvas group admission is stale".into()); }
    let source = pool.targets.get(level).and_then(Option::as_ref).ok_or("Canvas group target was missing")?;
    let r = group.bounds;
    let x = ((r.x as f32 * scale) as u32).min(width);
    let y = ((r.y as f32 * scale) as u32).min(height);
    let rw = if r.w == 0 { 0 } else { ((r.w as f32 * scale).round() as u32).max(1) };
    let rh = if r.h == 0 { 0 } else { ((r.h as f32 * scale).round() as u32).max(1) };
    let w = x.saturating_add(rw).min(width) - x;
    let h = y.saturating_add(rh).min(height) - y;
    if w == 0 || h == 0 { return Ok(()); }
    let (sw, sh) = demand.scratch_extent.ok_or("Canvas group scratch demand was missing")?;
    let scratch = scratch.ok_or("Canvas group scratch lease was missing")?;
    if !scratch.is_ready_for(device, GroupScratchSpec { width: sw, height: sh, format }) { return Err("Canvas group scratch admission is stale".into()); }
    let (parent_texture, parent_view) = match level.checked_sub(1) {
        Some(parent) => {
            let parent = pool.targets.get(parent).and_then(Option::as_ref).ok_or("Canvas group parent was missing")?;
            (&parent.texture, &parent.view)
        }
        None => (&composite.texture, composite.view()),
    };
    let physical = semio_ui_draw_contract::ScissorRect { x, y, w, h };
    let mut encoder = device.create_command_encoder(&gpu_device::CommandEncoderDescriptor { label: Some("prepared_canvas_group_end") });
    pipelines.encode_prepared_group_blend(device, queue, &mut encoder, source, parent_texture, parent_view,
        scratch.texture.as_ref().ok_or("Canvas group scratch texture was missing")?,
        scratch.view.as_ref().ok_or("Canvas group scratch view was missing")?, layout, pipeline,
        scratch.parameters.as_ref().ok_or("Canvas group scratch uniform was missing")?, physical, [sw, sh], group.alpha, group.blend as u32).map_err(str::to_owned)?;
    queue.submit(encoder.finish()).map_err(|error| error.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn footprint_checks_dimensions_format_and_overflow() {
        let spec = GroupScratchSpec { width: 10, height: 20, format: gpu_device::TextureFormat::Rgba8UnormSrgb };
        assert_eq!(spec.bytes(20), Ok(816));
        assert!(GroupScratchSpec { width: 0, ..spec }.bytes(20).is_err());
        assert!(spec.bytes(19).is_err());
        assert!(GroupScratchSpec { format: gpu_device::TextureFormat::Rgba16Float, ..spec }.bytes(20).is_err());
        assert!(GroupScratchSpec { width: u32::MAX, height: u32::MAX, ..spec }.bytes(u32::MAX).is_err());
    }
}
