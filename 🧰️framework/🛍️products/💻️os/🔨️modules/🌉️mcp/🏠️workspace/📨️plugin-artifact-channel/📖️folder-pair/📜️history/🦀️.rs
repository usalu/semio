//! 📜️ Reads the applied history of an exact archived folder pair on a request-owned Source.

use super::{history_decode::{HistoryDecodeFailure, PaidHistoryDecode}, FolderPairSprIngress};
use semio_framework_dsl_record::receiving::OwnedSlot;
use semio_framework_job::{close_original_effect_step, default_now_us, OriginalNativeLease, OriginalNativeRetirement, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetirementDemand, ValueError};
use semio_framework_value::retirement::arc_custody::{admit_shared_allocation, shared_allocation_value_demand, ArcLease};
use semio_os_history::{HistoryLog, RetainedHistorySourceStep};
use semio_os_mcp_foundation::errors::{GatewayError, GatewayErrorCode};
use std::mem::size_of;
use semio_os_store_document::persisted_document_hydration::OriginalDocumentHistoryFold;
use semio_os_mcp_port::channel_port::HostOperationPolicy;
use semio_plugin_host::{GuestRelayDriverPolicy, GuestRelayWakeDriver};

/// 📂️ Reads applied IDs from one persisted Pack and SPR pair with request cancellation and paid close.
pub fn read_applied(
    folder: &store::sync::FolderEventLogStorage, document: &str, schema: &str,
    host: GuestRelayDriverPolicy, policy: HostOperationPolicy, cancelled: fn() -> bool,
    progress: fn(f64, &str) -> bool,
) -> Result<Option<Vec<String>>, GatewayError> {
    let mut caps = super::super::channel_record::operation_caps(host, policy);
    let mut request = super::super::budgets_and_limits::implicit_editor_request(caps.maximum_lifetime_microseconds);
    let effective = caps.admitted_request(request).map_err(|error| source_error("budget", error))?;
    let scan_bytes = effective.work_units / 4;
    request.work_units = effective.work_units - 2 * scan_bytes;
    caps.operation_fuel = request.work_units + caps.cleanup.work_fuel + caps.transit.work_fuel + caps.infrastructure.work_fuel;
    let driver = caps.issue(request, default_now_us, Box::new(cancelled))
        .map_err(|error| source_error("issue", error))?;
    progress(0.0, "selecting-artifact-history");
    let result = read_on_source(folder, document, schema, scan_bytes, cancelled, progress, &driver);
    if result.is_err() { driver.abandon_operation(); }
    loop {
        match driver.close_root_step() {
            Ok(true) => {
                if result.is_ok() { progress(1.0, "artifact-history-ready"); }
                return result;
            }
            Ok(false) => std::thread::yield_now(),
            Err(error) => return Err(source_error("retirement", format_args!("{error:?}"))),
        }
    }
}

fn source_error(phase: &str, error: impl std::fmt::Display) -> GatewayError {
    GatewayError::new(GatewayErrorCode::Internal, format!("folder history {phase} failed: {error}"))
}

fn read_on_source(
    folder: &store::sync::FolderEventLogStorage, document: &str, schema: &str, scan_bytes: u64,
    cancelled: fn() -> bool, progress: fn(f64, &str) -> bool, driver: &GuestRelayWakeDriver,
) -> Result<Option<Vec<String>>, GatewayError> {
    let (effective, deadline) = driver.operation_request_limits().map_err(|error| source_error("limits", error))?;
    let expired = || default_now_us().is_none_or(|now| now >= deadline);
    let interrupted = || cancelled() || expired();
    let checkpoint = || {
        if cancelled() {
            return Err(GatewayError::new(GatewayErrorCode::Cancelled, "history resource read cancelled"));
        }
        if expired() {
            return Err(GatewayError::new(GatewayErrorCode::BudgetExceeded, "history resource read exhausted its original deadline"));
        }
        Ok(())
    };
    checkpoint()?;
    let maximum_pair_bytes = effective.retained.maximum_capacity_bytes;
    let mut scan = store::sync::FolderPairScanMeter::new(scan_bytes);
    let source = folder.open_pair_source(document, schema, maximum_pair_bytes, scan_bytes, &mut scan, &interrupted);
    checkpoint()?;
    let Some(source) = source.map_err(folder_read_error)? else { return Ok(None) };
    let seal = source.seal();
    progress(0.15, "reading-artifact-history");
    let mut owner = Some(FolderHistory::new(source));
    let mut lease: Option<OriginalNativeLease<FolderHistory>> = None;
    let mut output = None;
    let mut ready = false;
    let mut verified = false;
    while !driver.admit_root_step().map_err(|error| source_error("admission", format_args!("{error:?}")))? {
        checkpoint()?;
        std::thread::yield_now();
    }
    while output.is_none() {
        checkpoint()?;
        if ready && !verified {
            progress(0.9, "verifying-artifact-history");
            let mut scan = store::sync::FolderPairScanMeter::new(scan_bytes);
            let current = folder.pair_source_is_current(document, schema, seal, maximum_pair_bytes, scan_bytes, &mut scan, &interrupted);
            checkpoint()?;
            if !current.map_err(folder_read_error)? {
                return Err(GatewayError::new(GatewayErrorCode::PreconditionFailed, "persisted artifact history changed during the resource read").retryable());
            }
            verified = true;
        }
        let Some(input) = driver.begin_actor_turn(None).map_err(|error| source_error("begin turn", error))? else {
            std::thread::yield_now();
            continue;
        };
        let advanced = driver.dispatch_actor_step(input, |cx| {
            if let Some(lease) = lease.as_mut() {
                lease.with_native(cx, |owner, cx| {
                    if verified {
                        owner.publish(cx, &mut output)?;
                    } else {
                        ready = owner.advance(cx, schema, &interrupted, progress)?;
                    }
                    Ok(())
                })?;
            } else {
                cx.admit_original_native(&mut owner, &mut lease)?;
            }
            Ok(())
        });
        let settled = driver.finish_actor_step(input);
        if output.is_none() { checkpoint()?; }
        advanced.map_err(|error| source_error("advance", format_args!("{error:?}")))?;
        settled.map_err(|error| source_error("settle turn", format_args!("{error:?}")))?;
    }
    Ok(output)
}

