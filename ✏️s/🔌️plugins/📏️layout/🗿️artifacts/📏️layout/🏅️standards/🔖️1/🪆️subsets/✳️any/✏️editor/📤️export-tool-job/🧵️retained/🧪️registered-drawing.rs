//! 🧪️ Prepared real-registry Drawing source law; mount as a child of `drawing` for private consumer access.
use super::*;
use semio_os_kernel as store;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{FromValue, RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ChildContentEntry, ChildContentView, MemberKey};
use std::sync::Arc;

fn stock() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 128 } }
fn turn() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 32, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

fn close<T: semio_framework_value::retirement::RetireOwned>(owner: T, caller: &mut OriginalJobFixtureCaller) {
    let mut closing = ControlledRetirement::retain(owner);
    for _ in 0..100_000 {
        if closing.terminal_is_empty() { break; }
        caller.turn(turn(), |cx| {
            let demand = closing.next_demand(cx.retained_grant().maximum_copy_bytes)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| closing.step(effect.grant().maximum_copy_bytes, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(closing.terminal_is_empty());
}

fn close_registry(registry: store::os_store::snapshot_read::SnapshotReadRegistryHandle, caller: &mut OriginalJobFixtureCaller) {
    let mut slot = Some(store::os_store::snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));
    for _ in 0..100_000 {
        if slot.is_none() { break; }
        caller.turn(turn(), |cx| {
            let demand = store::os_store::snapshot_read::snapshot_registry_alias_demands(&slot)?;
            semio_framework_job::close_original_effect_step(cx, demand, |effect| store::os_store::snapshot_read::snapshot_registry_alias_close_step(&mut slot, effect))?;
            Ok(())
        }).unwrap();
    }
    assert!(slot.is_none());
}

#[test]
fn registered_drawing_reaches_borrowed_consumer_in_one_unit_turns() {
    for cancel_at in [None, Some(4usize)] {
        let parent_registry = store::os_store::snapshot_read::SnapshotReadRegistryHandle::new();
        let child_registry = store::os_store::snapshot_read::SnapshotReadRegistryHandle::new();
        let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
        let member = serde_json::json!({"handle":{"childId":"drawing-1","target":{"artifactId":"drawing-1","dialect":{"artifactKind":"s.draw.drawing","standard":"1","subset":"*"}}}});
        snapshot.background_drawing = Some(semio_s_artifact_layout_layout_model::drawing_member::LayoutDrawingMember::from_value(semio_framework_value::DslValue::from(member)).unwrap());
        let parent_root = Arc::new(snapshot);
        let child_root = Arc::new(DrawingSnapshot::default());
        let parent_lease = parent_registry.try_issue(Arc::clone(&parent_root)).unwrap_or_else(|_| panic!("real parent registry"));
        let child_lease = child_registry.try_issue(Arc::clone(&child_root)).unwrap_or_else(|_| panic!("real Drawing registry"));
        let key = MemberKey { owner: String::new(), slot: "backgroundDrawing".into(), child_id: "drawing-1".into() };
        let index = ChildContentView::hash(key.borrowed()).unwrap();
        let dialect = parent_root.background_drawing.as_ref().unwrap().handle.target.dialect.clone();
        let children = ChildContentView::EMPTY.insert_entry_admitted(index, ChildContentEntry {
            owner: key.owner, slot: key.slot, child_id: key.child_id, artifact_id: "drawing-1".into(), dialect,
            revision: [9; 32], snapshot: store::os_store::snapshot_read::ErasedSnapshotRead::new(Arc::clone(&child_root), child_lease),
        });
        assert!(std::ptr::eq(&*children.typed_read::<DrawingSnapshot>("backgroundDrawing", "drawing-1").unwrap(), Arc::as_ptr(&child_root)));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), stock(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
        let mut staging = store::os_store::snapshot_read::SnapshotReadSourceStaging::default();
        staging.begin(store::os_store::snapshot_read::SnapshotRead::new(Arc::clone(&parent_root), parent_lease)).unwrap_or_else(|_| panic!("actual parent admission"));
        let mut parent = None;
        for _ in 0..10_000 {
            if staging.terminal_is_empty() { break; }
            caller.turn(turn(), |cx| {
                let grant = cx.retained_grant();
                if let Some((step, work)) = cx.with_original_source_effect(grant, |_, effect| staging.step(&mut parent, effect))? {
                    cx.consume_work(work);
                    let step = step.result?;
                    cx.consume_retained(step.progress())?;
                }
                Ok(())
            }).unwrap();
        }
        assert!(staging.terminal_is_empty());
        let parent = parent.expect("real parent source");
        let operation = semio_plugin::AppOperationContext { app_instance_id: 4, parent_document_id: "original-layout".into(), operation_id: 904, generation: 1, canonical_base_revision: [7; 32], retained: turn(), authoring_seed: "fixture".into() };
        let mut source = OriginalExportDrawingRead::new();
        for index in 0..10_000 {
            if cancel_at == Some(index) { caller.cancel().cancel_now(); }
            let ready = caller.turn(turn(), |cx| cx.with_original_work_loan(1, u64::MAX, |cx| {
                let before = cx.fuel_remaining();
                let result = source.advance(&parent, DrawingSourceAddress::Document, OriginalExportDrawingContext { snapshot: parent.try_borrow()?.get(), children: &children, operation: &operation }, cx)?;
                assert!(before - cx.fuel_remaining() <= 1);
                Ok(result)
            })).unwrap();
            if cancel_at == Some(index) { assert!(!ready); break; }
            if ready { break; }
        }
        if cancel_at.is_none() {
            assert!(source.ready(), "qualified actual Drawing source must make progress under one-unit loans");
            let mut observed = None;
            caller.turn(turn(), |cx| cx.with_original_work_loan(1, u64::MAX, |cx| {
                observed = source.with_core_read(&parent, DrawingSourceAddress::Document, cx, |read, _| {
                    let actual = read.source.get().downcast_ref::<DrawingSnapshot>().expect("typed original Drawing");
                    assert!(std::ptr::eq(actual, Arc::as_ptr(&child_root)));
                    Ok(())
                })?;
                Ok(())
            })).unwrap();
            assert!(observed.is_some(), "the consumer receives the exact original child");
        }
        close(source, &mut caller);
        close(parent, &mut caller);
        close(children, &mut caller);
        drop(parent_root);
        drop(child_root);
        close_registry(parent_registry, &mut caller);
        close_registry(child_registry, &mut caller);
        caller.retire(stock());
    }
}
