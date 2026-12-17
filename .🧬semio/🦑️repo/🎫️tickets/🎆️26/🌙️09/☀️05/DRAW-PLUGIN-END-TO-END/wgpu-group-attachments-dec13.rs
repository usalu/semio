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

/// 🧷 Keeps the backing texture, view and uniform together.
pub(super) struct GroupScratch {
    pub spec: GroupScratchSpec,
    pub view: Option<gpu_device::TextureView>,
    pub texture: Option<gpu_device::Texture>,
    pub parameters: Option<gpu_device::Buffer>,
}

impl GroupScratch {
    /// 🪜 Create at most one GPU resource per call.
    fn prepare_step(&mut self, device: &gpu_device::Device) -> bool {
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

}

/// 🎟️ Owns one all-or-nothing reservation for the group targets and backdrop.
pub(super) struct GroupAttachments {
    targets: Vec<Option<super::PreparedGroupTarget>>,
    scratch: Option<GroupScratch>,
    target_spec: GroupScratchSpec,
    depth: usize,
    device: gpu_device::Device,
    _lease: gpu_device::AttachmentMemoryLease,
}

impl GroupAttachments {
    /// 🧮 Validates the exact packet footprint before acquiring the shared device charge.
    pub fn reserve(
        device: &gpu_device::Device,
        target_spec: GroupScratchSpec,
        demand: semio_ui_prepared::PreparedGroupDemand,
    ) -> Result<Option<Self>, String> {
        let limit = device.limits().max_texture_dimension_2d;
        let depth = usize::try_from(demand.peak_depth).map_err(|_| "group depth overflowed")?;
        if !(1..=usize::from(u8::MAX)).contains(&depth) {
            return Err("group attachment depth exceeds the draw contract".into());
        }
        let targets = target_spec.bytes(limit)?.checked_mul(demand.peak_depth)
            .ok_or("group target size overflowed")?;
        let scratch_spec = demand.scratch_extent.map(|(width, height)| GroupScratchSpec {
            width, height, format: target_spec.format,
        });
        if scratch_spec.is_some() != (demand.copies != 0)
            || scratch_spec.is_some_and(|spec| spec.width > target_spec.width || spec.height > target_spec.height)
        {
            return Err("group backdrop extent disagrees with the packet".into());
        }
        let scratch_bytes = scratch_spec.map(|spec| spec.bytes(limit)).transpose()?.unwrap_or(0);
        let bytes = targets.checked_add(scratch_bytes).ok_or("group attachment size overflowed")?;
        if bytes != demand.total_bytes {
            return Err("group attachment footprint disagrees with the packet".into());
        }
        let Some(reservation) = device.reserve_attachment_memory(bytes).map_err(|fault| format!("{fault:?}"))? else {
            device.poll(gpu_device::PollType::Poll).map_err(|fault| format!("{fault:?}"))?;
            return Ok(None);
        };
        let mut targets = Vec::new();
        targets.try_reserve_exact(depth).map_err(|_| "group target table allocation failed")?;
        Ok(Some(Self {
            targets,
            scratch: scratch_spec.map(|spec| GroupScratch { spec, view: None, texture: None, parameters: None }),
            target_spec,
            depth,
            device: device.clone(),
            _lease: reservation.into_lease(),
        }))
    }

    /// 🪜 Creates one depth target or one backdrop resource per call.
    pub fn prepare_step(&mut self) -> bool {
        if self.targets.len() < self.depth {
            let mut target = None;
            let GroupScratchSpec { width, height, format } = self.target_spec;
            super::PreparedGroupTarget::ensure(&self.device, &mut target, width, height, format);
            self.targets.push(target);
            return false;
        }
        self.scratch.as_mut().is_none_or(|scratch| scratch.prepare_step(&self.device))
    }

    /// 📐 Checks that the complete bundle still matches the issuing device and required extent.
    pub fn is_ready_for(
        &self,
        device: &gpu_device::Device,
        spec: GroupScratchSpec,
        demand: semio_ui_prepared::PreparedGroupDemand,
    ) -> bool {
        self.device.same_session(device)
            && self.target_spec == spec
            && self.depth as u64 >= demand.peak_depth
            && self.targets.len() == self.depth
            && demand.scratch_extent.is_none_or(|(width, height)| {
                self.scratch.as_ref().is_some_and(|scratch| {
                    scratch.spec.width >= width && scratch.spec.height >= height
                        && scratch.texture.is_some() && scratch.view.is_some() && scratch.parameters.is_some()
                })
            })
    }
    pub(super) fn targets(&self) -> &[Option<super::PreparedGroupTarget>] {
        &self.targets
    }

    /// 🧹 Releases at most one attachment owner on each closing turn.
    pub(super) fn retire_step(&mut self) -> bool {
        if self.targets.pop().is_some() {
            return false;
        }
        if self.scratch.take().is_some() {
            return false;
        }
        true
    }
}
