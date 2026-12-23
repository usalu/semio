//! 🧪️ Real Store-issued parent and Drawing source fence.
use std::sync::Arc;
use semio_os_kernel as store;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{FromValue, RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_plugin::app::{ChildContentEntry, ChildContentView, MemberKey};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_layout_layout_model::DrawingSourceAddress;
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

#[derive(Clone, Copy, Debug)]
enum Funding { Turn, Stated, Short }

/// ⚖️ LAW: turns funded with exactly the stated Work demand prepare the page Drawing, turns holding less wait without refusing, and the prepared read accepts only its original parent.
#[test]
fn original_page_drawing_parent_fence_rejects_replacement() {
    let parent_registry = store::os_store::snapshot_read::SnapshotReadRegistryHandle::new();
    let child_registry = store::os_store::snapshot_read::SnapshotReadRegistryHandle::new();
    let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
    let member = serde_json::json!({"handle":{"childId":"drawing-1","target":{"artifactId":"drawing-1","dialect":{"artifactKind":"s.draw.drawing","standard":"1","subset":"*"}}}});
    snapshot.background_drawing = Some(semio_s_artifact_layout_layout_model::drawing_member::LayoutDrawingMember::from_value(semio_framework_value::DslValue::from(member)).unwrap());
    let parent_root = Arc::new(snapshot);
    let child_root = Arc::new(DrawingSnapshot::default());
    let child_lease = child_registry.try_issue(Arc::clone(&child_root)).unwrap_or_else(|_| panic!("real Drawing registry"));
    let key = MemberKey { owner: String::new(), slot: "backgroundDrawing".into(), child_id: "drawing-1".into() };
    let index = ChildContentView::hash(key.borrowed()).unwrap();
    let dialect = parent_root.background_drawing.as_ref().unwrap().handle.target.dialect.clone();
    let children = ChildContentView::EMPTY.insert_entry_admitted(index, ChildContentEntry {
        owner: key.owner, slot: key.slot, child_id: key.child_id, artifact_id: "drawing-1".into(), dialect,
        revision: [9; 32], snapshot: store::os_store::snapshot_read::ErasedSnapshotRead::new(Arc::clone(&child_root), child_lease),
    });
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), stock(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    let operation = semio_plugin::AppOperationContext { app_instance_id: 4, parent_document_id: "original-layout".into(), operation_id: 904, generation: 1, canonical_base_revision: [7; 32], retained: turn(), authoring_seed: "fixture".into() };
            use semio_plugin::app::{MemberKeyRef, child_read::OriginalChildMemberLookup};
            use semio_s_artifact_draw_drawing_model::vector_source::DRAWING_CHILD_VECTOR_READ;
            use super::OriginalPageDrawingSource;
            for funding in [Funding::Turn, Funding::Stated, Funding::Short] {
            let lease = parent_registry.try_issue(Arc::clone(&parent_root)).unwrap_or_else(|_| panic!("page source parent lease"));
            let read = store::os_store::snapshot_read::SnapshotRead::new(Arc::clone(&parent_root), lease);
            let mut page_source = OriginalPageDrawingSource::from_original(DrawingSourceAddress::Document, read);
            let (mut lookup, _) = OriginalChildMemberLookup::admit(turn()).unwrap();
            let (mut widest, mut waited) = (1, 0);
            for turns in 0..20_000 {
                if page_source.ready() { break; }
                let stated = page_source.work_demand(turn().maximum_copy_bytes).unwrap();
                widest = widest.max(stated);
                let short = matches!(funding, Funding::Short) && stated > 1 && turns % 2 == 0;
                waited += u32::from(short);
                let mut step = |cx: &mut semio_framework_job::StepContext<'_>| -> Result<(), semio_framework_job::OriginalTurnFailure> {
                    let grant = cx.retained_grant();
                    if page_source.needs_member_read() {
                        let parent = page_source.original_parent()?;
                        let member = parent.get().background_drawing.as_ref().unwrap();
                        let step = DRAWING_CHILD_VECTOR_READ.native.read_original(parent, &children, MemberKeyRef::root("backgroundDrawing", &member.handle.child_id), &operation, &mut lookup, grant)?;
                        cx.consume_retained(step.progress)?;
                        if let Some(read) = step.read {
                            if let Some((result, work)) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| page_source.advance_original(&parent_root, Some(&read), effect))? {
                                cx.consume_work(work);
                                cx.consume_retained(page_source.last_receipt())?;
                                result?;
                            }
                        }
                    } else if let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| page_source.advance_original(&parent_root, None, effect))? {
                        cx.consume_work(work);
                        cx.consume_retained(page_source.last_receipt())?;
                        result?;
                    }
                    Ok(())
                };
                caller.turn(turn(), |cx| match funding { Funding::Turn => step(cx), Funding::Stated | Funding::Short => cx.with_original_work_loan(stated - u64::from(short), u64::MAX, &mut step) }).unwrap();
                if short { assert_eq!(page_source.work_demand(turn().maximum_copy_bytes).unwrap(), stated, "a short turn waits at its step"); }
            }
            assert!(page_source.ready(), "{funding:?} turns stalled");
            assert!(widest > 1, "the alias duplication needs more than one unit at once");
            assert_eq!(waited > 0, matches!(funding, Funding::Short));
            assert!(std::ptr::eq(page_source.original_child().unwrap().get(), Arc::as_ptr(&child_root)));
            assert!(page_source.canvas_at(&parent_root, DrawingSourceAddress::Document).unwrap().is_some());
            let replacement = (*parent_root).clone();
            assert_eq!(replacement, *parent_root);
            let cases: serde_json::Value = serde_json::from_str(include_str!("page-drawing-parent-fence.json")).unwrap();
            for row in cases.as_array().unwrap() {
                let selected = if row["parent"] == "original" { &*parent_root } else { &replacement };
                let address = if row["address"] == "original" { DrawingSourceAddress::Document } else { DrawingSourceAddress::Page(0) };
                let actual = page_source.canvas_at(selected, address).is_ok();
                assert_eq!(actual, row["accept"].as_bool().unwrap(), "{}", row["name"]);
            }
            close(page_source, &mut caller);
            close(lookup, &mut caller);
            }
    close(children, &mut caller);
    drop(parent_root);
    drop(child_root);
    close_registry(parent_registry, &mut caller);
    close_registry(child_registry, &mut caller);
    caller.retire(stock());
}
