//! 📥️ Source-owned incremental admission of one immutable original query pair.
use super::{LayoutOriginalBody, invalid};
use semio_framework_dsl_record::receiving::OwnedSlot;
use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
use semio_plugin_guest_contract::{original_query_wire::OriginalQueryWire, edge_query_wire::EdgeQueryWire, edge_query_metadata::{EdgeQueryMetadataCursor, EdgeQueryMetadataRef}};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use store::os_store::codec_registry::native_snapshot::{OriginalArtifactPairFailure, OriginalOwnedPairJob};
use std::mem::size_of;

fn query_page_copy(remaining: usize, copy_bytes: usize, fuel: u64, work: u64) -> usize {
    remaining.min(4096).min(copy_bytes.saturating_sub(size_of::<usize>())).min(usize::try_from(fuel).unwrap_or(usize::MAX)).min(usize::try_from(work).unwrap_or(usize::MAX))
}

/// 🧷️ Keeps every partial input and structured pair refusal under its initiating Source.
pub struct LayoutQueryPairAdmission {
    source: OriginalSourceBinding,
    request: Option<(usize, usize)>,
    edge_cursor: Option<EdgeQueryMetadataCursor>,
    fields: [OwnedSlot<Vec<u8>>; 4],
    document: OwnedSlot<String>,
    link: OwnedSlot<String>,
    pair: Option<OriginalOwnedPairJob<LayoutSnapshot>>,
    transferred: bool,
    failure: OwnedSlot<OriginalArtifactPairFailure>,
    close_failure: OwnedSlot<OriginalArtifactPairFailure>,
}

