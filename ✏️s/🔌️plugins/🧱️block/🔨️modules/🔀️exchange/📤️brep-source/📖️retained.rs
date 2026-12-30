//! 📖️ One operation-owned, bounded retained source probe.
use super::*;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
#[path = "range-transfer.rs"]
mod range_transfer;
use range_transfer::{CurrentByteRangeRequest, RangeTransfer};
use semio_s_plugin_block_hubs::brep::SourceCarrierLocator;

pub(super) struct FoundSource { pub index: usize, pub range: std::ops::Range<usize>, id: [u8; 1024], id_len: usize }
impl FoundSource {
    pub fn name(&self) -> &str { std::str::from_utf8(&self.id[..self.id_len]).expect("validated source id") }
}

#[derive(Default)]
pub(super) struct RetainedRead {
    transfer: RangeTransfer,
    request: Option<CurrentByteRangeRequest>,
    ready: Option<(Source, Option<FoundSource>)>,
    instance: u32,
}

impl RetainedRead {
    pub fn idle(&self) -> bool { self.request.is_none() && self.transfer.is_idle() }
    pub fn demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(request) = self.request.as_ref() {
            return Ok(RetirementDemand { copy_bytes: std::mem::size_of::<Option<CurrentByteRangeRequest>>(), release_bytes: request.url.capacity(), depth: 1, ..Default::default() });
        }
        self.transfer.close_demand(body)
    }
    pub fn work_demand(&self, probe: Option<&SourceProbe>, url: &str, body: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(request)=self.request.as_ref() { return Ok(RangeTransfer::send_demand(request)); }
        if !self.transfer.is_idle() { return self.transfer.close_demand(body); }
        let range=if let Some(probe)=probe { probe.next_range().ok() } else {
            semio_framework_replication_mutation::parse_byte_file_url(url)
                .and_then(|file|usize::try_from(file.byte_size).ok())
                .and_then(|length|SourceCarrierLocator::new(length).ok())
                .and_then(|locator|locator.next_range().ok().flatten())
        };
        if range.is_none_or(|range|range.is_empty() || range.len()>65_536) { return Ok(Default::default()); }
        Ok(RetirementDemand { copy_bytes: url.len().checked_add(std::mem::size_of::<Option<CurrentByteRangeRequest>>()).ok_or_else(|| ValueError::invariant("range request extent overflow"))?, capacity_bytes: url.len(), depth: 1, ..Default::default() })
    }
    pub fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.close_with_host(&semio_plugin::reactor::host_for_instance(self.instance), cx)
    }
    fn close_with_host(&mut self, host: &semio_plugin::host::Host, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.request.is_some() {
            let demand = self.demand(0)?;
            if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok(false); }
            let released = self.request.take().unwrap().url.capacity();
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, released_bytes: released, ..Default::default() })?;
            cx.consume_fuel(1); return Ok(false);
        }
        if !self.transfer.is_idle() { return self.transfer.close(host, cx); }
        self.ready = None; Ok(true)
    }

    pub fn step(&mut self, probe: &mut Option<SourceProbe>, url: &str, index: usize, operation: u64, generation: u64, revision: [u8; 32], instance: u32, cx: &mut StepContext<'_>) -> Result<(Source, Option<FoundSource>), OriginalTurnFailure> {
        let host = semio_plugin::reactor::host_for_instance(instance);
        self.step_with_host(probe, url, index, operation, generation, revision, instance, &host, cx)
    }
    fn step_with_host(&mut self, probe: &mut Option<SourceProbe>, url: &str, index: usize, operation: u64, generation: u64, revision: [u8; 32], instance: u32, host: &semio_plugin::host::Host, cx: &mut StepContext<'_>) -> Result<(Source, Option<FoundSource>), OriginalTurnFailure> {
        self.instance = instance;
        if self.ready.is_some() {
            if !self.transfer.close(host, cx)? { return Ok((Source::Pending, None)); }
            return Ok(self.ready.take().unwrap());
        }
        if !self.transfer.is_idle() {
            if !self.transfer.settle(cx)? { return Ok((Source::Pending, None)); }
            if matches!(self.transfer.reply(), Some(Err(_))) {
                return match self.transfer.take_fault(cx)? { Some(fault) => Err(fault.into()), None => Ok((Source::Pending, None)) };
            }
            let bytes = match self.transfer.reply() { Some(Ok(bytes)) => bytes, _ => return Err(ValueError::invariant("retained source reply missing").into()) };
            let current = probe.take().ok_or_else(|| ValueError::invariant("retained source probe missing"))?;
            let found = match &current {
                SourceProbe::Claim(range, header) => header.claim(bytes).ok().map(|name| { let mut id = [0; 1024]; id[..name.len()].copy_from_slice(name.as_bytes()); FoundSource { index, range: range.clone(), id, id_len: name.len() } }),
                _ => None,
            };
            self.ready = Some(match current.accept(bytes) {
                Ok(Ok(next)) => { *probe = Some(next); (Source::Pending, None) }
                Ok(Err(Source::Available)) => (Source::Available, found),
                Ok(Err(other)) => (other, None),
                Err(()) => (Source::Damaged, None),
            });
            return Ok((Source::Pending, None));
        }
        if self.request.is_none() {
            let Some(file) = semio_framework_replication_mutation::parse_byte_file_url(url) else { return Ok((Source::Damaged, None)); };
            if probe.is_none() {
                let Ok(length) = usize::try_from(file.byte_size) else { return Ok((Source::Damaged, None)); };
                *probe = match SourceCarrierLocator::new(length) { Ok(locator) => Some(SourceProbe::Locate(locator)), Err(_) => return Ok((Source::Damaged, None)) };
            }
            let range = match probe.as_ref().and_then(|probe| probe.next_range().ok()) { Some(range) if !range.is_empty() && range.len() <= 65_536 => range, _ => return Ok((Source::Damaged, None)) };
            let demand = RetirementDemand { copy_bytes: url.len() + std::mem::size_of::<Option<CurrentByteRangeRequest>>(), capacity_bytes: url.len(), depth: 1, ..Default::default() };
            if cx.should_yield() || cx.is_cancelled() || cx.fuel_remaining() == 0 || !cx.retained_work_can_enter(demand) { return Ok((Source::Pending, None)); }
            let owned = url.to_owned(); let capacity = owned.capacity();
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })?; cx.consume_fuel(1);
            self.request = Some(CurrentByteRangeRequest { operation, generation, revision, url: owned, offset: range.start as u64, length: range.len() as u32 });
            return Ok((Source::Pending, None));
        }
        self.transfer.send(host, &mut self.request, cx)?;
        Ok((Source::Pending, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, RetainedCloneGrant};
    use semio_plugin::host::{Host, requests::RequestRegistry};
    const GRANT: RetainedCloneGrant = RetainedCloneGrant { maximum_items: 100_000, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };

    #[test]
    fn original_source_probe_resumes_real_range_requests_and_closes() {
        let file = crate::raw_bytes(&super::super::probe_tests::file_url(false)).unwrap();
        let url = format!("semio-blob:{}:{}b", "a".repeat(64), file.len());
        let registry = RequestRegistry::new(); let host = Host::new(registry.for_instance(7));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(91), Generation(4), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
        let mut reader = RetainedRead::default(); let mut probe = None; let mut found = None; let mut requests = 0;
        for _ in 0..500 {
            let (source, ready) = caller.turn(GRANT, |cx| reader.step_with_host(&mut probe, &url, 0, 91, 4, [3; 32], 7, &host, cx)).unwrap();
            if let Some(value) = ready { found = Some(value); }
            for effect in registry.drain() {
                let Effect::CurrentByteRange { req, operation, generation, revision, url: actual, offset, length } = effect else { panic!("expected current range"); };
                assert_eq!((operation, generation, revision, actual.as_str()), (91, 4, [3; 32], url.as_str()));
                let from = offset as usize; let to = from + length as usize; assert!(length <= 65_536 && to <= file.len());
                let mut reply = Some(Ok(file[from..to].to_vec())); assert!(registry.resolve_document_original(req, &mut reply).is_ok()); registry.release_document_original(req); requests += 1;
            }
            if matches!(source, Source::Available) { break; }
            assert!(matches!(source, Source::Pending));
        }
        let found = found.expect("source claim completed"); assert_eq!(found.name(), "Panel"); assert!(requests >= 5); assert!(reader.idle());
        assert_eq!(&file[found.range.start..found.range.start + 4], b"SBRP");
        assert!((0..64).any(|_| caller.turn(GRANT, |cx| reader.close_with_host(&host, cx)).unwrap())); caller.retire(GRANT);
    }

    #[test]
    fn cancellation_closes_without_an_unanswered_range_reply() {
        let file = crate::raw_bytes(&super::super::probe_tests::file_url(false)).unwrap();
        let url = format!("semio-blob:{}:{}b", "a".repeat(64), file.len());
        let registry = RequestRegistry::new(); let host = Host::new(registry.for_instance(8));
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(92), Generation(4), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
        let mut reader = RetainedRead::default(); let mut probe = None;
        for _ in 0..2 { caller.turn(GRANT, |cx| reader.step_with_host(&mut probe, &url, 0, 92, 4, [3; 32], 8, &host, cx)).unwrap(); }
        assert!((0..64).any(|_| caller.turn(GRANT, |cx| reader.close_with_host(&host, cx)).unwrap()));
        let effects = registry.drain(); let [Effect::CurrentByteRange { req, .. }] = effects.as_slice() else { panic!("queued range remains actor owned") }; let mut late = Some(Ok(vec![0; 8])); assert!(registry.resolve_document_original(*req, &mut late).is_err()); assert!(reader.idle()); caller.retire(GRANT);
    }
    #[test]
    fn unavailable_issuer_preserves_the_request_and_bounds_paid_retries() {
        let registry = RequestRegistry::new(); let host = Host::new(registry.for_instance(7)); let _close = registry.begin_cancel_instance(7);
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(93), Generation(1), GRANT, semio_framework_job::logical_now_us, u64::MAX, 100_000);
        let mut transfer = RangeTransfer::default();
        let url = format!("semio-blob:{}:801336b", "a".repeat(64));
        let mut request = Some(CurrentByteRangeRequest { operation: 93, generation: 1, revision: [3; 32], url: url.clone(), offset: 12, length: 20 });
        for _ in 0..63 {
            assert!(!caller.turn(GRANT, |cx| transfer.send(&host, &mut request, cx)).unwrap());
            assert_eq!(request.as_ref().unwrap().url, url);
        }
        assert!(caller.turn(GRANT, |cx| transfer.send(&host, &mut request, cx)).is_err());
        assert_eq!(request.as_ref().unwrap().url, url);
        assert!(transfer.is_idle() && registry.drain().is_empty());
        caller.retire(GRANT);
    }

}
