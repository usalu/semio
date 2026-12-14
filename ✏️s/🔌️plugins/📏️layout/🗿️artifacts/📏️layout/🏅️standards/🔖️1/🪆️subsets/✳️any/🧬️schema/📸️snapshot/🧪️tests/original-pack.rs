//! 🫴️ Layout Pack original receiver keeps admission under its real allocation grant.
use super::LayoutSnapshot;
use store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving;

#[test]
fn layout_original_pack_admission_refuses_an_unfunded_receiver() {
    let mut observer = |_| true;
    let native = semio_framework_value::NativeDecodeControl::new(1 << 20, &mut observer);
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 0, maximum_copy_bytes: 0, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 0 };
    assert!(LayoutSnapshot::original_pack_birth_demand().copy_bytes > 0);
    assert!(LayoutSnapshot::admit_original_pack(&[], protocol::PackLimits::default(), &native, grant).unwrap().is_none());
}
