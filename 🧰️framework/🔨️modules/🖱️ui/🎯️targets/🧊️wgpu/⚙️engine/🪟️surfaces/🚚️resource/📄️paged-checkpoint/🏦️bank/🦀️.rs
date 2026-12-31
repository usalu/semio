//! 🏦️ Ordered custody of verified resource pages before publication.
use super::{invalid, reservation_failure, Bytes, PageFrontier, PagedPageCheckpoint};
use semio_framework_value::{PagedList, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneStep, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits, retirement::controlled::ControlledRetirement};
use ui_contract::window_resource::{WindowResource, WindowResourceWitness};
use std::mem::size_of;

type Pages = PagedList<Bytes, {usize::MAX}>;

/// 🏦️ Unpublished pages retain their original backing until funded retirement.
pub struct CandidateBank {
    frontier: PageFrontier,
    resource: WindowResource,
    witness: WindowResourceWitness,
    pages: ControlledRetirement<Pages>,
    byte_len: usize,
    closing: bool,
}

impl CandidateBank {
    /// 🌱️ Binds the candidate to its exact resource and generation.
    pub fn new(frontier: PageFrontier, resource: WindowResource) -> Self {
        Self { frontier, resource, witness: WindowResourceWitness::new(resource), pages: ControlledRetirement::retain(Pages::default()), byte_len: 0, closing: false }
    }
    pub(super) fn frontier(&self) -> PageFrontier { self.frontier }
    pub(super) fn next_page(&self) -> Option<u32> { if self.closing { None } else { self.witness.next() } }
    pub(super) fn open_page(&self, page: ui_contract::window_resource::WindowResourcePage, window: &str, owner: &str) -> Result<PagedPageCheckpoint, ValueError> {
        if self.closing { return Err(invalid()); }
        PagedPageCheckpoint::new(self.frontier, self.witness, page, window, owner)
    }
    pub fn is_complete(&self) -> bool { !self.closing && self.witness.next().is_none() }
    pub fn len(&self) -> usize { self.byte_len }
    pub fn is_empty(&self) -> bool { self.byte_len == 0 }
    /// 📏️ Quotes the next backing reservation or the atomic verified-owner move.
    pub fn append_demand(&self, frontier: PageFrontier, page: &PagedPageCheckpoint) -> Result<RetirementDemand, ValueError> {
        if self.closing || self.frontier != frontier || page.frontier != frontier || !page.ready() || page.initial_witness != self.witness || self.witness.next().is_none() { return Err(invalid()); }
        self.byte_len.checked_add(page.len()).ok_or_else(invalid)?;
        let pages = self.pages.original().ok_or_else(invalid)?;
        if !pages.has_reserved_slot() {
            return Ok(RetirementDemand { copy_bytes: pages.next_reserve_copy_byte_demand().map_err(ValueError::from)?, capacity_bytes: pages.next_allocation_bytes().map_err(ValueError::from)?, depth: pages.next_reserve_depth_demand().map_err(ValueError::from)?, ..Default::default() });
        }
        let mut demand = pages.push_reserved_source_demand().map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(2 * size_of::<WindowResourceWitness>() + size_of::<usize>()).ok_or_else(invalid)?;
        Ok(demand)
    }
    /// ⛽️ Quotes the selected reservation or placement work before an action is admitted.
    pub fn append_work_demand(&self, frontier: PageFrontier, page: &PagedPageCheckpoint) -> Result<u64, ValueError> {
        self.append_demand(frontier, page)?;
        let pages = self.pages.original().ok_or_else(invalid)?;
        if pages.has_reserved_slot() { pages.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(invalid) } else { pages.reserve_one_work_demand().map_err(ValueError::from) }
    }
    /// 🫴️ Reserves first, then moves exactly one authenticated page without copying its payload.
    pub fn append(&mut self, frontier: PageFrontier, page: &mut PagedPageCheckpoint, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.append_demand(frontier, page)?;
        let work = self.append_work_demand(frontier, page)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let pages = self.pages.original_mut().ok_or_else(invalid)?;
        if !pages.has_reserved_slot() {
            return match pages.reserve_one_funded(effect).result.map_err(reservation_failure)? {
                PagedListReservationOutcome::Denied => Ok(RetainedCloneStep::Progress(Default::default())),
                PagedListReservationOutcome::Ready(progress) => Ok(RetainedCloneStep::Progress(progress)),
            };
        }
        if effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let length = page.len();
        let metadata = 2 * size_of::<WindowResourceWitness>() + size_of::<usize>();
        let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - metadata, ..effect.grant() };
        let turn = pages.push_reserved_effect(&mut page.bytes, &mut effect.nested(child));
        match turn.result? {
            RetainedCloneStep::Progress(progress) => Ok(RetainedCloneStep::Progress(progress)),
            RetainedCloneStep::Complete(mut progress) => {
                self.byte_len += length;
                self.witness = page.witness;
                progress.copied_bytes += metadata;
                Ok(RetainedCloneStep::Complete(progress))
            }
        }
    }
    /// 📏️ Quotes the original segment transfer into an empty parent slot.
    pub fn transfer_demand(&self, frontier: PageFrontier, resource: WindowResource, vacant: bool) -> Result<RetirementDemand, ValueError> {
        if !self.is_complete() || self.frontier != frontier || self.resource != resource || self.byte_len != resource.bytes as usize || !vacant || !self.pages.original_is_untouched() { return Err(invalid()); }
        Ok(RetirementDemand { copy_bytes: size_of::<Option<Pages>>() + size_of::<Option<VerifiedSegment>>() + size_of::<bool>(), depth: 1, ..Default::default() })
    }
    /// ⛽️ Quotes the single admitted original-owner transfer step.
    pub fn transfer_work_demand(&self, frontier: PageFrontier, resource: WindowResource, vacant: bool) -> Result<u64, ValueError> { self.transfer_demand(frontier, resource, vacant)?; Ok(1) }
    /// 📤️ Moves the original page-list owner and its authenticated identity without copying page bytes.
    pub fn transfer(&mut self, frontier: PageFrontier, resource: WindowResource, output: &mut Option<VerifiedSegment>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        let demand = self.transfer_demand(frontier, resource, output.is_none())?;
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 || !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let pages = self.pages.take_original().ok_or_else(invalid)?;
        *output = Some(VerifiedSegment { frontier: self.frontier, resource: self.resource, witness: self.witness, byte_len: self.byte_len, pages: ControlledRetirement::retain(pages), closing: false });
        self.closing = true;
        Ok(RetainedCloneStep::Complete(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
    /// 📖️ Borrows one retained page only after the whole lane is authenticated.
    pub fn page(&self, index: usize) -> Option<&Bytes> { if self.is_complete() { self.pages.original()?.get(index) } else { None } }
    pub fn page_count(&self) -> usize { self.pages.original().map_or(0, Pages::len) }
    pub fn cancel(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { if !self.closing { return Err(invalid()); } self.pages.next_demand(body) }
    /// ♻️ Returns nested page owners and structural backing under the original effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { if !self.closing { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); } self.pages.step(body, effect) }
    pub fn terminal_is_empty(&self) -> bool { self.pages.terminal_is_empty() }
}

/// 🪪️ A completed authenticated segment retains its identity and original page custody.
pub struct VerifiedSegment {
    frontier: PageFrontier,
    resource: WindowResource,
    witness: WindowResourceWitness,
    byte_len: usize,
    pages: ControlledRetirement<Pages>,
    closing: bool,
}
impl VerifiedSegment {
    pub fn frontier(&self) -> PageFrontier { self.frontier }
    pub fn resource(&self) -> WindowResource { self.resource }
    pub fn witness(&self) -> WindowResourceWitness { self.witness }
    pub fn len(&self) -> usize { self.byte_len }
    pub fn is_empty(&self) -> bool { self.byte_len == 0 }
    pub fn page_count(&self) -> usize { self.pages.original().map_or(0, Pages::len) }
    pub fn page(&self, index: usize) -> Option<&Bytes> { if self.closing { None } else { self.pages.original()?.get(index) } }
    pub fn cancel(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { if !self.closing { return Err(invalid()); } self.pages.next_demand(body) }
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll { if !self.closing { return semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); } self.pages.step(body, effect) }
    pub fn terminal_is_empty(&self) -> bool { self.pages.terminal_is_empty() }
}

#[path = "🧵️lane/🦀️.rs"]
pub mod lane;

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::{RetainedCloneGrant, effect_fixture::{settled, with_effect}};
    use ui_contract::window_resource::{WindowResourcePage, WINDOW_RESOURCE_PAGE_BYTES};
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }
    fn run<T>(g: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T { with_effect(g, 1_000_000, &mut None, f) }
    fn frame() -> PageFrontier { PageFrontier { window_generation: 1, document_generation: 2, document_revision: 3, surface: 4 } }
    fn prepare(resource: WindowResource, witness: WindowResourceWitness, index: u32, text: &str) -> PagedPageCheckpoint {
        prepare_owner(resource, witness, index, text, "surface/lane/0")
    }
    fn prepare_owner(resource: WindowResource, witness: WindowResourceWitness, index: u32, text: &str, owner: &str) -> PagedPageCheckpoint {
        let mut page = PagedPageCheckpoint::new(frame(), witness, WindowResourcePage { resource, index }, "window", owner).unwrap();
        let mut offset = 0;
        while offset < text.len() { offset += run(grant(), |effect| page.append(frame(), &text[offset..], effect)).unwrap().0; }
        run(grant(), |effect| page.finish(frame(), effect)).unwrap();
        assert!(page.ready());
        page
    }
    fn single_segment(text: &str) -> (WindowResource, VerifiedSegment) {
        let resource = WindowResource::new("window", "surface/lane/0", text).unwrap();
        let mut page = prepare(resource, WindowResourceWitness::new(resource), 1, text);
        let mut bank = CandidateBank::new(frame(), resource);
        while page.ready() { run(grant(), |effect| bank.append(frame(), &mut page, effect)).unwrap(); }
        let mut output = None;
        run(grant(), |effect| bank.transfer(frame(), resource, &mut output, effect)).unwrap();
        assert!(bank.terminal_is_empty());
        (resource, output.unwrap())
    }
    #[test]
    fn ordered_lane_custody_refuses_underfunding_and_retires_nested_segments() {
        let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/🔣️candidate-bank.json")).unwrap();
        let segments = fixture["lane"]["segments"].as_u64().unwrap() as usize;
        let extent = fixture["lane"]["extent"].as_u64().unwrap() as usize;
        let expected_hash = u64::from_str_radix(fixture["lane"]["fnv64"].as_str().unwrap(), 16).unwrap();
        let mut lane = lane::CandidateLane::new(frame(), segments, extent, expected_hash);
        let (first_resource, mut first) = single_segment("abcd");
        let address = first.page(0).unwrap().contiguous_at(0).unwrap().as_ptr();
        let stale = PageFrontier { document_generation: 99, ..frame() };
        assert!(lane.stage_demand(stale, 0, first_resource, &first).is_err());
        while lane.stage_demand(frame(), 0, first_resource, &first).is_err() { run(grant(), |effect| lane.reserve_step(effect)).unwrap(); }
        assert!(lane.stage_demand(frame(), 1, first_resource, &first).is_err());
        let wrong_resource = WindowResource { digest: first_resource.digest ^ 1, ..first_resource };
        assert!(lane.stage_demand(frame(), 0, wrong_resource, &first).is_err());
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| lane.stage(frame(), 0, first_resource, &mut first, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert_eq!(first.page(0).unwrap().contiguous_at(0).unwrap().as_ptr(), address);
        run(grant(), |effect| lane.stage(frame(), 0, first_resource, &mut first, effect)).unwrap();
        assert!(first.terminal_is_empty());
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| lane.place_step(effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert_eq!(lane.segment_count(), 0);
        run(grant(), |effect| lane.place_step(effect)).unwrap();
        assert_eq!(lane.verification_page(0, 0).unwrap().contiguous_at(0).unwrap().as_ptr(), address);
        let (last_resource, mut last) = single_segment("éghi");
        while lane.stage_demand(frame(), 1, last_resource, &last).is_err() { run(grant(), |effect| lane.reserve_step(effect)).unwrap(); }
        run(grant(), |effect| lane.stage(frame(), 1, last_resource, &mut last, effect)).unwrap();
        run(grant(), |effect| lane.place_step(effect)).unwrap();
        assert!(lane.all_segments_received());
        assert_eq!(lane.received_bytes(), extent);
        assert_eq!(lane.expected_hash(), expected_hash);
        assert!(!lane.content_hash_verified());
        assert!(lane.hash_demand(stale).is_err());
        let (_, work) = lane.hash_demand(frame()).unwrap();
        assert!(matches!(with_effect(grant(), work - 1, &mut None, |effect| lane.hash_step(frame(), effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(!lane.content_hash_verified());
        for _ in 0..100 { if lane.content_hash_verified() { break; } run(grant(), |effect| lane.hash_step(frame(), effect)).unwrap(); }
        assert!(lane.content_hash_verified());
        lane.cancel();
        assert!(!lane.content_hash_verified());
        assert!(lane.verification_page(0, 0).is_none());
        while !lane.terminal_is_empty() { settled(run(grant(), |effect| lane.close_step(4096, effect))).result.unwrap(); }
    }
    #[test]
    fn lane_hash_refusal_keeps_originals_for_retirement() {
        let (resource, mut donor) = single_segment("abcd");
        let mut lane = lane::CandidateLane::new(frame(), 1, 4, 0);
        while lane.stage_demand(frame(), 0, resource, &donor).is_err() { run(grant(), |effect| lane.reserve_step(effect)).unwrap(); }
        run(grant(), |effect| lane.stage(frame(), 0, resource, &mut donor, effect)).unwrap();
        run(grant(), |effect| lane.place_step(effect)).unwrap();
        let mut refused = false;
        for _ in 0..100 { if run(grant(), |effect| lane.hash_step(frame(), effect)).is_err() { refused = true; break; } }
        assert!(refused);
        assert!(!lane.content_hash_verified());
        lane.cancel();
        while !lane.terminal_is_empty() { settled(run(grant(), |effect| lane.close_step(4096, effect))).result.unwrap(); }
    }
    #[test]
    fn lane_cancellation_retires_unplaced_staging_owner() {
        let (resource, mut donor) = single_segment("abcd");
        let mut lane = lane::CandidateLane::new(frame(), 1, 4, 0);
        while lane.stage_demand(frame(), 0, resource, &donor).is_err() { run(grant(), |effect| lane.reserve_step(effect)).unwrap(); }
        run(grant(), |effect| lane.stage(frame(), 0, resource, &mut donor, effect)).unwrap();
        assert!(donor.terminal_is_empty());
        lane.cancel();
        assert!(lane.place_demand().is_err());
        assert!(!lane.all_segments_received());
        while !lane.terminal_is_empty() { settled(run(grant(), |effect| lane.close_step(4096, effect))).result.unwrap(); }
    }
    #[test]
    fn manifest_bound_lane_accepts_only_inspected_order_and_session() {
        use semio_ui_scene::SceneDoc;
        use semio_ui_retained_tree::tree::UiDocumentTree;
        use semio_ui_world_resources::{with_world_resource_owner, WorldManifestCursor, WorldManifestStep};
        use ui_contract::{UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision};
        let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/🔣️candidate-bank.json")).unwrap();
        let first = fixture["manifestAuthority"]["first"].as_str().unwrap();
        let second = fixture["manifestAuthority"]["second"].as_str().unwrap();
        let scene = semio_ui_scene::World3dScene::base("{}".into(), format!("{first}{second}"), "[]".into(), "{}".into()).split_lanes().0;
        let kind = semio_ui_scene::World3dSceneLane::Meshes;
        let owner0 = with_world_resource_owner("world", kind.body_key(), 0, str::to_owned).unwrap();
        let owner1 = with_world_resource_owner("world", kind.body_key(), 1, str::to_owned).unwrap();
        let resource0 = WindowResource::new("window", &owner0, first).unwrap();
        let resource1 = WindowResource::new("window", &owner1, second).unwrap();
        let page0 = WindowResourcePage { resource: resource0, index: 1 };
        let page1 = WindowResourcePage { resource: resource1, index: 1 };
        let container = || -> ui_contract::Component { semio_framework_value::serde_json::from_value(semio_framework_value::serde_json::json!({"type":"container","role":"plain"})).unwrap() };
        let surface = semio_ui_scene::encode(ui_contract::SurfaceKind::World3d, &scene).unwrap();
        let record = |id: u64, key: &str, component: ui_contract::Component, children: &[u64]| -> UiNodeRecord {
            let mut value = semio_framework_value::serde_json::json!({"id":id,"key":key,"children":children,"layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}});
            value["component"] = semio_framework_value::serde_json::to_value(component).unwrap();
            semio_framework_value::serde_json::from_value(value).unwrap()
        };
        let rows = vec![record(4, "world", ui_contract::Component::Surface(surface), &[5]), record(5, kind.body_key(), container(), &[6, 7]), record(6, &page0.key(), container(), &[]), record(7, &page1.key(), container(), &[])];
        let header = UiDocumentLeaseHeader { generation: 2, surface: ui_contract::SurfaceId::try_from("window").unwrap(), revision: UiRevision(3), root: UiNodeId(4), layout_epoch: 0, node_count: rows.len() };
        let mut document = UiDocumentTree::new(header).unwrap();
        for row in rows { document.try_upsert_record(row).unwrap(); }
        let reference = scene.lanes.iter().find(|reference| reference.lane == "meshes").unwrap();
        let manifest_grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: WorldManifestCursor::birth_copy_bytes().max(WorldManifestCursor::step_copy_bytes()), maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
        let (mut scan, _) = WorldManifestCursor::new(&document, 1, UiNodeId(4), "window", "world", kind, reference, manifest_grant).unwrap().unwrap();
        let mut manifest = Some(scan);
        {
            let mut unfinished = None;
            assert!(run(grant(), |effect| lane::manifest::ManifestBoundLane::birth(&mut manifest, &document, 1, &mut unfinished, effect)).is_err());
        }
        for _ in 0..4096 { if matches!(manifest.as_mut().unwrap().step(&document, 1, manifest_grant).unwrap(), WorldManifestStep::Complete) { break; } }
        assert_eq!(manifest.as_ref().unwrap().len(), 2);
        let expected_hash = manifest.as_ref().unwrap().expected_hash();
        let mut output = None;
        assert!(run(grant(), |effect| lane::manifest::ManifestBoundLane::birth(&mut manifest, &document, 2, &mut output, effect)).is_err());
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| lane::manifest::ManifestBoundLane::birth(&mut manifest, &document, 1, &mut output, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        run(grant(), |effect| lane::manifest::ManifestBoundLane::birth(&mut manifest, &document, 1, &mut output, effect)).unwrap();
        let mut bound = output.take().unwrap();
        let segment = |resource, owner: &str, text: &str| {
            let mut page = prepare_owner(resource, WindowResourceWitness::new(resource), 1, text, owner);
            let mut bank = CandidateBank::new(frame(), resource);
            while page.ready() { run(grant(), |effect| bank.append(frame(), &mut page, effect)).unwrap(); }
            let mut output = None;
            run(grant(), |effect| bank.transfer(frame(), resource, &mut output, effect)).unwrap();
            output.unwrap()
        };
        let mut donor0 = segment(resource0, &owner0, first);
        let mut donor1 = segment(resource1, &owner1, second);
        donor0.frontier.document_revision = 2;
        assert!(bound.rebind_demand(&document, 1, &donor1).is_err());
        assert!(bound.rebind_demand(&document, 2, &donor0).is_err());
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| bound.rebind_segment(&document, 1, &mut donor0, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert_eq!(donor0.frontier.document_revision, 2);
        run(grant(), |effect| bound.rebind_segment(&document, 1, &mut donor0, effect)).unwrap();
        assert_eq!(donor0.frontier.document_revision, 3);
        while bound.stage_demand(&document, 1, &donor0).is_err() { run(grant(), |effect| bound.reserve_step(&document, 1, effect)).unwrap(); }
        assert!(bound.stage_demand(&document, 2, &donor0).is_err());
        assert!(bound.stage_demand(&document, 1, &donor1).is_err());
        run(grant(), |effect| bound.stage(&document, 1, &mut donor0, effect)).unwrap();
        run(grant(), |effect| bound.place_step(&document, 1, effect)).unwrap();
        while bound.stage_demand(&document, 1, &donor1).is_err() { run(grant(), |effect| bound.reserve_step(&document, 1, effect)).unwrap(); }
        run(grant(), |effect| bound.stage(&document, 1, &mut donor1, effect)).unwrap();
        run(grant(), |effect| bound.place_step(&document, 1, effect)).unwrap();
        for _ in 0..100 { if bound.verified(&document, 1) { break; } run(grant(), |effect| bound.hash_step(&document, 1, effect)).unwrap(); }
        assert!(bound.verified(&document, 1));
        assert!(!bound.verified(&document, 2));
        {
            let mut owner_slot = Some(bound);
            let mut index_slot = None;
            assert!(run(grant(), |effect| lane::manifest::index::IndexedLane::birth(&mut owner_slot, &document, 2, &mut index_slot, effect)).is_err());
            assert!(matches!(run(RetainedCloneGrant::default(), |effect| lane::manifest::index::IndexedLane::birth(&mut owner_slot, &document, 1, &mut index_slot, effect)).unwrap(), RetainedCloneStep::Progress(_)));
            run(grant(), |effect| lane::manifest::index::IndexedLane::birth(&mut owner_slot, &document, 1, &mut index_slot, effect)).unwrap();
            let mut index = index_slot.take().unwrap();
            let (_, work) = index.demand(&document, 1).unwrap();
            assert!(matches!(with_effect(grant(), work - 1, &mut None, |effect| index.step(&document, 1, effect)).unwrap(), RetainedCloneStep::Progress(_)));
            for _ in 0..100 { if index.ready(&document, 1) { break; } run(grant(), |effect| index.step(&document, 1, effect)).unwrap(); }
            assert!(index.ready(&document, 1));
            let limits = semio_framework_pack_json_core::JsonReadLimits { maximum_bytes: 65536, maximum_allocation_bytes: 65536, maximum_depth: 8, maximum_items: 1024 };
            let mut wrong_lane = None;
            assert!(run(grant(), |effect| super::super::super::raster_sources::RasterSourcesParser::birth(&index, &document, 1, limits, &mut wrong_lane, effect)).is_err());
            let issuer = index.source_identity(&document, 1).unwrap();
            let mut index = { let moved = index; moved };
            assert_eq!(index.source_identity(&document, 1), Some(issuer));
            assert!(!index.ready(&document, 2));
            let expected = format!("{first}{second}");
            assert_eq!(index.len(&document, 1), Some(expected.len()));
            let identity = index.identity(&document, 1).unwrap();
            assert!(identity.0 == frame());
            assert_eq!(identity.2, expected_hash);
            assert_eq!(identity.3, expected.len());
            assert!(index.identity(&document, 2).is_none());
            for value in fixture["lane"]["indexOffsets"].as_array().unwrap() {
                let offset = value.as_u64().unwrap() as usize;
                if offset == expected.len() { assert!(index.span_at(&document, 1, offset).is_none()); continue; }
                let demand = index.lookup_demand(&document, 1, offset).unwrap();
                let work = index.lookup_work_demand(&document, 1, offset).unwrap();
                let span = with_effect(grant(), work, &mut None, |effect| {
                    assert!(semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand));
                    assert!(effect.performed(work).unwrap());
                    index.span_at(&document, 1, offset).unwrap().to_vec()
                });
                assert_eq!(span, expected.as_bytes()[offset..offset + span.len()]);
            }
            {
                use semio_framework_pack_json_core::JsonReadSource;
                let shallow = RetainedCloneGrant { maximum_depth: 0, ..grant() };
                assert!(index.json_source(&document, 1, shallow).is_none());
                let source = index.json_source(&document, 1, grant()).unwrap();
                assert_eq!(source.byte_len(), expected.len());
                assert_eq!(source.identity().unwrap().2, expected_hash);
                for offset in 0..expected.len() {
                    let work = source.byte_work_demand(offset).unwrap();
                    let byte = with_effect(grant(), work, &mut None, |effect| { assert!(effect.performed(work).unwrap()); source.byte_at(offset).unwrap() });
                    assert_eq!(byte, expected.as_bytes()[offset]);
                }
            }
            index.cancel();
            assert!(index.span_at(&document, 1, 0).is_none());
            while !index.terminal_is_empty() { settled(run(grant(), |effect| index.close_step(4096, effect))).result.unwrap(); }
        }
    }
    #[test]
    fn verified_pages_move_without_copy_and_retire() {
        let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../../🧪️tests/🔣️candidate-bank.json")).unwrap();
        assert_eq!(fixture["cases"][0]["pages"].as_u64(), Some(2));
        let first = format!("{}🦀{}", "a".repeat(4095), "a".repeat(WINDOW_RESOURCE_PAGE_BYTES - 4099));
        let source = format!("{}🦀", first);
        let resource = WindowResource::new("window", "surface/lane/0", &source).unwrap();
        let initial = WindowResourceWitness::new(resource);
        let mut bank = CandidateBank::new(frame(), resource);
        let mut page = prepare(resource, initial, 1, &first);
        let address = page.bytes.as_ref().unwrap().contiguous_at(0).unwrap().as_ptr();
        let stale = PageFrontier { document_generation: 99, ..frame() };
        assert!(bank.append_demand(stale, &page).is_err());
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| bank.append(frame(), &mut page, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(page.ready());
        while !bank.pages.original().unwrap().has_reserved_slot() { run(grant(), |effect| bank.append(frame(), &mut page, effect)).unwrap(); }
        let pages = bank.pages.original().unwrap();
        let required = bank.append_work_demand(frame(), &page).unwrap();
        assert_eq!(required, pages.push_reserved_source_work_demand().unwrap() + 1);
        let depth = bank.append_demand(frame(), &page).unwrap().depth;
        assert!(depth > 1);
        let shallow = RetainedCloneGrant { maximum_depth: depth - 1, ..grant() };
        assert!(matches!(run(shallow, |effect| bank.append(frame(), &mut page, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(matches!(with_effect(grant(), required - 1, &mut None, |effect| bank.append(frame(), &mut page, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(page.ready());
        assert_eq!(bank.page_count(), 0);
        while page.ready() { run(grant(), |effect| bank.append(frame(), &mut page, effect)).unwrap(); }
        assert!(!bank.is_complete());
        assert!(bank.transfer_demand(frame(), resource, true).is_err());
        assert!(bank.page(0).is_none());
        let mut duplicate = prepare(resource, initial, 1, &first);
        assert!(bank.append_demand(frame(), &duplicate).is_err());
        duplicate.cancel();
        while !duplicate.terminal_is_empty() { settled(run(grant(), |effect| duplicate.close_step(4096, effect))).result.unwrap(); }
        let mut last = prepare(resource, bank.witness, 2, "🦀");
        while last.ready() { run(grant(), |effect| bank.append(frame(), &mut last, effect)).unwrap(); }
        assert!(bank.is_complete());
        assert_eq!(bank.page_count(), 2);
        assert_eq!(bank.page(0).unwrap().contiguous_at(0).unwrap().as_ptr(), address);
        let span = bank.page(0).unwrap().contiguous_at(0).unwrap();
        assert_eq!(span.len(), 4096);
        assert!(std::str::from_utf8(span).is_err());
        assert_eq!(std::str::from_utf8(&bank.page(0).unwrap().iter().collect::<Vec<_>>()).unwrap(), first);
        let actual: Vec<u8> = (0..bank.page_count()).flat_map(|i| bank.page(i).unwrap().iter()).collect();
        assert_eq!(actual, source.as_bytes());
        assert_eq!(fixture["transfer"].as_array().unwrap().len(), 5);
        assert!(bank.transfer_demand(stale, resource, true).is_err());
        assert!(bank.transfer_demand(frame(), resource, false).is_err());
        let wrong = WindowResource { digest: resource.digest ^ 1, ..resource };
        assert!(bank.transfer_demand(frame(), wrong, true).is_err());
        let mut output = None;
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| bank.transfer(frame(), resource, &mut output, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(matches!(with_effect(grant(), 0, &mut None, |effect| bank.transfer(frame(), resource, &mut output, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(output.is_none());
        assert_eq!(bank.page(0).unwrap().contiguous_at(0).unwrap().as_ptr(), address);
        let demand = bank.transfer_demand(frame(), resource, true).unwrap();
        let exact = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: demand.depth };
        assert!(matches!(with_effect(exact, 1, &mut None, |effect| bank.transfer(frame(), resource, &mut output, effect)).unwrap(), RetainedCloneStep::Complete(_)));
        assert!(bank.terminal_is_empty());
        let mut segment = output.take().unwrap();
        assert!(segment.frontier() == frame());
        assert!(segment.resource() == resource);
        assert_eq!(segment.len(), source.len());
        assert_eq!(segment.page(0).unwrap().contiguous_at(0).unwrap().as_ptr(), address);
        segment.cancel();
        assert!(segment.page(0).is_none());
        while !segment.terminal_is_empty() { settled(run(grant(), |effect| segment.close_step(4096, effect))).result.unwrap(); }
    }
}