impl LayoutQueryPairAdmission {
    pub fn new(source: OriginalSourceBinding) -> Self {
        Self { source, request: None, edge_cursor: None, fields: std::array::from_fn(|_| OwnedSlot::default()), document: OwnedSlot::default(), link: OwnedSlot::default(), pair: None, transferred: false, failure: OwnedSlot::default(), close_failure: OwnedSlot::default() }
    }
    pub fn failure(&self) -> Option<&OriginalArtifactPairFailure> { self.failure.value.as_ref() }
    pub fn close_failure(&self) -> Option<&OriginalArtifactPairFailure> { self.close_failure.value.as_ref() }
    fn validate(&self, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        if !self.source.matches(cx) { return Err(invalid("original query pair changed its Source").into()) }
        Ok(())
    }
    /// 📦️ Borrows the same wire and copies at most one bounded input page per turn.
    pub fn advance(&mut self, request: &[u8], output: &mut Option<LayoutOriginalBody>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let wire = OriginalQueryWire::parse(request).ok_or_else(|| invalid("invalid original query input wire"))?;
        self.advance_fields(request, wire.fields(), false, output, cx)
    }
    /// 📸️ Admits the exact host-owned parent and candidate pair for an edge query.
    pub fn advance_edge(&mut self, request: &[u8], document: &[u8], output: &mut Option<LayoutOriginalBody>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let wire = EdgeQueryWire::parse(request).ok_or_else(|| invalid("invalid edge query input wire"))?;
        self.advance_fields(request, [document, &[], wire.pack, wire.spr], true, output, cx)
    }
    fn advance_fields(&mut self, request: &[u8], inputs: [&[u8]; 4], edge: bool, output: &mut Option<LayoutOriginalBody>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.transferred { return Err(invalid("original query pair was already transferred").into()) }
        if self.failure.value.is_some() { return Err(invalid("original query pair retains its structured failure").into()) }
        if output.is_some() { return Err(invalid("original query body destination is occupied").into()) }
        let identity = (request.as_ptr() as usize, request.len());
        if let Some(expected) = self.request { if expected != identity { return Err(invalid("original query input owner changed").into()) } }
        if cx.is_cancelled() || cx.should_yield() { return Ok(false) }
        if self.pair.is_some() { return self.advance_pair(output, edge, cx) }
        if self.request.is_none() {
            let bytes = size_of::<Option<(usize, usize)>>();
            let grant = cx.retained_grant();
            if cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(false) }
            let Some((paid, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<bool, ValueError> {
                if !effect.performed(1)? { return Ok(false) }
                self.request = Some(identity); Ok(true)
            })? else { return Ok(false) };
            cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
            if paid? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })? }
            return Ok(false)
        }
        for index in 0..4 {
            if edge && index == 1 { continue }
            if (index == 0 && self.document.value.is_some()) || (index == 1 && self.link.value.is_some()) { continue }
            if self.fields[index].value.is_none() {
                let needed = inputs[index].len(); let copy = size_of::<Option<Vec<u8>>>(); let grant = cx.retained_grant();
                if cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_capacity_bytes < needed || grant.maximum_depth == 0 { return Ok(false) }
                let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<Option<RetainedCloneProgress>, ValueError> {
                    if !effect.performed(1)? { return Ok(None) }
                    *self.fields[index].value = Some(Vec::new());
                    let destination = self.fields[index].value.as_mut().unwrap();
                    *effect.actual() = Some(0);
                    destination.try_reserve_exact(needed).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "original query input allocation failed").with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() }))?;
                    *effect.actual() = Some(destination.capacity());
                    let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: copy, retained_capacity_bytes: destination.capacity(), ..Default::default() };
                    if destination.capacity() > grant.maximum_capacity_bytes { return Err(invalid("original query allocation exceeded its grant").with_retained_progress(progress)) }
                    Ok(Some(progress))
                })? else { return Ok(false) };
                cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                match turn { Ok(Some(progress)) => cx.consume_retained(progress)?, Ok(None) => {}, Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)) }
                return Ok(false)
            }
            let current = self.fields[index].value.as_ref().unwrap().len();
            if current > inputs[index].len() { return Err(invalid("original query input extent changed").into()) }
            if current < inputs[index].len() {
                let grant = cx.retained_grant(); let overhead = size_of::<usize>();
                let amount = query_page_copy(inputs[index].len() - current, grant.maximum_copy_bytes, cx.fuel_remaining(), u64::MAX);
                if amount == 0 || grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(false) }
                let Some((copied, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<usize, ValueError> {
                    let copied = query_page_copy(amount, amount.saturating_add(overhead), u64::MAX, effect.remaining_work_units()?);
                    if copied == 0 || !effect.performed(u64::try_from(copied).unwrap_or(u64::MAX))? { return Ok(0) }
                    self.fields[index].value.as_mut().unwrap().extend_from_slice(&inputs[index][current..current + copied]); Ok(copied)
                })? else { return Ok(false) };
                cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                let copied = copied?;
                if copied != 0 { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copied + overhead, ..Default::default() })? }
                return Ok(false)
            }
        }
        for index in 0..2 {
            if (index == 0 && self.document.value.is_none()) || (index == 1 && self.link.value.is_none()) {
                let bytes = self.fields[index].value.as_ref().ok_or_else(|| invalid("original query identity bytes disappeared"))?;
                std::str::from_utf8(bytes).map_err(|_| invalid("original query identity changed UTF-8"))?;
                let copy = size_of::<Option<Vec<u8>>>() + size_of::<Option<String>>(); let grant = cx.retained_grant();
                if cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < copy || grant.maximum_depth == 0 { return Ok(false) }
                let Some((paid, work)) = cx.with_original_source_effect(grant, |_, effect| -> Result<bool, ValueError> {
                    if !effect.performed(1)? { return Ok(false) }
                    let bytes = self.fields[index].value.take().unwrap();
                    let text = String::from_utf8(bytes).expect("validated original query identity");
                    if index == 0 { *self.document.value = Some(text) } else { *self.link.value = Some(text) }
                    Ok(true)
                })? else { return Ok(false) };
                cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
                if paid? { cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })? }
                return Ok(false)
            }
        }
        self.advance_pair(output, edge, cx)
    }

    fn advance_pair(&mut self, output: &mut Option<LayoutOriginalBody>, edge: bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.pair.is_some() {
            let demand = RetirementDemand { copy_bytes: size_of::<LayoutOriginalBody>() + size_of::<bool>(), depth: 1, ..Default::default() };
            if !cx.retained_work_can_enter(demand) || cx.fuel_remaining() == 0 { return Ok(false) }
            let grant = cx.retained_grant();
            let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| {
                let result = if edge { LayoutOriginalBody::admit_snapshot(self.source, &mut self.pair, &mut *self.document.value, output, effect) } else { LayoutOriginalBody::admit(self.source, &mut self.pair, &mut *self.document.value, &mut *self.link.value, output, effect) };
                if result.result.is_ok() && output.is_some() {
                    self.transferred = true;
                    return result.result.map(|mut progress| { progress.copied_bytes += size_of::<bool>(); progress });
                }
                result.result
            })? else { return Ok(false) };
            cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
            match turn { Ok(progress) => cx.consume_retained(progress)?, Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)) }
            return Ok(self.transferred)
        }
        use semio_framework_job::{OriginalNativeReceivingOutcome, OriginalTurnPrimary, receive_original_receiving_work};
        use semio_framework_value_native_owned::native_decoding::{NativeConstructionStepOutcome, NativeConstructionStepResult, OriginalReceivingPrimary};
        let grant = cx.retained_grant(); let reserve = size_of::<Option<OriginalArtifactPairFailure>>();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < OriginalOwnedPairJob::<LayoutSnapshot>::birth_demand().copy_bytes.saturating_add(reserve) || grant.maximum_depth == 0 { return Ok(false) }
        let spr_len = self.fields[3].value.as_ref().ok_or_else(|| invalid("original query SPR disappeared"))?.len();
        let limit = u32::try_from(spr_len).map_err(|_| invalid("original query SPR exceeds history limits"))?;
        let limits = store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits { file_bytes: limit, frame_body_bytes: limit, records: limit, maximum_fields: limit, maximum_text_bytes: limit, maximum_binary_bytes: limit, maximum_json_bytes: limit, maximum_json_allocation_bytes: limit.saturating_mul(16), maximum_json_items: limit, maximum_json_depth: 256 };
        let demand = RetirementDemand { copy_bytes: grant.maximum_copy_bytes, capacity_bytes: grant.maximum_capacity_bytes, release_bytes: grant.maximum_release_bytes, depth: grant.maximum_depth, ..Default::default() };
        let mut scope: Option<OriginalNativeReceivingOutcome> = None; let mut stepped = None;
        if !cx.with_native_receiving_work(&mut scope, Default::default(), |native, _, units| {
            let outcome = native.receive_construction_step_typed::<RetainedCloneProgress, OriginalReceivingPrimary>(demand, |native, _| {
                let before = native.actual_work(); let maximum = units.saturating_sub(1).saturating_sub(semio_framework_value::ORIGINAL_INVOCATION_WORK);
                let result = if maximum < 2 { Ok(Default::default()) } else {
                    native.with_allocated_effect(demand, maximum, |native, effect| {
                        let child = semio_framework_value::RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
                        let remaining = effect.remaining_work_units()?;
                        if remaining < 2 { return Ok(Default::default()) }
                        let (pack, spr) = self.fields.split_at_mut(3);
                        let turn = OriginalOwnedPairJob::<LayoutSnapshot>::admit(&mut *pack[2].value, &mut *spr[0].value, Default::default(), limits, native, &mut self.pair, &mut effect.nested_within(child, remaining - 1));
                        match turn.result {
                            Ok(progress) => Ok(progress),
                            Err(error) => {
                                let mut progress = error.retained_progress(); *self.failure.value = Some(error);
                                if !effect.performed(1)? { return Err(invalid("original query failure capture exceeded work")) }
                                progress.copied_items = progress.copied_items.checked_add(1).ok_or_else(|| invalid("original query failure item overflow"))?;
                                progress.copied_bytes = progress.copied_bytes.checked_add(reserve).ok_or_else(|| invalid("original query failure extent overflow"))?;
                                Ok(progress)
                            },
                        }
                    }).and_then(|turn| turn.transpose()).map(Option::unwrap_or_default)
                };
                let progress = result.as_ref().map_or_else(|error| error.retained_progress(), |progress| *progress);
                NativeConstructionStepResult { result: result.map_err(OriginalReceivingPrimary::from), progress, work: 1 + native.actual_work().saturating_sub(before) }
            });
            let progress = outcome.progress; let work = outcome.work;
            let result = NativeConstructionStepOutcome { result: outcome.result.map(|result| result.map(|_| semio_framework_value::RetainedCloneStep::Progress(progress))), receipt_refusal: outcome.receipt_refusal, progress, work }.into_step_outcome().result;
            stepped = Some(RetainedWorkOutcome { result, work }); Ok(())
        })? { return Ok(false) }
        scope.ok_or_else(|| invalid("original query receiving scope vanished"))?.into_result()?;
        let turn = stepped.ok_or_else(|| invalid("original query receiving turn vanished"))?;
        let turn = RetainedWorkOutcome { work: turn.work, result: turn.result.map_err(|failure| match failure.primary { Some(primary) => OriginalTurnPrimary::Receiving(primary), None => OriginalTurnPrimary::Value(failure.receipt_refusal.unwrap_or_else(|| invalid("original query receiving failed without a cause")).with_retained_progress(failure.progress)) }) };
        receive_original_receiving_work(cx, turn)?;
        if self.failure.value.is_some() { return Err(invalid("original query pair admission retained its structured failure").into()) }
        Ok(false)
    }

    /// 📖️ Lends a bounded metadata view only after each original field is paid.
    pub fn edge_query_view<'a>(&mut self, request: &'a [u8], cx: &mut StepContext<'_>) -> Result<Option<EdgeQueryMetadataRef<'a>>, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.request != Some((request.as_ptr() as usize, request.len())) || !self.transferred { return Err(invalid("edge query input owner changed").into()) }
        if cx.is_cancelled() || cx.should_yield() { return Ok(None) }
        let wire = EdgeQueryWire::parse(request).ok_or_else(|| invalid("invalid edge query input wire"))?;
        let grant = cx.retained_grant();
        if self.edge_cursor.is_none() {
            let copy = size_of::<Option<EdgeQueryMetadataCursor>>();
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || cx.fuel_remaining() == 0 { return Ok(None) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?; cx.consume_fuel(1);
            self.edge_cursor = Some(EdgeQueryMetadataCursor::new(wire.query)); return Ok(None)
        }
        let cursor = self.edge_cursor.as_mut().unwrap();
        let cost = cursor.next_cost(wire.query).ok_or_else(|| invalid("invalid edge query metadata"))?;
        if cost != 0 {
            let copy = size_of::<EdgeQueryMetadataCursor>(); let work = u64::try_from(cost).map_err(|_| invalid("edge metadata work overflow"))?;
            if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copy || cx.fuel_remaining() < work { return Ok(None) }
            cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: copy, ..Default::default() })?; cx.consume_fuel(work);
            cursor.advance(wire.query).ok_or_else(|| invalid("invalid edge query metadata"))?; return Ok(None)
        }
        let work = u64::try_from(cursor.view_cost(wire.query).ok_or_else(|| invalid("incomplete edge query metadata"))?).map_err(|_| invalid("edge metadata view work overflow"))?;
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < size_of::<EdgeQueryMetadataRef<'_>>() || cx.fuel_remaining() < work { return Ok(None) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<EdgeQueryMetadataRef<'_>>(), ..Default::default() })?; cx.consume_fuel(work);
        Ok(Some(cursor.view(wire.query).ok_or_else(|| invalid("invalid completed edge metadata"))?))
    }

    /// 📏️ Quotes the next inline retirement step; a live pair is re-quoted inside its native context.
    pub fn retirement_demands(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if let Some(pair) = self.pair.as_ref() {
            let copy_bytes = if pair.terminal_is_empty() { size_of::<Option<OriginalOwnedPairJob<LayoutSnapshot>>>() } else { size_of::<Option<OriginalArtifactPairFailure>>() };
            return Ok(RetirementDemand { copy_bytes, depth: 1, ..Default::default() })
        }
        if !self.failure.terminal_is_empty() { return self.failure.close_demands(copy) }
        if !self.close_failure.terminal_is_empty() { return self.close_failure.close_demands(copy) }
        if !self.document.terminal_is_empty() { return self.document.close_demands(copy) }
        if !self.link.terminal_is_empty() { return self.link.close_demands(copy) }
        if let Some(slot) = self.fields.iter().find(|slot| !slot.terminal_is_empty()) { return slot.close_demands(copy) }
        if self.request.is_some() || self.transferred || self.edge_cursor.is_some() { return Ok(RetirementDemand { copy_bytes: size_of::<Option<(usize, usize)>>() + size_of::<bool>() + size_of::<Option<EdgeQueryMetadataCursor>>(), depth: 1, ..Default::default() }) }
        Ok(Default::default())
    }
    pub fn terminal_is_empty(&self) -> bool {
        self.pair.is_none() && self.failure.terminal_is_empty() && self.close_failure.terminal_is_empty() && self.document.terminal_is_empty() && self.link.terminal_is_empty() && self.fields.iter().all(OwnedSlot::terminal_is_empty) && self.request.is_none() && self.edge_cursor.is_none() && !self.transferred
    }
    /// ♻️ Returns one partial owner through its original Source, including native pair state.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.validate(cx)?;
        if self.pair.is_some() {
            if self.close_failure.value.is_some() { return Err(invalid("original query pair close retains its structured failure").into()) }
            if self.pair.as_ref().unwrap().terminal_is_empty() {
                let bytes = size_of::<Option<OriginalOwnedPairJob<LayoutSnapshot>>>(); let grant = cx.retained_grant();
                if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || grant.maximum_items == 0 || grant.maximum_copy_bytes < bytes || grant.maximum_depth == 0 { return Ok(false) }
                cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?; cx.consume_fuel(1); self.pair.take(); return Ok(false)
            }
            return cx.with_original_retirement(|cx| {
                let grant = cx.retained_grant(); let reserve = size_of::<Option<OriginalArtifactPairFailure>>();
                if cx.retirement_should_yield() || cx.fuel_remaining() < 2 || grant.maximum_items < 2 || grant.maximum_copy_bytes < reserve || grant.maximum_depth == 0 { return Ok(false) }
                let quoted = cx.with_native_retirement(|native| Ok::<_, ValueError>(self.pair.as_ref().unwrap().close_demands(native, grant.maximum_copy_bytes.saturating_sub(reserve))))?;
                let mut demand = match quoted {
                    Ok(demand) => demand,
                    Err(error) => { *self.close_failure.value = Some(error); cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: reserve, ..Default::default() })?; cx.consume_fuel(1); return Err(invalid("original query pair close quote retained its structured failure").into()) },
                };
                demand.copy_bytes = demand.copy_bytes.checked_add(reserve).ok_or_else(|| invalid("original query close quote overflow"))?;
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) { return Ok(false) }
                let Some((polled, performed)) = cx.with_original_effect(grant, |cx, effect| cx.with_native_retirement(|native| {
                    let remaining = effect.remaining_work_units()?;
                    if remaining < 2 { return Ok::<_, ValueError>(RetainedWorkOutcome { result: Ok::<_, ValueError>(semio_framework_value::RetainedCloneStep::Progress(Default::default())), work: effect.performed_work() }) }
                    let child = semio_framework_value::RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - reserve, ..grant };
                    let poll = self.pair.as_mut().unwrap().close_step(native, &mut effect.nested_within(child, remaining - 1));
                    let result = match poll {
                        RetainedWorkPoll::Pending { .. } => Ok(semio_framework_value::RetainedCloneStep::Progress(Default::default())),
                        RetainedWorkPoll::Complete(turn) => match turn.result {
                            Ok(step) => Ok(step),
                            Err(error) => {
                                let mut progress = error.retained_progress(); *self.close_failure.value = Some(error);
                                if !effect.performed(1)? { return Err(invalid("original query close failure capture exceeded work")) }
                                progress.copied_items = progress.copied_items.checked_add(1).ok_or_else(|| invalid("original query close item overflow"))?;
                                progress.copied_bytes = progress.copied_bytes.checked_add(reserve).ok_or_else(|| invalid("original query close extent overflow"))?;
                                Ok(semio_framework_value::RetainedCloneStep::Progress(progress))
                            },
                        },
                    };
                    Ok(RetainedWorkOutcome { result, work: effect.performed_work() })
                }))? else { return Ok(false) };
                let turn = polled?;
                if performed > turn.work { return Err(invalid("original query close exceeded settled work").into()) }
                semio_framework_job::receive_original_retained_work(cx, turn)?;
                if self.close_failure.value.is_some() { return Err(invalid("original query close retained its structured failure").into()) }
                Ok(false)
            })
        }
        let demand = self.retirement_demands(cx.retained_grant().maximum_copy_bytes)?;
        if self.terminal_is_empty() { return Ok(true) }
        if !self.failure.terminal_is_empty() || !self.close_failure.terminal_is_empty() || !self.document.terminal_is_empty() || !self.link.terminal_is_empty() || self.fields.iter().any(|slot| !slot.terminal_is_empty()) {
            semio_framework_job::close_original_effect_step(cx, demand, |effect| {
                let poll = if !self.failure.terminal_is_empty() { self.failure.close_step(effect) }
                    else if !self.close_failure.terminal_is_empty() { self.close_failure.close_step(effect) }
                    else if !self.document.terminal_is_empty() { self.document.close_step(effect) }
                    else if !self.link.terminal_is_empty() { self.link.close_step(effect) }
                    else { self.fields.iter_mut().find(|slot| !slot.terminal_is_empty()).unwrap().close_step(effect) };
                match poll { RetainedWorkPoll::Pending { work } => RetainedWorkPoll::Pending { work }, RetainedWorkPoll::Complete(turn) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map(semio_framework_value::RetainedCloneStep::Progress), work: turn.work }) }
            })?;
            return Ok(false)
        }
        let grant = cx.retained_grant();
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || grant.maximum_items == 0 { return Ok(false) }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?; cx.consume_fuel(1);
        self.request = None; self.edge_cursor = None; self.transferred = false;
        Ok(true)
    }
}

