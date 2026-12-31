use super::*;

#[test]
fn neutral_claims_require_the_exact_live_window_and_source() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let stamp = |generation| PreviewDocumentStamp { generation, revision: [4; 32], provisional: 0 };
        let request = PreviewClaim { window_id: row["window"].as_str().unwrap(), source_id: row["source"].as_str().unwrap(), document: stamp(row["claim"].as_u64().unwrap()), request_epoch: [0; 32] };
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = Some(row["view_target"].as_str().unwrap_or(row["window"].as_str().unwrap()).into());
        view.window_instances.push(semio_framework::ViewWindowInstance { id: row["live"].as_str().unwrap().into(), window_kind_id: row["kind"].as_str().unwrap().into() });
        assert_eq!(request.matches(&view, stamp(row["current"].as_u64().unwrap()), row["actual"].as_str().unwrap()), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
    }
}

use semio_framework_value::retained_clone::{OriginalSourceTurnIdentity, OriginalWork, OriginalWorkAuthority, OriginalWorkPartialCheck, OriginalWorkPartialCheckComplete, OriginalWorkQuote, OriginalWorkQuoteComplete, OriginalWorkRecipient, OriginalWorkSink};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, ValueError};
struct Producer{maximum:u64}
impl OriginalWorkRecipient for Producer{
 type Context<'turn, 'source> = ();
 fn validate_context<'turn,'source>(&self,_:&())->Result<(), ValueError> where 'source: 'turn{Ok(())}
 fn source_turn<'turn,'source>(&self,_:&())->Option<OriginalSourceTurnIdentity>where 'source: 'turn{None}
 fn admits<'reply,'turn,'source>(&mut self,_:&mut (),quote:OriginalWorkQuote<'reply>,observed:u64,additional:u64)->OriginalWorkQuoteComplete<'reply>where 'source: 'turn{quote.complete(Ok(observed.checked_add(additional).is_some_and(|total|total<=self.maximum)))}
 fn settle_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply>where 'source: 'turn{check.complete(self.validate_context(context))}
 fn recover_partial<'reply,'turn,'source>(&mut self,context:&mut (),check:OriginalWorkPartialCheck<'reply>)->OriginalWorkPartialCheckComplete<'reply>where 'source: 'turn{check.complete(self.validate_context(context))}
}
/// 🪢️ Runs one operation inside one actual original effect over the caller's allocation marker.
pub fn with_effect<R>(grant:RetainedCloneGrant,maximum:u64,actual:&mut Option<usize>,operation:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
 let mut authority=OriginalWorkAuthority::new(Producer{maximum});
 let result=authority.with_loan(&mut (),|loan|{let mut loan=loan.reborrow();let mut work=OriginalWork::empty();work.recipient=Some(&mut loan);let mut action=None;let mut proof=None;assert_eq!(work.prepare_for_action(maximum,&mut action).unwrap(),Some(true));let mut receipt=None;work.issue_performed_for_action(action,&mut receipt).unwrap();let output={let mut effect=RetainedAllocationEffect::new(grant,maximum,actual,receipt.as_mut().unwrap());operation(&mut effect)};let performed=OriginalWorkSink::observed_work(receipt.as_ref().unwrap());work.claim_performed_for_action(action,&mut receipt).unwrap();if performed==0{work.cancel_for_action(&mut action).unwrap()}else{let mut partial=None;assert!(work.settle_partial_for_action_into(action,&mut partial).unwrap());let partial=partial.take().unwrap();assert_eq!(partial.total(),performed);assert!(work.commit_for_action(performed,action,&mut proof).unwrap());work.finish_for_action(&mut proof,&mut action).unwrap()}output}).unwrap();
 assert!(!authority.has_live_actions());result
}



