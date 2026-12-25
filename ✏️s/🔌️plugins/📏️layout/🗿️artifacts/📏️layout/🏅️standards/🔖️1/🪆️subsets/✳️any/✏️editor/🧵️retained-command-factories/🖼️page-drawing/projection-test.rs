//! 🧪️ Page projection against an original Store-issued member.
use super::*;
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

#[test]
fn projected_page_pointer_requires_the_original_issued_member() {
    let parent_registry = store::os_store::snapshot_read::SnapshotReadRegistryHandle::new();
    let child_registry = store::os_store::snapshot_read::SnapshotReadRegistryHandle::new();
    let mut snapshot = semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
    let member = serde_json::json!({"handle":{"childId":"drawing-1","target":{"artifactId":"drawing-1","dialect":{"artifactKind":"s.draw.drawing","standard":"1","subset":"*"}}}});
    snapshot.pages.push(semio_s_artifact_layout_layout_model::Page { id: "page-1".into(), name: "Page".into(), spread_id: "spread-1".into(), parent_page_id: None, width: 200.0, height: 100.0, margins: semio_s_artifact_layout_layout_model::PageMargins { top: 0.0, right: 0.0, bottom: 0.0, left: 0.0 }, columns: semio_s_artifact_layout_layout_model::PageColumns { count: 1, gutter: 0.0 }, guides: vec![], layer_ids: vec![], layers: vec![], frames: vec![], overrides: vec![], groups: Vec::new(), background_drawing: Some(semio_s_artifact_layout_layout_model::drawing_member::LayoutDrawingMember::from_value(semio_framework_value::DslValue::from(member)).unwrap()) });
    let parent_root = Arc::new(snapshot);
    let child_root = Arc::new(DrawingSnapshot::default());
    let child_lease = child_registry.try_issue(Arc::clone(&child_root)).unwrap_or_else(|_| panic!("real Drawing registry"));
    let key = MemberKey { owner: String::new(), slot: "pages".into(), child_id: "drawing-1".into() };
    let index = ChildContentView::hash(key.borrowed()).unwrap();
    let dialect = parent_root.pages[0].background_drawing.as_ref().unwrap().handle.target.dialect.clone();
    let children = ChildContentView::EMPTY.insert_entry_admitted(index, ChildContentEntry {
        owner: key.owner, slot: key.slot, child_id: key.child_id, artifact_id: "drawing-1".into(), dialect,
        revision: [9; 32], snapshot: store::os_store::snapshot_read::ErasedSnapshotRead::new(Arc::clone(&child_root), child_lease),
    });
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(904), Generation(1), stock(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    let operation = semio_plugin::AppOperationContext { app_instance_id: 4, parent_document_id: "original-layout".into(), operation_id: 904, generation: 1, canonical_base_revision: [7; 32], retained: turn(), authoring_seed: "fixture".into() };
            use semio_plugin::app::{MemberKeyRef, child_read::OriginalChildMemberLookup};
            use semio_s_artifact_draw_drawing_model::vector_source::DRAWING_CHILD_VECTOR_READ;
            use semio_s_artifact_layout_layout_engine::scene::drawing_planning::source::OriginalPageDrawingSource;
            let lease = parent_registry.try_issue(Arc::clone(&parent_root)).unwrap_or_else(|_| panic!("page source parent lease"));
            let read = store::os_store::snapshot_read::SnapshotRead::new(Arc::clone(&parent_root), lease);
            let mut page_source = OriginalPageDrawingSource::from_original(DrawingSourceAddress::Page(0), read);
            let (mut lookup, _) = OriginalChildMemberLookup::admit(turn()).unwrap();
            for _ in 0..10_000 {
                if page_source.ready() { break; }
                caller.turn(turn(), |cx| {
                    let grant = cx.retained_grant();
                    if page_source.needs_member_read() {
                        let parent = page_source.original_parent()?;
                        let member = parent.get().pages[0].background_drawing.as_ref().unwrap();
                        let step = DRAWING_CHILD_VECTOR_READ.native.read_original(parent, &children, MemberKeyRef::root("pages", &member.handle.child_id), &operation, &mut lookup, grant)?;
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
                }).unwrap();
            }
            assert!(page_source.ready());

 let config = LayoutWindowConfig::default();
 let replacement = (*parent_root).clone();
 let mut checked = false;
 for _ in 0..10000 {
  if checked { break }
  caller.turn(turn(), |cx| {
   let parent = page_source.original_parent()?;
   let member = parent.get().pages[0].background_drawing.as_ref().unwrap();
   let key = MemberKeyRef::root("pages", &member.handle.child_id);
   let step = lookup.borrow_ready::<DrawingSnapshot, _>(parent, &children, key, &operation, cx.retained_grant());
   cx.consume_fuel(step.work);
   let step = step.result?;
   cx.consume_retained(step.progress)?;
   if let Some(read) = step.read {
    let canvas = page_source.canvas().unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("gesture-projection.json")).unwrap();
    for row in rows {
     let sample: [f64; 4] = serde_json::from_value(row["sample"].clone()).unwrap();
     let camera = semio_framework_canvas::camera::Camera { x: config.camera.x, y: config.camera.y, zoom: config.camera.zoom.max(0.0001) };
     let viewport = semio_framework_canvas::camera::Viewport { width: sample[2] as u32, height: sample[3] as u32, dpr: 1.0 };
     let world = semio_framework_canvas::camera::screen_to_world(&camera, &viewport, semio_framework_canvas::Point::new(sample[0], sample[1]));
     let expected = [world.x * canvas.width / 200.0, world.y * canvas.height / 100.0];
     let actual = project_page_drawing_pointer(&page_source, &parent_root, &read, "page-1", &config, sample)?;
     assert!((actual[0]-expected[0]).abs()<1e-10 && (actual[1]-expected[1]).abs()<1e-10);
     assert!(project_page_drawing_pointer(&page_source, &replacement, &read, "page-1", &config, sample).is_err());
     assert!(project_page_drawing_pointer(&page_source, &parent_root, &read, "wrong-page", &config, sample).is_err());
    }
    checked = true;
   }
   Ok(())
  }).unwrap();
 }
 assert!(checked);
 close(page_source, &mut caller);
 close(lookup, &mut caller);
 close(children, &mut caller);
 drop(parent_root);
 drop(child_root);
 close_registry(parent_registry, &mut caller);
 close_registry(child_registry, &mut caller);
 caller.retire(stock());
}
