//! 📖️ JSON reads on exact retained tool-run pages, without assembling a contiguous payload.

use semio_framework_pack_json::JsonReadSource;
use semio_framework_tool_run::{ToolRunIdentity, payload_stream::ToolRunPayloadView};
use semio_framework_tool_run_presentation::ToolRunCapturedView;
use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, RetirementDemand, ValueError, ValueRefusalKind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, retained_clone_grant_admits}};
use std::mem::size_of;

#[derive(Clone, Copy)]
pub struct ToolRunPayloadJsonSource<'a> {
    payload: ToolRunPayloadView<'a>,
}

impl<'a> ToolRunPayloadJsonSource<'a> {
    /// 🛂️ Admits only complete pages owned by the exact producing run.
    pub fn new(payload: ToolRunPayloadView<'a>, identity: ToolRunIdentity) -> Result<Self, ValueError> {
        if !payload.complete() || payload.source_identity() != identity {
            return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "JSON payload has no complete matching tool run"));
        }
        Ok(Self { payload })
    }

    fn span(&self, index: usize) -> Option<&'a [u8]> {
        let (page, offset) = self.payload.page_for_offset(index)?;
        let grant = self.payload.page_lookup_work_demand(page).ok()?;
        let (bytes, _) = self.payload.borrow_page(page, grant).ok()??;
        bytes.get(offset..)
    }
}

impl JsonReadSource for ToolRunPayloadJsonSource<'_> {
    fn byte_len(&self) -> usize { self.payload.total_bytes() }

    fn byte_at(&self, index: usize) -> Option<u8> {
        self.span(index)?.first().copied()
    }

    fn byte_work_demand(&self, index: usize) -> Result<u64, ValueError> {
        Ok(self.byte_span_work_demand(index)?.unwrap_or(1))
    }

    fn byte_span_at(&self, index: usize) -> Option<&[u8]> {
        self.span(index)
    }

    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> {
        self.payload.page_for_offset(index).map(|(page, _)| self.payload.page_lookup_work_demand(page).map(|work| work.max(1))).transpose()
    }
}

#[derive(semio_framework_value::RetireOwned)]
pub struct CapturedPayloadJsonSource {
    capture: ToolRunCapturedView,
}

