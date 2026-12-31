//! 📄️ A verified resource page retains paid paged custody through cancellation.
use semio_framework_value::{paged::PagedBytes, PagedListReservationFailure, PagedListReservationOutcome, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneClose, retained_clone_grant_admits}};
use std::{mem::{ManuallyDrop, size_of}, cmp::max};
use semio_ui_retained_tree::tree::UiDocumentTree;
use semio_ui_world_resources::{WorldResourceText, WorldResourceTextCursor};
use ui_contract::window_resource::{WindowResourcePage, WindowResourcePageWitness, WindowResourceWitness};

type Bytes = PagedBytes<{usize::MAX}>;

/// 🪪️ The page remains bound to its exact window and document frontier.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PageFrontier { pub window_generation: u64, pub document_generation: u64, pub document_revision: u64, pub surface: u64 }

/// 📦️ A page is inaccessible until its original witness accepts all of its bytes.
pub struct PagedPageCheckpoint {
    frontier: PageFrontier,
    initial_witness: WindowResourceWitness,
    witness: WindowResourceWitness,
    page: Option<WindowResourcePageWitness>,
    bytes: ManuallyDrop<Option<Bytes>>,
    close: RetainedCloneClose,
    complete: bool,
    closing: bool,
    failed: bool,
    pending: [u8; 4],
    pending_len: usize,
    pending_pos: usize,
    cursor_bytes: usize,
}

