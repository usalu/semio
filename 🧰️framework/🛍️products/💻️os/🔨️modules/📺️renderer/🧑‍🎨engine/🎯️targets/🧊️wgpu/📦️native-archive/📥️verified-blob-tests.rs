use super::*;
use semio_framework_blob_folder::BlobFolder;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
use semio_framework_replication_mutation::{parse_address_text, ByteTreeKind};
use std::sync::atomic::{AtomicU64, Ordering};

struct Folder(std::path::PathBuf);
impl Drop for Folder {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn exact_native_file_reaches_the_tree_verifier_under_its_source() {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("semio-native-range-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let folder = Folder(root.join(name));
    let store = BlobFolder::in_folder(&folder.0);
    let input = vec![21; 617];
    let hash = parse_address_text(&store.write_content(&input).unwrap()).unwrap();
    let link = ByteTreeLink { hash, kind: ByteTreeKind::Chunk { bytes: input.len() as u32 } };
    let grant = RetainedCloneGrant {
        maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 64,
    };
    let mut source = OriginalJobFixtureCaller::admit(OperationId(941), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 1_000_000);
    source.retain_dispatch().unwrap();
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(942), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 1_000_000);
    let mut file = store.open_exact(&hash, input.len()).unwrap();
    let mut slot = None;
    source.with_source_effect(grant, |effect| NativeBlobVerification::admit(link, &mut file, &mut slot, effect)).ok().unwrap().unwrap();
    assert!(file.is_none());
    let mut verification = slot.unwrap();
    assert!(foreign.with_source_effect(grant, |effect| verification.step(effect)).ok().unwrap().is_err());
    let mut ticks = 0;
    for _ in 0..16 {
        if verification.verified().is_some() { break; }
        source.with_source_effect(grant, |effect| verification.step(effect)).ok().unwrap().unwrap();
        ticks += 1;
    }
    assert_eq!(ticks, 9);
    assert_eq!(verification.verified().unwrap().verified().unwrap(), input.as_slice());
    let mut retirement = semio_framework_value::retirement::controlled::ControlledRetirement::retain(verification);
    for _ in 0..8 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| retirement.step(grant.maximum_copy_bytes, effect))
        }).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    source.retire(grant);
    foreign.retire(grant);
}
