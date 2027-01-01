//! 🧪️ Exact native source lookup with one funded open per step.
use super::*;
use semio_framework_blob_folder::BlobFolder;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
use semio_framework_replication_mutation::{parse_address_text, ByteReference};
use std::cell::RefCell;
use std::sync::atomic::{AtomicU64, Ordering};

struct Folder(std::path::PathBuf);
impl Drop for Folder {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn source_cursor_probes_only_the_scoped_exact_link() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🧪️range-source-probe.json")).unwrap();
    let size = law["size"].as_u64().unwrap() as usize;
    let input = vec![21; size];
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = format!("semio-range-probe-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let root = std::env::var_os("SEMIO_TEST_TEMP_DIR").map(Into::into).unwrap_or_else(std::env::temp_dir);
    let folder = Folder(root.join(name));
    let stores: Vec<_> = law["sources"].as_array().unwrap().iter().enumerate()
        .map(|(index, _)| BlobFolder::at(folder.0.join(index.to_string()))).collect();
    let hash = parse_address_text(&stores[2].write_content(&input).unwrap()).unwrap();
    let malformed = stores[1].path(&hash);
    std::fs::create_dir_all(malformed.parent().unwrap()).unwrap();
    std::fs::write(&malformed, [21]).unwrap();
    let grant = RetainedCloneGrant {
        maximum_items: 4096, maximum_copy_bytes: 4 << 20, maximum_capacity_bytes: 4 << 20,
        maximum_release_bytes: 4 << 20, maximum_depth: 64,
    };
    let mut source = OriginalJobFixtureCaller::admit(OperationId(971), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 10_000_000);
    source.retain_dispatch().unwrap();
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(972), Generation(1), grant, semio_framework_job::logical_now_us, u64::MAX, 10_000_000);
    let mut collector = None;
    let file = ByteReference { root: hash, byte_size: size as u64 };
    source.with_source_effect(grant, |effect| NativeRangeCollector::admit(file, 0, size as u64, &mut collector, effect)).ok().unwrap().unwrap();
    let collector = collector.unwrap();
    let mut probe = None;
    source.with_source_effect(grant, |effect| NativeRangeSourceProbe::admit(&collector, stores.len(), &mut probe, effect)).ok().unwrap().unwrap();
    let mut probe = probe.unwrap();
    let opened = RefCell::new(Vec::new());
    let open = |index: usize, address: &BlobAddress, length: usize| {
        assert_eq!((*address, length), (hash, size));
        opened.borrow_mut().push(index);
        stores[index].open_exact(address, length)
    };
    let mut verification = None;
    let denied = RetainedCloneGrant { maximum_copy_bytes: 0, ..grant };
    for row in law["events"].as_array().unwrap() {
        match row["action"].as_str().unwrap() {
            "foreign" => assert!(foreign.with_source_effect(grant, |effect|
                probe.open_next(&collector, || true, &open, effect)).ok().unwrap().is_err()),
            "denied" => {
                if let Ok(result) = source.with_source_effect(denied, |effect| probe.open_next(&collector, || true, &open, effect)) {
                    assert_eq!(result.unwrap(), RetainedCloneProgress::default());
                }
            }
            "revoked-open" => assert_eq!(source.with_source_effect(grant, |effect|
                probe.open_next(&collector, || false, &open, effect)).ok().unwrap().unwrap(), RetainedCloneProgress::default()),
            "open" => { source.with_source_effect(grant, |effect|
                probe.open_next(&collector, || true, &open, effect)).ok().unwrap().unwrap(); }
            "revoked-admit" => assert_eq!(source.with_source_effect(grant, |effect|
                probe.admit_verifier(&collector, || false, &mut verification, effect)).ok().unwrap().unwrap(), RetainedCloneProgress::default()),
            "admit" => { source.with_source_effect(grant, |effect|
                probe.admit_verifier(&collector, || true, &mut verification, effect)).ok().unwrap().unwrap(); }
            _ => panic!("unknown native source probe event"),
        }
        let expected: Vec<_> = row["opened"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap() as usize).collect();
        assert_eq!(*opened.borrow(), expected);
        assert_eq!(probe.had_open_error(), row["openError"].as_bool().unwrap());
        assert_eq!(verification.is_some(), row["verifier"].as_bool().unwrap());
        assert_eq!(format!("{:?}", probe.state()), row["state"].as_str().unwrap());
    }
    let mut verification = verification.unwrap();
    for _ in 0..16 {
        if verification.verified().is_some() { break; }
        source.with_source_effect(grant, |effect| verification.step(effect)).ok().unwrap().unwrap();
    }
    assert_eq!(verification.verified().unwrap().verified().unwrap(), input.as_slice());
    retire(probe, &mut source, grant);
    retire(verification, &mut source, grant);
    retire(collector, &mut source, grant);
    source.retire(grant);
    foreign.retire(grant);
}

fn retire<T: RetireOwned>(owner: T, source: &mut OriginalJobFixtureCaller, grant: RetainedCloneGrant) {
    let mut retire = semio_framework_value::retirement::controlled::ControlledRetirement::retain(owner);
    for _ in 0..16 {
        if retire.terminal_is_empty() { break; }
        let demand = retire.next_demand(grant.maximum_copy_bytes).unwrap();
        source.bare_turn(grant, |cx| {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| retire.step(grant.maximum_copy_bytes, effect))
        }).unwrap();
    }
    assert!(retire.terminal_is_empty());
}