#[test]
fn cache_move_requires_credit_and_eviction_retires_original() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("left".into());
    view.window_instances.push(semio_framework::ViewWindowInstance { id: "left".into(), window_kind_id: super::super::WINDOW_KIND_ID.into() });
    let stamp = PreviewDocumentStamp { generation: 1, revision: [2; 32], provisional: 0 };
    let claim = PreviewClaim { window_id: "left", source_id: "image:a", document: stamp, request_epoch: [0; 32] };
    let mut entry = Some(PreviewCacheEntry { document_generation: 1, source: "image:a".into(), png: b"\x89PNG\r\n\x1a\n".to_vec() });
    let pointer = entry.as_ref().unwrap().png.as_ptr();
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    let mut cache = ModelPreviewCache::new();
    assert!(cache.refresh_context(stamp, "left", [0; 32], &view));
    assert_eq!(cache.offer(&claim, &["image:a"], None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&claim, 7, &view, stamp, "image:a", effect)).unwrap(), PreviewReserve::Reserved(_)));
    let denied = RetainedCloneGrant { maximum_items: 0, ..grant };
    assert_eq!(with_effect(denied, 1000000, &mut None, |effect| cache.insert(&mut entry, &claim, 7, &view, stamp, "image:a", effect)).unwrap(), PreviewInsert::Denied);
    assert_eq!(entry.as_ref().unwrap().png.as_ptr(), pointer);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.insert(&mut entry, &claim, 7, &view, stamp, "image:a", effect)).unwrap(), PreviewInsert::Inserted(_)));
    assert!(entry.is_none());
    assert_eq!(cache.lookup(1, "image:a").unwrap().as_ptr(), pointer);
    assert!(cache.lookup(2, "image:a").is_none());
    let next = PreviewClaim { window_id: "left", source_id: "image:b", document: stamp, request_epoch: [0; 32] };
    assert_eq!(cache.offer(&next, &["image:a", "image:b"], None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&next, 8, &view, stamp, "image:b", effect)).unwrap(), PreviewReserve::Reserved(_)));
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.begin_evict_unprotected(8, effect)).unwrap().is_none());
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.settle_by_ticket(8, PreviewSettlement::Cancelled, effect)).unwrap().is_some());
    assert_eq!(cache.offer(&next, &["image:b"], None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&next, 9, &view, stamp, "image:b", effect)).unwrap(), PreviewReserve::Reserved(_)));
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.begin_evict_unprotected(9, effect)).unwrap().is_some());
    assert!(cache.lookup(1, "image:a").is_none());
    cache.begin_close();
    for _ in 0..100000 {
        if cache.is_closed() { break; }
        let demand = cache.retire_demand(65536).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        let poll = with_effect(g, 1000000, &mut None, |effect| cache.retire_step(65536, effect));
        let RetainedWorkPoll::Complete(turn) = poll else { panic!("retirement pending") };
        assert!(turn.result.unwrap().progress().fits(g));
    }
    assert!(cache.is_closed());
}

#[test]
fn tickets_settle_and_live_context_invalidates_them() {
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("left".into());
    view.window_instances.push(semio_framework::ViewWindowInstance { id: "left".into(), window_kind_id: super::super::WINDOW_KIND_ID.into() });
    let stamp = PreviewDocumentStamp { generation: 1, revision: [2; 32], provisional: 0 };
    let claim = PreviewClaim { window_id: "left", source_id: "image:a", document: stamp, request_epoch: [0; 32] };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    let mut cache = ModelPreviewCache::new();
    assert!(cache.refresh_context(stamp, "left", [0; 32], &view));
    assert_eq!(cache.offer(&claim, &["image:a"], None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&claim, 7, &view, stamp, "image:a", effect)).unwrap(), PreviewReserve::Reserved(_)));
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.settle_by_ticket(8, PreviewSettlement::Cancelled, effect)).unwrap().is_none());
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.settle_by_ticket(7, PreviewSettlement::Cancelled, effect)).unwrap().is_some());
    assert_eq!(cache.inspect(&claim), PreviewRequestStatus::Missing);
    assert_eq!(cache.offer(&claim, &["image:a"], None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&claim, 9, &view, stamp, "image:a", effect)).unwrap(), PreviewReserve::Reserved(_)));
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.settle(&claim, 9, PreviewSettlement::Missing, effect)).unwrap().is_some());
    assert_eq!(cache.inspect(&claim), PreviewRequestStatus::Attempted);
    assert!(cache.mark_exhausted(stamp, "left", [0; 32]));
    assert!(!cache.needs_visible_candidates(stamp, "left", [0; 32]));
    assert!(cache.refresh_context(stamp, "left", [1; 32], &view));
    let next = PreviewClaim { window_id: "left", source_id: "image:b", document: stamp, request_epoch: [1; 32] };
    assert_eq!(cache.offer(&next, &["image:b"], None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&next, 10, &view, stamp, "image:b", effect)).unwrap(), PreviewReserve::Reserved(_)));
    view.window_instances.clear();
    assert!(cache.refresh_roster(stamp, &view));
    assert!(!cache.is_ticket_current(10));
}