fn invalid() -> ValueError { ValueError::invariant("scene resource paged page authority refused") }
fn reservation_failure(error: PagedListReservationFailure) -> ValueError {
    match error {
        PagedListReservationFailure::Work(error) => error,
        PagedListReservationFailure::Allocation { error, copied_bytes } => ValueError::literal(ValueRefusalKind::OwnershipLimit, error.reason).with_retained_progress(RetainedCloneProgress { copied_items: usize::from(copied_bytes != 0 || error.allocated_bytes != 0), copied_bytes, retained_capacity_bytes: error.allocated_bytes, ..Default::default() }),
    }
}
impl PagedPageCheckpoint {
    /// 🎟️ Binds the exact resource owner and the next page of its ordered witness.
    pub fn new(frontier: PageFrontier, witness: WindowResourceWitness, page: WindowResourcePage, window: &str, owner: &str) -> Result<Self, ValueError> {
        if !page.resource.matches_owner(window, owner) { return Err(invalid()); }
        let pending = witness.begin(page).map_err(|_| invalid())?;
        Ok(Self { frontier, initial_witness: witness, witness, page: Some(pending), bytes: ManuallyDrop::new(Some(Bytes::default())), close: Default::default(), complete: false, closing: false, failed: false, pending: [0; 4], pending_len: 0, pending_pos: 0, cursor_bytes: 0 })
    }
    pub fn len(&self) -> usize { self.bytes.as_ref().map_or(0, Bytes::len) }
    pub fn ready(&self) -> bool { self.complete && !self.closing && !self.failed && self.bytes.is_some() }
    fn current(&self, frontier: PageFrontier) -> Result<(), ValueError> { if self.frontier != frontier || self.closing || self.failed || self.complete { Err(invalid()) } else { Ok(()) } }
    /// 📏️ Quotes a bounded byte append and the exact scalar witness update.
    pub fn append_demand(&self, frontier: PageFrontier, text: &str) -> Result<RetirementDemand, ValueError> {
        self.append_demand_for(frontier, text, usize::MAX)
    }
    fn append_demand_for(&self, frontier: PageFrontier, text: &str, maximum_items: usize) -> Result<RetirementDemand, ValueError> {
        self.current(frontier)?;
        let bytes = self.bytes.as_ref().ok_or_else(invalid)?;
        let Some(ch) = text.chars().next() else { return Ok(RetirementDemand::default()) };
        if self.pending_len != 0 && (text.as_bytes().get(..self.pending_len) != Some(&self.pending[..self.pending_len])) { return Err(invalid()); }
        if !bytes.retained_bytes().has_reserved_slot() { return bytes.byte_backing_demand(); }
        let remaining = if self.pending_len == 0 { ch.len_utf8() } else { self.pending_len - self.pending_pos };
        let (_, mut demand, _) = bytes.retained_bytes().reserved_byte_span_quote(remaining.min(maximum_items)).map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<WindowResourcePageWitness>() + 4 + 2 * size_of::<usize>()).ok_or_else(invalid)?;
        demand.depth = max(demand.depth, 1);
        Ok(demand)
    }
    /// 🫗️ Appends a bounded prefix and commits the scalar witness only when complete.
    pub fn append(&mut self, frontier: PageFrontier, text: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<(usize, RetainedCloneProgress), ValueError> {
        self.current(frontier)?;
        let Some(ch) = text.chars().next() else { return Ok((0, RetainedCloneProgress::default())) };
        let maximum_items = effect.grant().maximum_items;
        if maximum_items == 0 { return Ok((0, RetainedCloneProgress::default())); }
        if maximum_items > 1 && self.pending_len == 0 {
            if let Some(prefix) = self.append_reserved_text(text, effect)? { return Ok(prefix); }
        }
        let demand = self.append_demand_for(frontier, text, maximum_items)?;
        if !retained_clone_grant_admits(effect.grant(), demand) { return Ok((0, RetainedCloneProgress::default())); }
        let bytes = self.bytes.as_mut().ok_or_else(invalid)?;
        if !bytes.retained_bytes().has_reserved_slot() {
            let turn = bytes.retained_bytes_mut().reserve_one_funded(effect);
            return match turn.result.map_err(reservation_failure)? {
                PagedListReservationOutcome::Denied => Ok((0, RetainedCloneProgress::default())),
                PagedListReservationOutcome::Ready(progress) => Ok((0, progress)),
            };
        }
        let mut scalar = [0; 4];
        let length = ch.encode_utf8(&mut scalar).len();
        let position = self.pending_pos;
        let (offered, quote, work) = bytes.retained_bytes().reserved_byte_span_quote((length - position).min(maximum_items)).map_err(ValueError::from)?;
        if offered == 0 || effect.remaining_work_units()? < work.saturating_add(length as u64) { return Ok((0, RetainedCloneProgress::default())); }
        let grant = effect.grant();
        let metadata = size_of::<WindowResourcePageWitness>() + 4 + 2 * size_of::<usize>();
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - metadata, ..grant };
        if child.maximum_items < offered || !retained_clone_grant_admits(child, quote) { return Ok((0, RetainedCloneProgress::default())); }
        let turn = bytes.retained_bytes_mut().append_reserved_byte_span_effect(&scalar[position..position + offered], &mut effect.nested(child));
        let Some((written, mut progress)) = turn.result? else { return Ok((0, RetainedCloneProgress::default())) };
        if written != offered { self.failed = true; return Err(invalid().with_retained_progress(progress)); }
        match effect.performed(length as u64) { Ok(true) => {}, Ok(false) => { self.failed = true; return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "resource page witness work refused").with_retained_progress(progress)); }, Err(error) => { self.failed = true; return Err(error.with_retained_progress(progress)); } }
        progress.copied_bytes += metadata;
        self.pending = scalar; self.pending_len = length; self.pending_pos = position + written;
        if self.pending_pos != length { return Ok((0, progress)); }
        if self.page.as_mut().ok_or_else(invalid)?.append(&text[..length]).is_err() { self.failed = true; return Err(invalid().with_retained_progress(progress)); }
        self.pending_len = 0; self.pending_pos = 0;
        Ok((length, progress))
    }
    fn append_reserved_text(&mut self, text: &str, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(usize, RetainedCloneProgress)>, ValueError> {
        let bytes = self.bytes.as_mut().ok_or_else(invalid)?;
        let grant = effect.grant();
        let metadata = size_of::<WindowResourcePageWitness>();
        let fixed_copy = metadata + 2 * size_of::<usize>();
        let requested = text.len().min(grant.maximum_items).min(grant.maximum_copy_bytes.saturating_sub(fixed_copy));
        let (offered, quote, work) = bytes.retained_bytes().reserved_byte_span_quote(requested).map_err(ValueError::from)?;
        if offered < 2 { return Ok(None); }
        let child = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - metadata, ..grant };
        if !retained_clone_grant_admits(child, quote) || !effect.performed(4)? { return Ok(None); }
        let path_work = work - offered as u64;
        let available = effect.remaining_work_units()?.saturating_sub(path_work) / 2;
        let count = text.floor_char_boundary(available.min(offered as u64) as usize);
        if count < 2 { return Ok(None); }
        if !effect.performed(count as u64)? { return Ok(None); }
        let prefix = &text[..count];
        let turn = bytes.retained_bytes_mut().append_reserved_byte_span_effect(prefix.as_bytes(), &mut effect.nested(child));
        let Some((written, mut progress)) = turn.result? else { return Ok(None) };
        if written != count { self.failed = true; return Err(invalid().with_retained_progress(progress)); }
        progress.copied_bytes += metadata;
        if self.page.as_mut().ok_or_else(invalid)?.append(prefix).is_err() { self.failed = true; return Err(invalid().with_retained_progress(progress)); }
        Ok(Some((written, progress)))
    }
    /// ➡️ Advances an authenticated retained text cursor without flattening its bytes.
    pub fn advance_cursor(&mut self, frontier: PageFrontier, cursor: &mut WorldResourceTextCursor, document: &UiDocumentTree, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.current(frontier)?;
        if cursor.page().is_none_or(|page| self.initial_witness.begin(page).is_err()) || document.generation() != frontier.document_generation || document.revision().0 < frontier.document_revision { return Err(invalid()); }
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < WorldResourceTextCursor::step_copy_bytes() || !effect.performed(cursor.next_work())? {
            return Ok(RetainedCloneStep::Progress(Default::default()));
        }
        match cursor.step(document, grant).map_err(|_| invalid())? {
            WorldResourceText::Advanced(progress) => Ok(RetainedCloneStep::Progress(progress)),
            WorldResourceText::Pending => Ok(RetainedCloneStep::Progress(Default::default())),
            WorldResourceText::End => self.finish(frontier, effect),
            WorldResourceText::Chunk(chunk) => {
                let metadata = size_of::<usize>();
                let Some(copy) = grant.maximum_copy_bytes.checked_sub(metadata) else { return Ok(RetainedCloneStep::Progress(Default::default())) };
                let child = RetainedCloneGrant { maximum_copy_bytes: copy, ..grant };
                let remaining = chunk.get(self.cursor_bytes..).ok_or_else(invalid)?;
                if remaining.is_empty() {
                    if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
                    let Some(mut progress) = cursor.commit_chunk(document, child).map_err(|_| invalid())? else { return Ok(RetainedCloneStep::Progress(Default::default())) };
                    self.cursor_bytes = 0;
                    progress.copied_bytes += metadata;
                    return Ok(RetainedCloneStep::Progress(progress));
                }
                let (written, mut progress) = self.append(frontier, remaining, &mut effect.nested(child))?;
                if written != 0 {
                    self.cursor_bytes += written;
                    progress.copied_bytes += metadata;
                }
                Ok(RetainedCloneStep::Progress(progress))
            }
        }
    }
    /// ✅️ The witness verifies the exact page extent and terminal segment digest.
    pub fn finish(&mut self, frontier: PageFrontier, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError> {
        self.current(frontier)?;
        if self.pending_len != 0 { return Err(invalid()); }
        let copied = size_of::<Option<WindowResourcePageWitness>>() + size_of::<WindowResourceWitness>() + size_of::<bool>();
        let demand = RetirementDemand { copy_bytes: copied, depth: 1, ..Default::default() };
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? == 0 { return Ok(RetainedCloneStep::Progress(Default::default())); }
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        let page = self.page.take().ok_or_else(invalid)?;
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() };
        if page.finish(&mut self.witness).is_err() { self.failed = true; return Err(invalid().with_retained_progress(progress)); }
        self.complete = true;
        Ok(RetainedCloneStep::Complete(progress))
    }
    /// 📤️ Transfers only verified page bytes and the advanced original witness.
    pub fn take(&mut self, frontier: PageFrontier, grant: RetainedCloneGrant) -> Option<(Bytes, WindowResourceWitness, RetainedCloneProgress)> {
        let copied = size_of::<Option<Bytes>>() + size_of::<WindowResourceWitness>();
        if self.frontier != frontier || !self.ready() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return None; }
        let bytes = self.bytes.take()?;
        Some((bytes, self.witness, RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() }))
    }
    pub fn cancel(&mut self) { self.closing = true; }
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> { self.close.next_owner_demands::<Bytes>(self.bytes.is_some(), &None, body) }
    /// ♻️ Returns partial or refused page backing under the original retirement effect.
    pub fn close_step(&mut self, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> semio_framework_value::OriginalRetirementPoll {
        if !self.closing { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }); }
        if !self.close.is_empty() { return self.close.step_granted(body, effect); }
        let turn = self.close.begin_granted(&mut self.bytes, effect);
        RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into), work: turn.work })
    }
    pub fn terminal_is_empty(&self) -> bool { self.bytes.is_none() && self.close.is_empty() }
}
impl Drop for PagedPageCheckpoint {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "paged resource page requires funded close"); if self.terminal_is_empty() { unsafe { ManuallyDrop::drop(&mut self.bytes) } } }
}

