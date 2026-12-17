//! 🧪️ Real folder and Original Source cancellation of paid SPR ingress.
use super::*;
use semio_framework_job::{allocate_operation_id, Generation, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 } }
fn caller(operation: semio_framework_job::OperationId) -> OriginalJobFixtureCaller { OriginalJobFixtureCaller::admit(operation, Generation(1), grant(), || Some(1000), 1500, 100000000) }

#[test]
fn exact_folder_spr_cancel_at_each_owned_frontier_retires_on_original_source() {
    let root = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").expect("repo test artifact directory");
    let base = std::path::PathBuf::from(root).join(format!("folder-pair-ingress-{}", std::process::id()));
    let law: serde_json::Value = serde_json::from_str(include_str!("ingress-cuts.json")).unwrap();
    for cut in law["cuts"].as_array().unwrap().iter().map(|value| value.as_u64().unwrap()) {
        let path = base.join(cut.to_string());
        let storage = store::sync::FolderEventLogStorage::new(path.clone());
        let spr: Vec<u8> = (0..law["sprBytes"].as_u64().unwrap()).map(|value| value as u8).collect();
        semio_framework_async::block_on(storage.write("document", "schema", b"pack", &spr)).unwrap();
        let source = storage.open_pair_source("document", "schema", 4096, u64::MAX, &mut store::sync::FolderPairScanMeter::new(u64::MAX), &|| false).unwrap().unwrap();
        let mut ingress = FolderPairSprIngress::new(source);
        let operation = allocate_operation_id();
        let mut original = caller(operation);
        original.turn(grant(), |cx| ingress.advance(cx, &|| false)).unwrap();
        assert!(ingress.binding.is_some());
        if cut >= 1 {
            for _ in 0..100 { if ingress.staged.is_some() { break; } original.turn(grant(), |cx| ingress.advance(cx, &|| false)).unwrap(); }
            assert!(ingress.staged.is_some()); assert_eq!(ingress.offset, 0);
        }
        if cut >= 2 {
            for _ in 0..100 { if ingress.pages.as_ref().unwrap().byte_backing_demand().unwrap() == Demand::default() { break; } original.turn(grant(), |cx| ingress.advance(cx, &|| false)).unwrap(); }
            assert_eq!(ingress.pages.as_ref().unwrap().byte_backing_demand().unwrap(), Demand::default());
            assert_eq!(ingress.offset, 0);
        }
        if cut >= 3 {
            let small = RetainedCloneGrant { maximum_copy_bytes: size_of::<usize>() + 1, ..grant() };
            original.turn(small, |cx| ingress.advance(cx, &|| false)).unwrap();
            assert_eq!(ingress.offset as u64, law["partialBytes"].as_u64().unwrap());
        }
        if cut == 4 {
            for _ in 0..1000 { if ingress.verified { break; } original.turn(grant(), |cx| ingress.advance(cx, &|| false)).unwrap(); }
            assert!(ingress.verified);
            let mut observed = Vec::new();
            original.turn(grant(), |cx| ingress.with_pages_step(cx, |pages, _| { observed.extend((0..pages.len()).map(|index| *pages.retained_bytes().get(index).unwrap())); Ok(()) })).unwrap();
            assert_eq!(observed, spr);
        }
        let mut foreign = caller(operation);
        assert_eq!(foreign.turn(grant(), |cx| ingress.advance(cx, &|| false)).is_ok(), law["foreignAccepted"].as_bool().unwrap());
        assert_eq!(foreign.turn(grant(), |cx| cx.with_original_retirement(|cx| ingress.close_step(cx))).is_ok(), law["foreignAccepted"].as_bool().unwrap());
        foreign.fund_closure(65536, 0); foreign.retire(grant());
        original.cancel().cancel_now();
        assert!(original.turn(grant(), |cx| ingress.advance(cx, &|| false)).is_err());
        for _ in 0..100000 {
            if ingress.terminal_is_empty() { break; }
            original.turn(grant(), |cx| cx.with_original_retirement(|cx| ingress.close_step(cx))).unwrap();
            assert!(original.receipt().fits(grant()));
        }
        assert_eq!(ingress.terminal_is_empty(), law["originalCloseTerminal"].as_bool().unwrap());
        drop(ingress); original.fund_closure(65536, 0); original.retire(grant());
        std::fs::remove_dir_all(&path).unwrap();
    }
    let _ = std::fs::remove_dir(base);
}
