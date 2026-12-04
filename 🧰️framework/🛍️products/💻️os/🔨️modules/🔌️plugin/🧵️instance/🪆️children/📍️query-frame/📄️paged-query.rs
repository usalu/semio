//! 📍️ Original-bound paged child query and its Store source authority.
use semio_framework_job::StepContext;
use semio_framework_value::retained_clone::RetainedCloneProgress;
use semio_plugin_decl_app::ArtifactApp;

struct PagedChildSourceBinding {
    parent: [u8; 256],
    parent_len: usize,
    issuer: usize,
    snapshot: usize,
    generation: u64,
    revision: [u8; 32],
}
impl PagedChildSourceBinding {
    fn new(parent: &str, issuer: usize, snapshot: usize, generation: u64, revision: [u8; 32]) -> Self {
        let mut bytes = [0; 256];
        bytes[..parent.len()].copy_from_slice(parent.as_bytes());
        Self { parent: bytes, parent_len: parent.len(), issuer, snapshot, generation, revision }
    }
    fn matches(&self, parent: &str, issuer: usize, snapshot: usize, generation: u64, revision: [u8; 32]) -> bool {
        self.parent_len == parent.len() && &self.parent[..self.parent_len] == parent.as_bytes() && self.issuer == issuer && self.snapshot == snapshot && self.generation == generation && self.revision == revision
    }
}

/// 🧺️ A preborn Original-bound owner of independently paid typed projection pages.
pub struct OwnedPagedChildQuery {
    frame: semio_framework_composition_admission::OwnedPagedChildRestoreProjection,
    binding: Option<semio_framework_job::OriginalSourceBinding>,
    source: Option<PagedChildSourceBinding>,
    closing: bool,
    failed: bool,
}
impl OwnedPagedChildQuery {
    /// 🌱️ Creates only inline page headers; no heap backing is acquired.
    pub fn empty() -> Self { Self { frame: semio_framework_composition_admission::OwnedPagedChildRestoreProjection::empty(), binding: None, source: None, closing: false, failed: false } }
    /// 🏁️ Confirms every page, root pin and Original caller binding have retired.
    pub fn terminal_is_empty(&self) -> bool { self.frame.terminal_is_empty() && self.binding.is_none() && self.source.is_none() && !self.closing && !self.failed }
    /// ♻️ Returns one page per funded Original retirement turn, then releases both bindings.
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
        if self.terminal_is_empty() { return Ok(true) }
        if !self.binding.is_some_and(|binding| binding.matches(cx)) { return Err(ValueError::invariant("paged child query changed its original caller").into()) }
        if cx.retirement_should_yield() { return Ok(false) }
        if !self.closing {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(false) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); self.closing = true; return Ok(false)
        }
        if !self.frame.terminal_is_empty() {
            let demand = if let Some(bytes) = self.frame.next_discard_copy_bytes() {
                RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }
            } else {
                let bytes = self.frame.next_release_bytes().ok_or_else(|| ValueError::invariant("paged child query has no releasable page"))?;
                RetirementDemand { copy_bytes: semio_framework_composition_admission::OwnedPagedChildRestoreProjection::page_release_copy_bytes(), release_bytes: bytes, depth: 1, ..Default::default() }
            };
            semio_framework_job::close_original_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(semio_plugin_decl_surface::close_owned_child_projection_page_paid(&mut self.frame, effect)))?;
            return Ok(false)
        }
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>() + std::mem::size_of::<Option<PagedChildSourceBinding>>() + 2 * std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_retained_step(cx, demand, |_| {
            self.binding = None; self.source = None; self.closing = false; self.failed = false;
            RetainedWorkOutcome { result: Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })), work: 1 }
        })?;
        Ok(self.terminal_is_empty())
    }
}