impl Drop for LayoutQueryPairAdmission {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.terminal_is_empty(), "original query pair admission must retire under its Source") }
}

#[cfg(test)]
mod edge_tests {
    use super::*;
    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    use semio_plugin_guest_contract::edge_query_metadata::{EdgeQueryMetadataFrame, EdgeQueryMetadataRef};

    fn clock() -> Option<u64> { Some(1) }
    #[test]
    fn paid_edge_metadata_keeps_the_exact_original_wire() {
        let expected = EdgeQueryMetadataRef { parent: "parent", owner: "", slot: "pages", entry: "page", child: "child", artifact: "drawing", kind: "s.draw.drawing", standard: "1", subset: "*", operation: "operation", pack_sha256: &[1; 32], spr_sha256: &[2; 32], generation: 0, entry_index: 0 };
        let frame = EdgeQueryMetadataFrame::new(&expected).unwrap();
        let wire = EdgeQueryWire { query: frame.as_bytes(), pack: &[1], spr: &[2] };
        let mut request = wire.header().unwrap().to_vec();
        for field in wire.fields() { request.extend_from_slice(field); }
        let grant = RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 64 };
        let mut caller = OriginalJobFixtureCaller::admit(OperationId(1451), Generation(1), grant, clock, 100000, 1000000);
        let source = caller.turn(grant, |cx| { cx.bind_original_source_epoch(1)?; Ok(OriginalSourceBinding::borrow(cx)) }).unwrap();
        let mut owner = LayoutQueryPairAdmission::new(source);
        owner.request = Some((request.as_ptr() as usize, request.len()));
        owner.transferred = true;
        let mut seen = false;
        for epoch in 2..40 {
            let result = caller.turn(grant, |cx| { cx.bind_original_source_epoch(epoch)?; owner.edge_query_view(&request, cx).map(|view| view == Some(expected)) }).unwrap();
            if result { seen = true; break }
        }
        assert!(seen);
        for epoch in 40..50 {
            if caller.turn(grant, |cx| { cx.bind_original_source_epoch(epoch)?; owner.close_step(cx) }).unwrap() { break }
        }
        assert!(owner.terminal_is_empty());
        caller.retire(grant);
    }
}