#[path = "🏦️bank/🦀️.rs"]
pub mod bank;

#[path = "🧵️content-frames/🦀️.rs"]
pub mod content_frames;

#[path = "⏩️receive/🦀️.rs"]
pub mod receive;

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::effect_fixture::{settled, with_effect};
    use semio_framework_value::retirement::controlled::ControlledRetirement;
    use ui_contract::window_resource::WindowResource;
    fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 } }
    fn frontier() -> PageFrontier { PageFrontier { window_generation: 1, document_generation: 2, document_revision: 3, surface: 4 } }
    fn run<T>(g: RetainedCloneGrant, f: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T { with_effect(g, 1_000_000, &mut None, f) }
    fn retire_page(page: &mut PagedPageCheckpoint) {
        page.cancel();
        for _ in 0..100_000 {
            if page.terminal_is_empty() { return; }
            settled(run(grant(), |effect| page.close_step(4096, effect))).result.unwrap();
        }
        panic!("page retirement stalled")
    }
    fn retire_bytes(bytes: Bytes) {
        let mut owner = ControlledRetirement::retain(bytes);
        for _ in 0..100_000 {
            if owner.terminal_is_empty() { return; }
            settled(run(grant(), |effect| owner.step(4096, effect))).result.unwrap();
        }
        panic!("byte retirement stalled")
    }
    #[test]
    fn neutral_pages_keep_verified_custody_and_reject_stale_generation() {
        let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../🧪️tests/🔣️paged-page.json")).unwrap();
        let window = fixture["window"].as_str().unwrap();
        let owner = fixture["owner"].as_str().unwrap();
        for row in fixture["cases"].as_array().unwrap() {
            let text = format!("{}{}", "a".repeat(row["prefixCount"].as_u64().unwrap_or(0) as usize), row["text"].as_str().unwrap());
            let text = text.as_str();
            if text.is_empty() { assert!(WindowResource::new(window, owner, text).is_none()); continue; }
            let resource = WindowResource::new(window, owner, text).unwrap();
            let page = WindowResourcePage { resource, index: 1 };
            let mut stage = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(resource), page, window, owner).unwrap();
            let stale = PageFrontier { document_generation: 99, ..frontier() };
            assert!(stage.append_demand(stale, text).is_err());
            let before = stage.len();
            let denied = run(RetainedCloneGrant::default(), |effect| stage.append(frontier(), text, effect)).unwrap();
            assert_eq!(denied, (0, RetainedCloneProgress::default()));
            assert_eq!(stage.len(), before);
            let mut at = 0;
            for _ in 0..100_000 {
                if at == text.len() { break; }
                let (written, _) = run(grant(), |effect| stage.append(frontier(), &text[at..], effect)).unwrap();
                at += written;
            }
            assert_eq!(at, text.len());
            assert!(stage.take(stale, grant()).is_none());
            run(grant(), |effect| stage.finish(frontier(), effect)).unwrap();
            let (bytes, witness, _) = stage.take(frontier(), grant()).unwrap();
            assert!(witness.next().is_none());
            assert_eq!(bytes.iter().collect::<Vec<_>>(), text.as_bytes());
            retire_bytes(bytes);
            assert!(stage.terminal_is_empty());
        }
    }
    #[test]
    fn retained_cursor_moves_authenticated_checkpoint_into_bank() {
        use semio_ui_retained_tree::tree::UiDocumentTree;
        use semio_ui_world_resources::{with_world_resource_owner, WorldResourceTextCursor};
        use ui_contract::{UiDocumentLeaseHeader, UiNodeId, UiNodeRecord, UiRevision, window_resource::WindowResource};
        use semio_framework_value::serde_json::{self, json};
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧪️tests/🔣️checkpoint-cursor.json")).unwrap();
        let window = fixture["window"].as_str().unwrap();
        let surface = fixture["surface"].as_str().unwrap();
        let first = fixture["first"]["repeat"].as_str().unwrap().repeat(fixture["first"]["count"].as_u64().unwrap() as usize);
        let second = fixture["second"].as_str().unwrap();
        let third = fixture["third"].as_str().unwrap();
        let expected = format!("{first}{second}{third}");
        let lane = semio_ui_scene::World3dSceneLane::Meshes;
        let owner = with_world_resource_owner(surface, lane.body_key(), 0, str::to_owned).unwrap();
        let resource = WindowResource::new(window, &owner, &expected).unwrap();
        assert_eq!(resource.bytes as u64, fixture["utf8Bytes"].as_u64().unwrap());
        assert_eq!(format!("{:016x}", resource.digest), fixture["fnv64"].as_str().unwrap());
        let page = WindowResourcePage { resource, index: 1 };
        let row = |id: u64, key: &str, component: serde_json::Value, children: &[u64]| -> UiNodeRecord {
            serde_json::from_value(json!({"id":id,"key":key,"component":component,"children":children,
                "layout":{"kind":"leaf","width":"hug","height":"hug"},"style":{},"activity":"idle","accessibility":{}})).unwrap()
        };
        let mut fragments = first.as_bytes().chunks(ui_contract::UI_TEXT_MAX_BYTES).map(|piece| std::str::from_utf8(piece).unwrap()).collect::<Vec<_>>();
        fragments.extend([second, third]);
        let children = (2..2 + fragments.len() as u64).collect::<Vec<_>>();
        let document_at = |revision| {
            let header = UiDocumentLeaseHeader { generation: frontier().document_generation, surface: ui_contract::SurfaceId::try_from(window).unwrap(), revision: UiRevision(revision), root: UiNodeId(1), layout_epoch: 0, node_count: 1 + fragments.len() };
            let mut document = UiDocumentTree::new(header).unwrap();
            document.try_upsert_record(row(1, &page.key(), json!({"type":"container","role":"plain"}), &children)).unwrap();
            for (&id, &value) in children.iter().zip(&fragments) {
                document.try_upsert_record(row(id, &format!("piece-{id}"), json!({"type":"text","value":value}), &[])).unwrap();
            }
            document
        };
        let document = document_at(frontier().document_revision);
        let (mut cursor, _) = WorldResourceTextCursor::new(&document, UiNodeId(1), page, grant()).unwrap().unwrap();
        let mut stage = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(resource), page, window, &owner).unwrap();
        let stale = PageFrontier { document_generation: 99, ..frontier() };
        assert!(run(grant(), |effect| stage.advance_cursor(stale, &mut cursor, &document, effect)).is_err());
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| stage.advance_cursor(frontier(), &mut cursor, &document, effect)).unwrap(), RetainedCloneStep::Progress(progress) if progress == RetainedCloneProgress::default()));
        let one_item = RetainedCloneGrant { maximum_items: 1, ..grant() };
        for _ in 0..50_000 {
            if matches!(run(one_item, |effect| stage.advance_cursor(frontier(), &mut cursor, &document, effect)).unwrap(), RetainedCloneStep::Complete(_)) { break; }
        }
        let mut bank = self::bank::CandidateBank::new(frontier(), resource);
        for _ in 0..64 {
            if matches!(run(grant(), |effect| bank.append(frontier(), &mut stage, effect)).unwrap(), RetainedCloneStep::Complete(_)) { break; }
        }
        assert!(stage.terminal_is_empty());
        assert!(bank.is_complete());
        assert_eq!(bank.page(0).unwrap().iter().collect::<Vec<_>>(), expected.as_bytes());
        bank.cancel();
        for _ in 0..50_000 {
            if bank.terminal_is_empty() { break; }
            if let RetainedWorkPoll::Complete(outcome) = run(grant(), |effect| bank.close_step(0, effect)) { outcome.result.unwrap(); }
        }
        assert!(bank.terminal_is_empty());

        let mut receiver = super::receive::PagedSegmentReceiver::new(frontier(), resource);
        let fresh = document_at(frontier().document_revision + 1);
        let foreign = document_at(frontier().document_revision);
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| receiver.begin_page(&document, UiNodeId(1), page, window, &owner, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(!receiver.has_active_page());
        run(grant(), |effect| receiver.begin_page(&document, UiNodeId(1), page, window, &owner, effect)).unwrap();
        for _ in 0..128 { run(one_item, |effect| receiver.advance_page(&document, effect)).unwrap(); }
        assert!(run(grant(), |effect| receiver.advance_page(&fresh, effect)).is_err());
        assert!(run(grant(), |effect| receiver.advance_page(&foreign, effect)).is_err());
        assert_eq!(receiver.next_page(), Some(1));
        for _ in 0..50_000 {
            if receiver.discard_page_demand(0).unwrap().is_none() { break; }
            if let RetainedWorkPoll::Complete(outcome) = run(grant(), |effect| receiver.discard_page_step(0, effect)) { outcome.result.unwrap(); }
        }
        run(grant(), |effect| receiver.clear_discarded_page(effect)).unwrap();
        assert!(!receiver.has_active_page());
        assert!(matches!(run(grant(), |effect| receiver.begin_page(&fresh, UiNodeId(1), page, window, &owner, effect)).unwrap(), RetainedCloneStep::Complete(_)));
        for _ in 0..50_000 {
            if matches!(run(one_item, |effect| receiver.advance_page(&fresh, effect)).unwrap(), RetainedCloneStep::Complete(_)) { break; }
        }
        assert_eq!(receiver.next_page(), None);
        let mut output = None;
        assert!(matches!(run(RetainedCloneGrant::default(), |effect| receiver.transfer(&mut output, effect)).unwrap(), RetainedCloneStep::Progress(_)));
        assert!(output.is_none());
        assert!(matches!(run(grant(), |effect| receiver.transfer(&mut output, effect)).unwrap(), RetainedCloneStep::Complete(_)));
        assert!(receiver.terminal_is_empty());
        let mut output = output.unwrap();
        assert_eq!(output.resource(), resource);
        assert_eq!(output.page(0).unwrap().iter().collect::<Vec<_>>(), expected.as_bytes());
        output.cancel();
        for _ in 0..50_000 {
            if output.terminal_is_empty() { break; }
            if let RetainedWorkPoll::Complete(outcome) = run(grant(), |effect| output.close_step(0, effect)) { outcome.result.unwrap(); }
        }
        assert!(output.terminal_is_empty());

    }
    #[test]
    fn funded_text_blocks_preserve_exact_scalar_stream() {
        let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("../🧪️tests/🔣️checkpoint-cursor.json")).unwrap();
        let first = fixture["first"]["repeat"].as_str().unwrap().repeat(fixture["first"]["count"].as_u64().unwrap() as usize);
        let text = format!("{first}{}{}", fixture["second"].as_str().unwrap(), fixture["third"].as_str().unwrap());
        let resource = ui_contract::window_resource::WindowResource::new("window", "surface/lane/0", &text).unwrap();
        assert_eq!(format!("{:016x}", resource.digest), fixture["fnv64"].as_str().unwrap());
        let mut stage = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(resource), WindowResourcePage { resource, index: 1 }, "window", "surface/lane/0").unwrap();
        let mut at = 0;
        let mut turns = 0;
        let batch = RetainedCloneGrant { maximum_items: 64, ..grant() };
        for _ in 0..50_000 {
            if at == text.len() { break; }
            let (written, progress) = run(batch, |effect| stage.append(frontier(), &text[at..], effect)).unwrap();
            assert!(progress.copied_items <= batch.maximum_items);
            at += written;
            assert!(text.is_char_boundary(at));
            turns += 1;
        }
        assert_eq!(at, text.len());
        assert!(turns < text.len() / 8);
        run(grant(), |effect| stage.finish(frontier(), effect)).unwrap();
        let (bytes, _, _) = stage.take(frontier(), grant()).unwrap();
        assert_eq!(bytes.iter().collect::<Vec<_>>(), text.as_bytes());
        retire_bytes(bytes);
    }
    #[test]
    fn multibyte_scalar_straddles_backing_and_bad_digest_refuses() {
        let text = format!("{}🦀", "a".repeat(4095));
        let mut resource = WindowResource::new("window", "surface/lane/0", &text).unwrap();
        resource.digest ^= 1;
        let mut stage = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(resource), WindowResourcePage { resource, index: 1 }, "window", "surface/lane/0").unwrap();
        let mut at = 0;
        for _ in 0..50_000 {
            if at == text.len() { break; }
            at += run(grant(), |effect| stage.append(frontier(), &text[at..], effect)).unwrap().0;
        }
        assert_eq!(at, text.len());
        assert!(run(grant(), |effect| stage.finish(frontier(), effect)).is_err());
        assert!(stage.take(frontier(), grant()).is_none());
        retire_page(&mut stage);
    }
    #[test]
    fn partial_page_cancellation_retires_backing() {
        let text = "long 水 page";
        let resource = WindowResource::new("window", "surface/lane/0", text).unwrap();
        let mut stage = PagedPageCheckpoint::new(frontier(), WindowResourceWitness::new(resource), WindowResourcePage { resource, index: 1 }, "window", "surface/lane/0").unwrap();
        for _ in 0..20 { if stage.len() != 0 { break; } run(grant(), |effect| stage.append(frontier(), text, effect)).unwrap(); }
        assert!(stage.len() > 0);
        assert!(stage.take(frontier(), grant()).is_none());
        retire_page(&mut stage);
    }
}