impl Drop for OwnedPagedChildQuery {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "paged child query requires paid close") }
}


    pub fn admit_paged_child_query_page(owner: &mut OwnedPagedChildQuery, cx: &mut StepContext<'_>) -> Result<bool, semio_framework_job::OriginalTurnFailure> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        if owner.closing || owner.failed { return Err(ValueError::invariant("paged child query is closing or requires failed-page retirement").into()) }
        if owner.binding.is_some_and(|binding| !binding.matches(cx)) { return Err(ValueError::invariant("paged child query changed its original caller").into()) }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false) }
        if owner.binding.is_none() {
            let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) { return Ok(false) }
            let binding = semio_framework_job::OriginalSourceBinding::borrow(cx);
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
            cx.consume_fuel(1); owner.binding = Some(binding); return Ok(false)
        }
        if owner.frame.ready() { return Ok(true) }
        let demand = RetirementDemand { copy_bytes: semio_framework_composition_admission::OwnedPagedChildRestoreProjection::page_birth_copy_bytes() + 2 * std::mem::size_of::<bool>(), capacity_bytes: semio_framework_composition_admission::OwnedPagedChildRestoreProjection::page_birth_bytes(), depth: 1, ..Default::default() };
        if cx.retained_grant().maximum_items < 3 || !cx.retained_work_can_enter(demand) { return Ok(false) }
        let flag = RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<bool>(), ..Default::default() };
        cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = true;
        let grant = cx.retained_grant();
        let turn = cx.with_original_effect(grant, |_, effect| semio_plugin_decl_surface::admit_owned_child_projection_page_paid(&mut owner.frame, effect))?;
        if let Some((turn, _)) = turn { semio_framework_job::receive_original_retained_work(cx, turn)?; }
        if !cx.retained_work_can_enter(RetirementDemand { copy_bytes: flag.copied_bytes, depth: 1, ..Default::default() }) { return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "paged child query must retire its uncertain allocation").into()) }
        cx.consume_retained(flag)?; cx.consume_fuel(1); owner.failed = false;
        Ok(owner.frame.ready())
    }

    pub fn child_row_with_paged_query_paid<A: ArtifactApp>(root: &store::ArtifactStore<A::Snapshot, A::Mutation>, read: &store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, owner: &mut OwnedPagedChildQuery, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, cx: &mut StepContext<'_>) -> Result<Option<semio_plugin_decl_surface::ChildRowQueryStep>, semio_framework_job::OriginalTurnFailure> {
        if owner.closing || owner.failed || !owner.frame.ready() || !owner.binding.is_some_and(|binding| binding.matches(cx)) { return Err(semio_framework_value::ValueError::invariant("paged child query is not ready for its original caller").into()) }
        if cx.is_cancelled() || cx.should_yield() { return Ok(None) }
        if !output.terminal_is_empty() { return Err(semio_framework_value::ValueError::invariant("paged child query output is occupied").into()) }
        if owner.source.is_none() {
            use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
            if parent_id.is_empty() || parent_id.len() > 256 || A::DOCUMENT_SCHEMA.len() > 256 { return Err(ValueError::invariant("paged child query parent identity is invalid").into()) }
            let source_work = (2 * (parent_id.len() + A::DOCUMENT_SCHEMA.len()) + 512) as u64;
            let capture = RetirementDemand { copy_bytes: std::mem::size_of::<Option<PagedChildSourceBinding>>(), depth: 1, ..Default::default() };
            if cx.fuel_remaining() < source_work || cx.retained_grant().maximum_items == 0 || !cx.retained_work_can_enter(capture) { return Ok(None) }
            cx.consume_fuel(source_work);
            let generation = root.cursor.generation(&root.wire);
            let revision = root.cursor.content_revision(&root.wire);
            if root.log.envelope_detached || root.log.envelope.id != parent_id || root.log.envelope.schema != A::DOCUMENT_SCHEMA
                || !root.owners.snapshot_read_leases.owns_read(read) || !read.commit_authority_matches(generation, revision)
                || !read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()))
            { return Err(ValueError::invariant("paged child query source is stale or foreign").into()) }
            let issuer = root.owners.snapshot_read_leases.identity();
            let snapshot = std::ptr::from_ref(root.snapshot_ref()) as usize;
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: capture.copy_bytes, ..Default::default() })?;
            owner.source = Some(PagedChildSourceBinding::new(parent_id, issuer, snapshot, generation, revision));
            return Ok(None)
        }
        let source = owner.source.as_ref().expect("paged child source checked");
        let grant = cx.retained_grant();
        let mut progress = RetainedCloneProgress::default();
        let Some((turn, _)) = cx.with_original_effect(grant, |_, effect| child_row_for_parent_paged_paid::<A>(root, read, parent_id, index, &mut owner.frame, source, output, effect, &mut progress))? else { return Ok(None) };
        cx.consume_retained(progress)?;
        Ok(Some(turn.result?))
    }

    /// 🧵️ Copies one row from this exact retained Store read through paid pages under the caller's Original effect.
    /// A later host handoff must revalidate the session and committed frontier while retaining its write gate.
    fn child_row_for_parent_paged_paid<A: ArtifactApp>(root: &store::ArtifactStore<A::Snapshot, A::Mutation>, read: &store::os_store::snapshot_read::SnapshotRead<A::Snapshot>, parent_id: &str, index: usize, frame: &mut semio_framework_composition_admission::OwnedPagedChildRestoreProjection, source: &PagedChildSourceBinding, output: &mut semio_plugin_decl_surface::InlineChildRowSlot, effect: &mut semio_framework_value::RetainedAllocationEffect<'_>, progress: &mut semio_framework_value::RetainedCloneProgress) -> semio_framework_value::RetainedWorkOutcome<semio_plugin_decl_surface::ChildRowQueryStep, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedWorkOutcome, ValueError, ValueRefusalKind};
        use semio_plugin_decl_surface::ChildRowQueryStep;
        let start = effect.performed_work();
        *progress = semio_framework_value::RetainedCloneProgress::default();
        let result = (|| {
            if !output.terminal_is_empty() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query output is occupied")) }
            let generation = root.cursor.generation(&root.wire);
            let revision = root.cursor.content_revision(&root.wire);
            let projection_demand = A::owned_child_projection_paid_demand().ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "app did not quote an owned child projection"))?;
            if parent_id.is_empty() || parent_id.len() > 256 || A::DOCUMENT_SCHEMA.len() > 256 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query parent identity is invalid")) }
            let source_work = (4 * (parent_id.len() + A::DOCUMENT_SCHEMA.len()) + 32) as u64;
            if effect.remaining_work_units()? < source_work { return Ok(ChildRowQueryStep::Pending) }
            if !effect.performed(source_work)? { return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "child query source check exceeded work")) }
            let valid = || !root.log.envelope_detached && root.log.envelope.id == parent_id && root.log.envelope.schema == A::DOCUMENT_SCHEMA
                && root.cursor.generation(&root.wire) == generation && root.cursor.content_revision(&root.wire) == revision
                && root.owners.snapshot_read_leases.owns_read(read) && read.commit_authority_matches(generation, revision)
                && read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()));
            if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source is stale or foreign")) }
            if !source.matches(parent_id, root.owners.snapshot_read_leases.identity(), std::ptr::from_ref(root.snapshot_ref()) as usize, generation, revision) { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "paged child query changed its root source")) }
            let snapshot = read.try_get().ok_or_else(|| ValueError::literal(ValueRefusalKind::InvariantViolated, "child query read is absent"))?;
            let before = effect.performed_work();
            let selected = A::child_restore_row_owned_paged(snapshot, index, frame, effect, progress);
            if selected.work != effect.performed_work().saturating_sub(before) || progress.copied_items > 1 || progress.copied_bytes > projection_demand.copy_bytes || progress.copied_bytes > effect.grant().maximum_copy_bytes || progress.retained_capacity_bytes != 0 || progress.released_bytes != 0 { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "scoped child query receipt exceeds its grant")) }
            if !valid() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source changed during projection")) }
            let Some(row) = selected.result? else { return Ok(ChildRowQueryStep::Pending) };
            let Some((slot, fields)) = row else { return Ok(ChildRowQueryStep::End) };
            let copied = semio_plugin_decl_surface::copy_child_row_fields_paid(slot, fields, projection_demand.copy_bytes, output, effect, progress);
            let step = copied.result?;
            if step == ChildRowQueryStep::Ready {
                if root.log.envelope_detached || root.log.envelope.id != parent_id || root.log.envelope.schema != A::DOCUMENT_SCHEMA
                    || root.cursor.generation(&root.wire) != generation || root.cursor.content_revision(&root.wire) != revision
                    || !root.owners.snapshot_read_leases.owns_read(read) || !read.commit_authority_matches(generation, revision)
                    || !read.try_get().is_some_and(|snapshot| std::ptr::eq(snapshot, root.snapshot_ref()))
                { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "child query source changed before handoff")) }
                output.publish_staged()?;
                progress.copied_bytes += 1;
            }
            Ok(step)
        })();
        RetainedWorkOutcome { result, work: effect.performed_work().saturating_sub(start) }
    }

#[cfg(test)]
mod paged_child_source_tests {
    use super::PagedChildSourceBinding;

    #[test]
    fn root_source_matches_all_neutral_identity_axes() {
        let law: serde_json::Value = serde_json::from_str(include_str!("🔐️root-source.json")).unwrap();
        let number = |row: &serde_json::Value, field: &str| row[field].as_u64().unwrap() as usize;
        let source = PagedChildSourceBinding::new(law["parent"].as_str().unwrap(), number(&law, "issuer"), number(&law, "snapshot"), number(&law, "generation") as u64, [number(&law, "revisionByte") as u8; 32]);
        for row in law["cases"].as_array().unwrap() {
            assert_eq!(source.matches(row["parent"].as_str().unwrap(), number(row, "issuer"), number(row, "snapshot"), number(row, "generation") as u64, [number(row, "revisionByte") as u8; 32]), row["accepted"].as_bool().unwrap(), "{}", row["name"]);
        }
    }
}