fn folder_read_error(error: std::io::Error) -> GatewayError {
    if error.kind() == std::io::ErrorKind::FileTooLarge {
        return GatewayError::new(GatewayErrorCode::BudgetExceeded, "artifact history exceeds the request's bounded folder read");
    }
    source_error("read persisted pair", error)
}

fn folder_history_identity_v1(document: &str, actual_schema: &str, selected_schema: &str) -> bool {
    !document.is_empty() && actual_schema == selected_schema
}

struct FolderHistory {
    ingress: FolderPairSprIngress,
    decoder: Option<PaidHistoryDecode>,
    decoded: OwnedSlot<HistoryLog>,
    history: OwnedSlot<ArcLease<HistoryLog>>,
    fold: OriginalDocumentHistoryFold,
    applied: OwnedSlot<Vec<String>>,
    decode_failure: OwnedSlot<OriginalTurnFailure>,
    filled: bool,
}

impl FolderHistory {
    fn new(source: store::sync::NativeFolderPairSource) -> Self {
        Self {
            ingress: FolderPairSprIngress::new(source), decoder: None, decoded: OwnedSlot::default(),
            history: OwnedSlot::default(), fold: OriginalDocumentHistoryFold::default(),
            applied: OwnedSlot::default(), decode_failure: OwnedSlot::default(), filled: false,
        }
    }

    fn advance(
        &mut self, cx: &mut StepContext<'_>, schema: &str,
        cancelled: &impl Fn() -> bool, progress: fn(f64, &str) -> bool,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.applied.value.is_some() {
            return cx.with_original_retirement(|cx| self.close_inputs(cx));
        }
        if !self.filled {
            self.filled = self.ingress.advance(cx, cancelled)?;
            if self.filled { progress(0.4, "decoding-artifact-history"); }
            return Ok(false);
        }
        if let Some(history) = self.history.value.as_ref() {
            let history = history.0.as_ref().ok_or_else(|| ValueError::invariant("folder history lease is empty"))?;
            if self.fold.advance(history, cx)? {
                if self.fold.rejected(cx)? {
                    return Err(ValueError::invariant("folder history rejected its persisted transitions").into());
                }
                if self.fold.take_applied(cx, &mut self.applied.value)? {
                    progress(0.8, "settling-artifact-history");
                }
            }
            return Ok(false);
        }
        if let Some(decoded) = self.decoded.value.as_ref() {
            if !folder_history_identity_v1(&decoded.doc_id, &decoded.schema, schema) {
                return Err(ValueError::invariant("decoded history differs from its selected folder pair").into());
            }
            self.share_history(cx)?;
            if self.history.value.is_some() { progress(0.65, "folding-artifact-history"); }
            return Ok(false);
        }
        self.ingress.with_pages_step(cx, |pages, cx| {
            let Some(decoder) = self.decoder.as_mut() else {
                if pay_metadata(cx, size_of::<Option<PaidHistoryDecode>>())? {
                    self.decoder = Some(PaidHistoryDecode::new(pages, cx)?);
                }
                return Ok(());
            };
            let step = decoder.advance(pages, cx, &mut self.decoded.value)
                .map_err(|error| decode_failure(error, &mut self.decode_failure.value))?;
            if matches!(step, RetainedHistorySourceStep::Fault | RetainedHistorySourceStep::Closed) {
                return Err(ValueError::invariant("folder history decoder rejected its persisted SPR").into());
            }
            Ok(())
        })?;
        Ok(false)
    }

