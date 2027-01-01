//! 🧪️ Exact repeated leaf reads and descriptor retirement under real Source turns.
use super::*;
use semio_framework_blob_folder::BlobFolder;
use semio_framework_job::{close_original_effect_step, close_original_source_effect_step, logical_now_us, Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
use semio_framework_replication_mutation::{address_text, ByteTreeWriter};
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

fn test_folder() -> Folder {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("semio-range-driver-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    Folder(root.join(name))
}

fn caller(id: u64) -> OriginalJobFixtureCaller {
    let mut source = OriginalJobFixtureCaller::admit(OperationId(id), Generation(1), GRANT, logical_now_us, u64::MAX, 10_000_000);
    source.retain_dispatch().unwrap();
    source
}

fn close_step(driver: &mut NativeRangeReadDriver, source: &mut OriginalJobFixtureCaller, cancel: bool) -> bool {
    let body = GRANT.maximum_copy_bytes;
    let Some((demand, _)) = driver.retirement_quote(body, cancel).unwrap() else { return false; };
    source.bare_turn(GRANT, |cx| {
        close_original_source_effect_step(cx, demand, |effect| driver.retire_step(body, cancel, effect))
    }).unwrap();
    true
}

#[test]
fn each_frontier_occurrence_retires_before_the_next_equal_hash_is_opened() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-read-driver.json")).unwrap();
    let size = law["chunkBytes"].as_u64().unwrap() as usize;
    let from = law["from"].as_u64().unwrap();
    let to = law["to"].as_u64().unwrap();
    let page: Vec<_> = (0..size).map(|i| ((i * 31 + 17) % 251) as u8).collect();
    let folder = test_folder();
    let store = BlobFolder::in_folder(&folder.0);
    let mut store_blob = |hash, bytes: Vec<u8>| {
        assert_eq!(store.write_content(&bytes).unwrap(), address_text(&hash));
    };
    let mut writer = ByteTreeWriter::default();
    writer.push(&page, &mut store_blob).unwrap();
    writer.push(&page, &mut store_blob).unwrap();
    let file = writer.finish(&mut store_blob).unwrap();
    assert_eq!(address_text(&file.root), law["opened"][0].as_str().unwrap());
    let mut driver = NativeRangeReadDriver::empty();
    let mut source = caller(981);
    source.with_source_effect(GRANT, |effect| driver.admit(file, from, to, 1, effect)).ok().unwrap().unwrap();
    let opened = RefCell::new(Vec::new());
    let open = |index: usize, hash: &BlobAddress, extent: usize| {
        assert_eq!(index, 0);
        opened.borrow_mut().push(address_text(hash));
        store.open_exact(hash, extent)
    };
    let mut retired = 0;
    for _ in 0..2048 {
        if driver.action() == NativeRangeReadAction::Complete { break; }
        if close_step(&mut driver, &mut source, false) {
            if driver.action() == NativeRangeReadAction::AdmitProbe || driver.action() == NativeRangeReadAction::Complete {
                retired += 1;
            }
        } else {
            assert_eq!(opened.borrow().len(), retired + (matches!(
                driver.action(), NativeRangeReadAction::AdmitVerifier | NativeRangeReadAction::Verify | NativeRangeReadAction::Collect
            ) as usize));
            assert!(driver.work_quote().unwrap().is_some());
            source.with_source_effect(GRANT, |effect| driver.work_step(|| true, &open, effect)).ok().unwrap().unwrap();
        }
    }
    assert_eq!(driver.action(), NativeRangeReadAction::Complete);
    let expected_opened: Vec<_> = law["opened"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
    assert_eq!(*opened.borrow(), expected_opened);
    assert_eq!(retired, expected_opened.len());
    let mut handback = None;
    source.with_source_effect(GRANT, |effect| driver.take_handback(|| false, &mut handback, effect)).ok().unwrap().unwrap();
    assert!(handback.is_none());
    source.with_source_effect(GRANT, |effect| driver.take_handback(|| true, &mut handback, effect)).ok().unwrap().unwrap();
    assert_eq!(driver.action(), NativeRangeReadAction::Terminal);
    let mut handback = handback.unwrap();
    {
        let owner = &mut handback;
        let part = source.with_source_effect(GRANT, move |effect| owner.prepare(effect)).ok().unwrap().unwrap().unwrap();
        let data = [page.as_slice(), page.as_slice()].concat();
        let output = part.bytes().unwrap();
        assert_eq!(output, &data[from as usize..to as usize]);
        let mut writer = ByteTreeWriter::default();
        writer.push(output, &mut |_, _| {}).unwrap();
        let receipt = writer.finish(&mut |_, _| {}).unwrap();
        assert_eq!(address_text(&receipt.root), law["outputHash"].as_str().unwrap());
    }
    let body = GRANT.maximum_copy_bytes;
    let mut retirement = ControlledRetirement::retain(handback);
    for _ in 0..16 {
        if retirement.terminal_is_empty() { break; }
        let demand = retirement.next_demand(body).unwrap();
        source.bare_turn(GRANT, |cx| {
            close_original_effect_step(cx, demand, |effect| retirement.step(body, effect))
        }).unwrap();
    }
    assert!(retirement.terminal_is_empty());
    source.retire(GRANT);
}

#[test]
fn cancellation_after_open_never_admits_the_descriptor_or_yields_handback() {
    let folder = test_folder();
    let store = BlobFolder::in_folder(&folder.0);
    let hash = semio_framework_replication_mutation::parse_address_text(&store.write_content(&[37; 23]).unwrap()).unwrap();
    let file = ByteReference { root: hash, byte_size: 23 };
    let mut driver = NativeRangeReadDriver::empty();
    let mut source = caller(982);
    source.with_source_effect(GRANT, |effect| driver.admit(file, 0, 23, 1, effect)).ok().unwrap().unwrap();
    let open = |_: usize, hash: &BlobAddress, extent: usize| store.open_exact(hash, extent);
    for _ in 0..2 {
        source.with_source_effect(GRANT, |effect| driver.work_step(|| true, &open, effect)).ok().unwrap().unwrap();
    }
    assert_eq!(driver.action(), NativeRangeReadAction::AdmitVerifier);
    assert!(close_step(&mut driver, &mut source, true));
    assert_eq!(driver.action(), NativeRangeReadAction::Terminal);
    assert_eq!(source.with_source_effect(GRANT, |effect| driver.work_step(|| true, &open, effect)).ok().unwrap().unwrap(), RetainedCloneProgress::default());
    for _ in 0..16 {
        if !close_step(&mut driver, &mut source, false) { break; }
    }
    assert!(driver.retirement_quote(GRANT.maximum_copy_bytes, false).unwrap().is_none());
    assert!(driver.probe.terminal_is_empty());
    assert!(driver.collector.terminal_is_empty());
    source.retire(GRANT);
}