#[test]
fn full_cache_preserves_input_until_unprotected_owner_retires() {
    use semio_framework_value::{RetainedCloneGrant, RetainedWorkPoll};
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("left".into());
    view.window_instances.push(semio_framework::ViewWindowInstance { id: "left".into(), window_kind_id: super::super::WINDOW_KIND_ID.into() });
    let stamp = PreviewDocumentStamp { generation: 1, revision: [2; 32], provisional: 0 };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    let mut cache = ModelPreviewCache::new();
    assert!(cache.refresh_context(stamp, "left", [0; 32], &view));
    for index in 0..8 {
        let source = format!("image:{index}");
        let claim = PreviewClaim { window_id: "left", source_id: &source, document: stamp, request_epoch: [0; 32] };
        let mut entry = Some(PreviewCacheEntry { document_generation: 1, source: source.clone(), png: b"\x89PNG\r\n\x1a\n".to_vec() });
        assert_eq!(cache.offer(&claim, &[&source], None), PreviewOffer::Offered);
        assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&claim, index, &view, stamp, &source, effect)).unwrap(), PreviewReserve::Reserved(_)));
        assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.insert(&mut entry, &claim, index, &view, stamp, &source, effect)).unwrap(), PreviewInsert::Inserted(_)));
    }
    let source = "image:8";
    let visible = ["image:1", "image:2", "image:3", "image:4", "image:5", "image:6", "image:7", "image:8"];
    let claim = PreviewClaim { window_id: "left", source_id: source, document: stamp, request_epoch: [0; 32] };
    let mut entry = Some(PreviewCacheEntry { document_generation: 1, source: source.into(), png: b"\x89PNG\r\n\x1a\n".to_vec() });
    let pointer = entry.as_ref().unwrap().png.as_ptr();
    assert_eq!(cache.offer(&claim, &visible, None), PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&claim, 8, &view, stamp, source, effect)).unwrap(), PreviewReserve::Reserved(_)));
    assert_eq!(with_effect(grant, 1000000, &mut None, |effect| cache.insert(&mut entry, &claim, 8, &view, stamp, source, effect)).unwrap(), PreviewInsert::Full);
    assert_eq!(entry.as_ref().unwrap().png.as_ptr(), pointer);
    assert!(with_effect(grant, 1000000, &mut None, |effect| cache.begin_evict_unprotected(8, effect)).unwrap().is_some());
    assert!(cache.lookup(1, "image:0").is_none());
    for id in &visible[..7] { assert!(cache.lookup(1, id).is_some()); }
    for _ in 0..100000 {
        let demand = cache.retire_demand(65536).unwrap();
        if demand == RetirementDemand::default() { break; }
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        let RetainedWorkPoll::Complete(turn) = with_effect(g, 1000000, &mut None, |effect| cache.retire_step(65536, effect)) else { panic!("retirement pending") };
        assert!(turn.result.unwrap().progress().fits(g));
    }
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.insert(&mut entry, &claim, 8, &view, stamp, source, effect)).unwrap(), PreviewInsert::Inserted(_)));
    assert_eq!(cache.lookup(1, source).unwrap().as_ptr(), pointer);
    cache.begin_close();
    for _ in 0..1000000 {
        if cache.is_closed() { break; }
        let d = cache.retire_demand(65536).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(d.copy_bytes), maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth.max(1) };
        let RetainedWorkPoll::Complete(turn) = with_effect(g, 1000000, &mut None, |effect| cache.retire_step(65536, effect)) else { panic!("retirement pending") };
        assert!(turn.result.unwrap().progress().fits(g));
    }
    assert!(cache.is_closed());
}

#[test]
fn unclaimed_offers_retry_only_the_same_key_with_a_bounded_clock() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("⏱️.json")).unwrap();
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("left".into());
    view.window_instances.push(semio_framework::ViewWindowInstance { id: "left".into(), window_kind_id: super::super::WINDOW_KIND_ID.into() });
    let stamp = PreviewDocumentStamp { generation: 1, revision: [2; 32], provisional: 0 };
    let claim = PreviewClaim { window_id: "left", source_id: "image:a", document: stamp, request_epoch: [0; 32] };
    let other = PreviewClaim { window_id: "left", source_id: "image:b", document: stamp, request_epoch: [0; 32] };
    let mut cache = ModelPreviewCache::new();
    assert!(cache.refresh_context(stamp, "left", [0; 32], &view));
    assert_eq!(cache.offer(&claim, &["image:a", "image:b"], None), PreviewOffer::Offered);
    cache.refresh_unclaimed_offer(None);
    assert!(!cache.needs_visible_candidates(stamp, "left", [0; 32]));
    cache.refresh_unclaimed_offer(Some(1));
    for row in fixture["events"].as_array().unwrap() {
        let now = row["now"].as_u64().unwrap();
        cache.refresh_unclaimed_offer(Some(now));
        assert_eq!(cache.needs_visible_candidates(stamp, "left", [0; 32]), row["scan"].as_bool().unwrap());
        if row["retry"].as_bool().unwrap() {
            assert_eq!(cache.offer(&other, &["image:a", "image:b"], Some(now)), PreviewOffer::Busy);
            assert_eq!(cache.offer(&claim, &["image:a", "image:b"], Some(now)), PreviewOffer::Offered);
        }
    }
    assert_eq!(cache.inspect(&claim), PreviewRequestStatus::Attempted);
    assert_eq!(cache.offer(&claim, &["image:a"], Some(9_000_000)), PreviewOffer::Attempted);
}