impl CapturedPayloadJsonSource {
    /// 📐️ Quotes duplication and stable ownership for a complete original payload.
    pub fn capture_quote(original: &ToolRunCapturedView) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        let view = original.borrowed_view();
        let Some(payload) = view.payload.filter(|payload| payload.complete()) else { return Ok(None) };
        ToolRunPayloadJsonSource::new(payload, view.identity)?;
        let bytes = ToolRunCapturedView::capture_copy_bytes() + size_of::<Self>() + size_of::<Box<Self>>();
        let demand = RetirementDemand { copy_bytes: bytes, capacity_bytes: size_of::<Self>(), depth: 1, ..Default::default() };
        let work = original.duplicate_work_demand()?.checked_add(1).ok_or_else(|| ValueError::invariant("JSON payload capture work overflow"))?;
        Ok(Some((demand, work)))
    }

    /// 🧷️ Owns the exact paid original payload at a stable address.
    pub fn capture(original: &ToolRunCapturedView, identity: ToolRunIdentity, publication: u64, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<(Box<Self>, RetainedCloneProgress)>, ValueError> {
        let before = effect.performed_work();
        let result = (|| {
            let Some((demand, work)) = Self::capture_quote(original)? else { return Ok(None) };
            let view = original.borrowed_view();
            if !matches_publication((view.identity, view.payload.map(|payload| payload.publication())), (identity, publication)) {
                return Err(ValueError::invariant("JSON payload capture differs from the requested publication"));
            }
            if effect.grant().maximum_items < 2 || !effect.funds(demand, work)? { return Ok(None) }
            if !effect.performed(1)? { return Err(ValueError::invariant("JSON payload capture exceeded its admission work")) }
            let (capture, mut progress) = original.duplicate(effect)?;
            let source = Box::new(Self { capture });
            progress.copied_items += 1;
            progress.copied_bytes = demand.copy_bytes;
            progress.retained_capacity_bytes += demand.capacity_bytes;
            Ok(Some((source, progress)))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📏️ Quotes the original capture moved into this retained source.
    pub fn admission_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self>(), depth: 1, ..Default::default() }
    }

    /// 🎫️ Binds the paid source to a complete immutable capture for the selected run.
    pub fn admit(capture: ToolRunCapturedView, identity: ToolRunIdentity, grant: RetainedCloneGrant) -> Result<(Self, RetainedCloneProgress), (ValueError, ToolRunCapturedView)> {
        let demand = Self::admission_demand();
        if !retained_clone_grant_admits(grant, demand) {
            return Err((ValueError::literal(ValueRefusalKind::OwnershipLimit, "JSON payload capture is not funded"), capture));
        }
        let view = capture.borrowed_view();
        if view.identity != identity || view.payload.and_then(|payload| ToolRunPayloadJsonSource::new(payload, identity).ok()).is_none() {
            return Err((ValueError::invariant("JSON payload capture differs from the requested run"), capture));
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() };
        Ok((Self { capture }, progress))
    }

    /// 🪪️ Returns the full immutable publication identity without reading payload bytes.
    pub fn identity(&self) -> ToolRunIdentity { self.capture.borrowed_view().identity }

    /// 🔢️ Returns the publication of this same immutable complete payload.
    pub fn publication(&self) -> u64 { self.capture.borrowed_view().payload.expect("admitted payload").publication() }

    /// 📄️ Borrows the exact immutable payload retained by this source.
    pub fn payload(&self) -> ToolRunPayloadView<'_> { self.capture.borrowed_view().payload.expect("admitted payload") }

    fn source(&self) -> Option<ToolRunPayloadJsonSource<'_>> {
        let view = self.capture.borrowed_view();
        ToolRunPayloadJsonSource::new(view.payload?, view.identity).ok()
    }
}

fn matches_publication(observed: (ToolRunIdentity, Option<u64>), expected: (ToolRunIdentity, u64)) -> bool {
    observed == (expected.0, Some(expected.1))
}

impl JsonReadSource for CapturedPayloadJsonSource {
    fn byte_len(&self) -> usize { self.source().map_or(0, |source| source.byte_len()) }

    fn byte_at(&self, index: usize) -> Option<u8> {
        self.source()?.byte_at(index)
    }

    fn byte_work_demand(&self, index: usize) -> Result<u64, ValueError> {
        self.source().ok_or_else(|| ValueError::invariant("retained JSON payload disappeared"))?.byte_work_demand(index)
    }

    fn byte_span_at(&self, index: usize) -> Option<&[u8]> {
        self.source()?.span(index)
    }

    fn byte_span_work_demand(&self, index: usize) -> Result<Option<u64>, ValueError> {
        self.source().ok_or_else(|| ValueError::invariant("retained JSON payload disappeared"))?.byte_span_work_demand(index)
    }
}


#[cfg(test)]
mod tests {
    use super::{matches_publication, ToolRunIdentity};
    use semio_framework_tool_run::ToolRunId;

    #[test]
    fn captured_payload_identity_cases() {
        let exact = ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, [1; 32]);
        for row in include_str!("🧪️tests/🧪️payload-publication.csv").lines().skip(1) {
            let fields: Vec<_> = row.split(',').collect();
            let version = ToolRunIdentity {
                id: ToolRunId { app_instance_id: fields[0].parse().unwrap(), run: fields[1].parse().unwrap() },
                generation: fields[2].parse().unwrap(),
                base_revision: [fields[3].parse().unwrap(); 32],
            };
            assert_eq!(matches_publication((version, fields[4].parse().ok()), (exact, 7)), fields[5] == "true", "{row}");
        }
    }
}
