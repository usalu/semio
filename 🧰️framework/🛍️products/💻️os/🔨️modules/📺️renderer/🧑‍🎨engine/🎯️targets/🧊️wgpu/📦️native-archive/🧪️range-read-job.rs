//! 🧪️ Runs native response phases against a real fixture Source ledger.
use super::*;
use semio_framework_blob_folder::BlobFolder;
use semio_framework_job::{logical_now_us, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_replication_mutation::parse_address_text;
use semio_framework_value::RetainedCloneGrant;
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};

struct Folder(std::path::PathBuf);
impl Drop for Folder {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

const GRANT: RetainedCloneGrant = RetainedCloneGrant {
    maximum_items: 4096, maximum_copy_bytes: 4 << 20, maximum_capacity_bytes: 4 << 20,
    maximum_release_bytes: 4 << 20, maximum_depth: 64,
};

fn source(id: u64) -> OriginalJobFixtureCaller {
    let mut source = OriginalJobFixtureCaller::admit(OperationId(id), Generation(1), GRANT, logical_now_us, u64::MAX, 10_000_000);
    source.retain_dispatch().unwrap();
    source
}

#[test]
fn spends_one_original_receipt_per_physical_action_and_withdraws_body_on_revocation() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-read-job.json")).unwrap();
    let size = law["size"].as_u64().unwrap() as usize;
    let from = law["from"].as_u64().unwrap();
    let to = law["to"].as_u64().unwrap();
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("semio-range-job-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let folder = Folder(root.join(name));
    let stores: Vec<_> = law["sources"].as_array().unwrap().iter().enumerate()
        .map(|(index, _)| BlobFolder::at(folder.0.join(index.to_string()))).collect();
    let hash = parse_address_text(&stores[1].write_content(&vec![21; size]).unwrap()).unwrap();
    let file = ByteReference { root: hash, byte_size: size as u64 };
    let mut original = source(991);
    let mut foreign = source(992);
    let mut job = NativeRangeReadJob::empty();
    let opened = RefCell::new(Vec::new());
    let open = |index: usize, hash: &BlobAddress, extent: usize| {
        opened.borrow_mut().push(index);
        stores[index].open_exact(hash, extent)
    };

    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..GRANT };
    assert_eq!(original.bare_turn(denied, |cx| job.admit(file, from, to, stores.len(), || true, cx)).unwrap(), NativeRangeJobStep::Waiting);
    assert_eq!(original.bare_turn(GRANT, |cx| job.admit(file, from, to, stores.len(), || true, cx)).unwrap(), NativeRangeJobStep::Advanced);
    assert_eq!(job.completed_body().is_some(), law["bodyBeforeCopy"].as_bool().unwrap());
    assert!(foreign.bare_turn(GRANT, |cx| job.advance(|| true, &open, cx)).is_err());
    assert!(opened.borrow().is_empty());

    let mut close_read = false;
    let mut saw_allocation = false;
    for _ in 0..96 {
        let before_opens = opened.borrow().len();
        let (step, before, after, before_work, after_work) = original.bare_turn(GRANT, |cx| {
            let before = cx.retained_progress();
            let before_work = cx.original_work_units_spent();
            let step = if close_read { job.close_step(false, cx)? } else { job.advance(|| true, &open, cx)? };
            Ok((step, before, cx.retained_progress(), before_work, cx.original_work_units_spent()))
        }).unwrap();
        assert!(opened.borrow().len() <= before_opens + 1);
        saw_allocation |= !close_read && after.retained_capacity_bytes >= before.retained_capacity_bytes + (to - from) as usize;
        if step == NativeRangeJobStep::Ready { break; }
        if step == NativeRangeJobStep::Advanced { assert!(after_work > before_work || before != after); }
        close_read = step == NativeRangeJobStep::Retire;
        assert!(matches!(step, NativeRangeJobStep::Advanced | NativeRangeJobStep::Retire | NativeRangeJobStep::Waiting));
    }
    assert!(saw_allocation);
    let expected_opened: Vec<_> = law["opened"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect();
    assert_eq!(*opened.borrow(), expected_opened);
    assert_eq!(job.completed_body().is_some(), law["bodyAfterAcknowledgement"].as_bool().unwrap());
    assert!(job.completed_body().unwrap().matches(file, from, to));

    assert_eq!(original.bare_turn(GRANT, |cx| job.advance(|| false, &open, cx)).unwrap(), NativeRangeJobStep::Cancelled);
    assert_eq!(job.completed_body().is_some(), law["bodyAfterRevocation"].as_bool().unwrap());
    assert!(foreign.bare_turn(GRANT, |cx| job.close_step(true, cx)).is_err());
    for _ in 0..64 {
        if original.bare_turn(GRANT, |cx| job.close_step(true, cx)).unwrap() == NativeRangeJobStep::Empty { break; }
    }
    assert!(job.recipient.terminal_is_empty());
    assert!(job.handback.terminal_is_empty());
    original.retire(GRANT);
    foreign.retire(GRANT);
}