#[test]
fn dormant_retry_does_not_block_another_model_window() {
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some("left".into());
    for id in ["left", "right"] { view.window_instances.push(semio_framework::ViewWindowInstance { id: id.into(), window_kind_id: super::super::WINDOW_KIND_ID.into() }); }
    let stamp = PreviewDocumentStamp { generation: 1, revision: [2; 32], provisional: 0 };
    let left = PreviewClaim { window_id: "left", source_id: "image:a", document: stamp, request_epoch: [0; 32] };
    let right = PreviewClaim { window_id: "right", source_id: "image:b", document: stamp, request_epoch: [0; 32] };
    let mut cache = ModelPreviewCache::new();
    assert!(cache.refresh_context(stamp, "left", [0; 32], &view));
    assert_eq!(cache.offer(&left, &["image:a"], Some(0)), PreviewOffer::Offered);
    cache.refresh_unclaimed_offer(Some(2_000_000));
    assert_eq!(cache.offer(&right, &["image:b"], Some(2_000_000)), PreviewOffer::Offered);
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    assert!(matches!(with_effect(grant, 1000000, &mut None, |effect| cache.try_reserve(&right, 4, &view, stamp, "image:b", effect)).unwrap(), PreviewReserve::Reserved(_)));
    cache.refresh_unclaimed_offer(Some(u64::MAX));
    assert!(cache.is_ticket_current(4));
}

#[test]
fn gallery_unprepared_claim_cancellation_and_ready_are_exact() {
    use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::frames_cache as gallery;
    let case: serde_json::Value = serde_json::from_str(include_str!("🔣️gallery.json")).unwrap();
    let source = case["source"].as_str().unwrap();
    let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    view.window_id = Some(case["window"].as_str().unwrap().into());
    view.window_instances.push(semio_framework::ViewWindowInstance { id: case["window"].as_str().unwrap().into(), window_kind_id: case["kind"].as_str().unwrap().into() });
    let stamp = gallery::PreviewDocumentStamp { generation: case["generation"].as_u64().unwrap(), revision: [4;32], provisional: 0 };
    let claim = gallery::PreviewClaim { window_id: case["window"].as_str().unwrap(), source_id: source, document: stamp, request_epoch: [7;32] };
    let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536, maximum_capacity_bytes: 1048576, maximum_release_bytes: 1048576, maximum_depth: 64 };
    let mut cache = gallery::ModelPreviewCache::new();
    assert!(cache.refresh_context(stamp, claim.window_id, claim.request_epoch, &view));
    assert!(cache.lookup(stamp.generation, source).is_none());
    assert_eq!(cache.offer(&claim, &[source], None), gallery::PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1_000_000, &mut None, |effect| cache.try_reserve(&claim, 1, &view, stamp, source, effect)).unwrap(), gallery::PreviewReserve::Reserved(_)));
    assert!(with_effect(grant, 1_000_000, &mut None, |effect| cache.settle_by_ticket(1, gallery::PreviewSettlement::Cancelled, effect)).unwrap().is_some());
    assert_eq!(cache.offer(&claim, &[source], None), gallery::PreviewOffer::Offered);
    assert!(matches!(with_effect(grant, 1_000_000, &mut None, |effect| cache.try_reserve(&claim, 2, &view, stamp, source, effect)).unwrap(), gallery::PreviewReserve::Reserved(_)));
    let mut entry = Some(gallery::PreviewCacheEntry { document_generation: stamp.generation, source: source.into(), png: b"\x89PNG\r\n\x1a\n".to_vec() });
    assert!(matches!(with_effect(grant, 1_000_000, &mut None, |effect| cache.insert(&mut entry, &claim, 2, &view, stamp, source, effect)).unwrap(), gallery::PreviewInsert::Inserted(_)));
    assert!(cache.lookup(stamp.generation, source).is_some());
    assert!(cache.lookup(stamp.generation, case["stale"].as_str().unwrap()).is_none());
    cache.begin_close();
    for _ in 0..100000 {
        if cache.is_closed() { break; }
        let demand = cache.retire_demand(65536).unwrap();
        let g = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 65536.max(demand.copy_bytes), maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth.max(1) };
        let _ = with_effect(g, 1_000_000, &mut None, |effect| cache.retire_step(65536, effect));
    }
    assert!(cache.is_closed());
}