    fn publish(
        &mut self, cx: &mut StepContext<'_>, output: &mut Option<Vec<String>>,
    ) -> Result<(), OriginalTurnFailure> {
        if !self.inputs_retired() || self.applied.value.is_none() || output.is_some() {
            return Err(ValueError::invariant("folder history publication requires retired inputs and an empty response recipient").into());
        }
        if !cx.is_cancelled() && !cx.should_yield() && pay_metadata(cx, 2 * size_of::<Option<Vec<String>>>())? {
            *output = self.applied.value.take();
        }
        Ok(())
    }

    fn share_history(&mut self, cx: &mut StepContext<'_>) -> Result<(), OriginalTurnFailure> {
        let demand = shared_allocation_value_demand::<HistoryLog>()?;
        if cx.should_yield() || cx.is_cancelled() || !cx.admit_work_step(demand)? {
            return Ok(());
        }
        let grant = cx.retained_grant();
        let Some((result, work)) = cx.with_original_source_effect(grant, |_, effect| {
            if !effect.performed(2)? { return Ok(None) }
            let source = self.decoded.value.take().ok_or_else(|| ValueError::invariant("folder history lost its decoded owner"))?;
            match admit_shared_allocation(source, grant, &mut None).result {
                Ok((history, progress)) => {
                    *self.history.value = Some(ArcLease::new(history));
                    Ok::<_, ValueError>(Some(RetainedCloneProgress { copied_bytes: demand.copy_bytes, ..progress }))
                }
                Err((error, source)) => {
                    *self.decoded.value = Some(source);
                    Err(error)
                }
            }
        })? else { return Ok(()) };
        cx.consume_fuel(u64::try_from(work).unwrap_or(u64::MAX));
        if let Some(progress) = result? {
            cx.consume_retained(progress)?;
        }
        Ok(())
    }
}

fn pay_metadata(cx: &mut StepContext<'_>, bytes: usize) -> Result<bool, OriginalTurnFailure> {
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    if cx.retirement_should_yield() || !cx.admit_work_step(demand)? {
        return Ok(false);
    }
    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
    cx.consume_fuel(1);
    Ok(true)
}

fn decode_failure(error: HistoryDecodeFailure, secondary: &mut Option<OriginalTurnFailure>) -> OriginalTurnFailure {
    match error {
        HistoryDecodeFailure::Value(error) => error.into(),
        HistoryDecodeFailure::Receiving(error) => error,
        HistoryDecodeFailure::Producer { failure, receiving } => {
            if secondary.is_none() {
                *secondary = receiving;
            }
            failure.into()
        }
    }
}

impl FolderHistory {
    fn close_inputs(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.fold.terminal_is_empty() {
            self.fold.close_on_source(cx)?;
        } else if !self.decode_failure.terminal_is_empty() {
            let quote = self.decode_failure.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, quote, |effect| self.decode_failure.close_step(effect).map(RetainedCloneStep::Progress))?;
        } else if let Some(decoder) = self.decoder.as_mut() {
            if decoder.terminal_is_empty() {
                if pay_metadata(cx, size_of::<Option<PaidHistoryDecode>>())? {
                    self.decoder.take();
                }
            } else {
                self.ingress.with_pages_step(cx, |pages, cx| {
                    decoder.close_step(pages, cx).map_err(|error| decode_failure(error, &mut self.decode_failure.value))?;
                    Ok(())
                })?;
            }
        } else if !self.decoded.terminal_is_empty() {
            let quote = self.decoded.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, quote, |effect| self.decoded.close_step(effect).map(RetainedCloneStep::Progress))?;
        } else if !self.history.terminal_is_empty() {
            let quote = self.history.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, quote, |effect| self.history.close_step(effect).map(RetainedCloneStep::Progress))?;
        } else {
            self.ingress.close_step(cx)?;
        }
        Ok(self.inputs_retired())
    }

    fn inputs_retired(&self) -> bool {
        self.ingress.terminal_is_empty() && self.decoder.is_none() && self.fold.terminal_is_empty()
            && self.decoded.terminal_is_empty() && self.history.terminal_is_empty() && self.decode_failure.terminal_is_empty()
    }
}

impl OriginalNativeRetirement for FolderHistory {
    fn close_on_source(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.close_inputs(cx)? && !self.applied.terminal_is_empty() {
            let quote = self.applied.close_demands(cx.retained_grant().maximum_copy_bytes)?;
            close_original_effect_step(cx, quote, |effect| self.applied.close_step(effect).map(RetainedCloneStep::Progress))?;
        }
        Ok(self.terminal_is_empty())
    }

    fn terminal_is_empty(&self) -> bool {
        self.inputs_retired() && self.applied.terminal_is_empty()
    }
}

#[cfg(test)]
mod identity_tests {
    use super::folder_history_identity_v1;

    #[test]
    fn selected_folder_alias_and_embedded_identity_are_distinct() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️identity.json")).unwrap();
        for row in rows.as_array().unwrap() {
            assert_eq!(folder_history_identity_v1(row["document"].as_str().unwrap(), row["actualSchema"].as_str().unwrap(), row["expectedSchema"].as_str().unwrap()), row["accepted"].as_bool().unwrap(), "{row}");
        }
    }
}
