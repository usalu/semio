use std::sync::atomic::{AtomicUsize, Ordering};

mod gpu_device {
    pub(super) use crate::{Device, attachment_memory_lease::AttachmentMemoryLease};
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[allow(dead_code)]
    pub enum TextureFormat { Rgba8UnormSrgb, Bgra8UnormSrgb, Rgba8Unorm }

    impl TextureFormat {
        pub fn remove_srgb_suffix(self) -> Self { Self::Rgba8Unorm }
    }

    pub struct Limits { pub max_texture_dimension_2d: u32 }
    pub enum PollType { Poll }
    pub struct Texture;
    pub struct TextureView;
    pub struct Buffer;
    pub enum TextureDimension { D2 }
    #[derive(Default)]
    pub enum TextureViewDimension { #[default] D2 }
    pub struct Extent3d { pub width: u32, pub height: u32, pub depth_or_array_layers: u32 }
    pub type TextureUsages = Usage;
    pub type BufferUsages = Usage;
    pub struct Usage;
    impl Usage {
        pub const COPY_DST: Self = Self;
        pub const TEXTURE_BINDING: Self = Self;
        pub const UNIFORM: Self = Self;
    }
    impl std::ops::BitOr for Usage {
        type Output = Self;
        fn bitor(self, _: Self) -> Self { self }
    }

    #[allow(dead_code)]
    pub struct TextureDescriptor<'a> {
        pub label: Option<&'a str>, pub size: Extent3d, pub mip_level_count: u32,
        pub sample_count: u32, pub dimension: TextureDimension, pub format: TextureFormat,
        pub usage: TextureUsages, pub view_formats: &'a [TextureFormat],
    }
    #[derive(Default)]
    #[allow(dead_code)]
    pub struct TextureViewDescriptor<'a> {
        pub label: Option<&'a str>, pub format: Option<TextureFormat>,
        pub dimension: Option<TextureViewDimension>,
    }
    #[allow(dead_code)]
    pub struct BufferDescriptor<'a> {
        pub label: Option<&'a str>, pub size: u64, pub usage: BufferUsages,
        pub mapped_at_creation: bool,
    }

    impl Texture {
        pub fn create_view(&self, _: &TextureViewDescriptor<'_>) -> TextureView { TextureView }
    }
}

impl Device {
    fn limits(&self) -> gpu_device::Limits { gpu_device::Limits { max_texture_dimension_2d: 100 } }
    fn same_session(&self, other: &Self) -> bool { Arc::ptr_eq(&self.session.0, &other.session.0) }
    fn poll(&self, _: gpu_device::PollType) -> Result<(), ResourceFault> { Ok(()) }
    fn create_texture(&self, descriptor: &gpu_device::TextureDescriptor<'_>) -> gpu_device::Texture {
        assert!(descriptor.size.width > 0 && descriptor.size.height > 0);
        assert_eq!(descriptor.size.depth_or_array_layers, 1);
        self.session.0.allocations.fetch_add(1, Ordering::Relaxed);
        gpu_device::Texture
    }
    fn create_buffer(&self, descriptor: &gpu_device::BufferDescriptor<'_>) -> gpu_device::Buffer {
        assert_eq!(descriptor.size, 16);
        self.session.0.allocations.fetch_add(1, Ordering::Relaxed);
        gpu_device::Buffer
    }
}

struct PreparedGroupTarget;
impl PreparedGroupTarget {
    fn ensure(device: &Device, target: &mut Option<Self>, _: u32, _: u32, _: gpu_device::TextureFormat) {
        device.session.0.allocations.fetch_add(1, Ordering::Relaxed);
        *target = Some(Self);
    }
}

const SPEC: attachments::GroupScratchSpec = attachments::GroupScratchSpec {
    width: 10, height: 20, format: gpu_device::TextureFormat::Rgba8UnormSrgb,
};

fn demand(depth: u64, scratch: Option<(u32, u32)>) -> semio_ui_prepared::PreparedGroupDemand {
    let scratch_bytes = scratch.map_or(0, |(w,h)| u64::from(w) * u64::from(h) * 4);
    let uniform_bytes = if scratch.is_some() { 16 } else { 0 };
    semio_ui_prepared::PreparedGroupDemand {
        peak_depth: depth, target_bytes: 800 * depth, scratch_bytes, uniform_bytes,
        header_bytes: 16 * depth, total_bytes: 816 * depth + scratch_bytes + uniform_bytes,
        copies: u64::from(scratch.is_some()), copy_bytes: scratch_bytes, scratch_extent: scratch,
    }
}

#[test]
fn full_bundle_admission_and_completion_retirement() {
    let device = Device::new();
    let clone = device.clone();
    let case = demand(2, Some((2, 5)));
    assert_eq!(case.total_bytes, 1688);
    device.configure_attachment_memory(2000).unwrap();
    let mut group = attachments::GroupAttachments::reserve(&device, SPEC, case).unwrap().unwrap();
    assert_eq!(device.session.0.allocations.load(Ordering::Relaxed), 0);
    assert!(!group.is_ready_for(&device, SPEC, case));
    assert!(attachments::GroupAttachments::reserve(&clone, SPEC, case).unwrap().is_none());
    assert_eq!(clone.attachment_memory_bytes(), 1688);
    for _ in 0..5 { assert!(!group.prepare_step()); }
    assert!(group.prepare_step());
    assert!(group.is_ready_for(&clone, SPEC, case));
    assert!(!group.is_ready_for(&Device::new(), SPEC, case));
    assert!(group.is_ready_for(&clone, SPEC, demand(1, Some((1, 4)))));
    assert!(!group.is_ready_for(&clone, SPEC, demand(1, Some((3, 4)))));
    for _ in 0..3 {
        assert!(!group.retire_step());
        assert_eq!(device.attachment_memory_bytes(), 1688);
    }
    assert!(group.retire_step());
    drop(group);
    assert!(attachments::GroupAttachments::reserve(&clone, SPEC, case).unwrap().is_none());
    clone.session.0.queue.complete_submissions();
    assert_eq!(clone.attachment_memory_bytes(), 0);
    assert!(attachments::GroupAttachments::reserve(&clone, SPEC, case).unwrap().is_some());
}

#[test]
fn malformed_and_oversized_packets_cannot_allocate_or_charge() {
    let device = Device::new();
    device.configure_attachment_memory(2000).unwrap();
    let normal = demand(1, None);
    let case = demand(2, Some((2, 5)));
    for item in [
        demand(0, None), demand(256, None), demand(1, Some((11, 5))),
        demand(1, Some((0, 5))), demand(3, None),
        semio_ui_prepared::PreparedGroupDemand { copies: 0, ..case },
        semio_ui_prepared::PreparedGroupDemand { total_bytes: case.total_bytes - 1, ..case },
    ] {
        assert!(attachments::GroupAttachments::reserve(&device, SPEC, item).is_err());
    }
    assert_eq!(device.attachment_memory_bytes(), 0);
    assert_eq!(device.session.0.allocations.load(Ordering::Relaxed), 0);
    let mut group = attachments::GroupAttachments::reserve(&device, SPEC, normal).unwrap().unwrap();
    assert!(!group.prepare_step());
    assert!(group.prepare_step());
    assert_eq!(device.session.0.allocations.load(Ordering::Relaxed), 1);
}
