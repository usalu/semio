//! 📸️ Projection capture commands: begin, poll, page, cancel and acknowledge of one exchange. See [`super`].

use super::*;
use semio_plugin_runtime_ops::ops_document::{plugin_begin_projection_capture, plugin_read_projection_capture_page};
use semio_plugin_runtime_ops::ops_typed_operations::{advance_original_projection_close_output, advance_original_projection_operation_output};

type Identity<'a, 'b> = &'a mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'b>;
type Failure = semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;

/// 🎟️ Admits one capture; `Some` is the pending turn output to return while the command stays open.
pub(super) async fn arm_begin_projection_capture<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Result<Option<PluginExchangeOutput>, Failure> {
    let protocol::AppCommand::BeginProjectionCapture { seq, receipt, maximum_bytes } = command else { unreachable!("arm_begin_projection_capture is dispatched only for its own command") };
    let (seq, receipt) = (*seq, *receipt);
    let Some(maximum) = usize::try_from(*maximum_bytes).ok().filter(|maximum| *maximum > 0) else {
        push_os_fault(frames, Some(seq), "projection-capture", "projection capture extent is zero or exceeds platform authority".into()).await;
        return Ok(None);
    };
    if !plugin_begin_projection_capture(runtime, instance_id, seq, receipt, maximum, cx)? { return Ok(Some(PluginExchangeOutput::default())); }
    frames.push(protocol::AppFrame::Done { in_reply_to: seq });
    Ok(None)
}

/// 📊️ Advances the accepted capture worker, then reads its status once it settles into the caller's slot.
pub(super) async fn arm_poll_projection_capture<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    identity: Identity<'_, '_>,
    cx: &mut semio_framework_job::StepContext<'_>,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<Option<PluginExchangeOutput>, Failure> {
    let protocol::AppCommand::PollProjectionCapture { seq, operation } = command else { unreachable!("arm_poll_projection_capture is dispatched only for its own command") };
    let (seq, operation) = (*seq, *operation);
    let polled = with_instances_original_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        if instance.app.projection_capture_poll_continuation(operation, cx) {
            let output = advance_original_projection_operation_output(&mut instance.app, instance_id, identity, cx)?;
            if output.ownership_receipt_pending() { return Ok(Err(output)); }
        }
        let mut status = None;
        let complete = instance.app.poll_projection_capture(operation, &mut status, cx)?;
        Ok(Ok(status.filter(|_| complete)))
    }).await?;
    match polled {
        Err(output) => return Ok(Some(output)),
        Ok(None) => return Ok(Some(PluginExchangeOutput::default())),
        Ok(Some(status)) => frames.push(protocol::AppFrame::ProjectionCaptureStatus {
            in_reply_to: seq,
            operation: status.operation,
            state: status.state as u8,
            completed: status.completed,
            total: status.total,
            receipt: status.receipt,
            fault: status.fault,
        }),
    }
    Ok(None)
}

/// 📄️ Reads one bounded page into the exchange's retained receiver and frames it once complete.
pub(super) async fn arm_read_projection_capture_page<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    page: &mut Vec<u8>,
    cx: &mut semio_framework_job::StepContext<'_>,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<Option<PluginExchangeOutput>, Failure> {
    let protocol::AppCommand::ReadProjectionCapturePage { seq, operation, offset, maximum_bytes } = command else { unreachable!("arm_read_projection_capture_page is dispatched only for its own command") };
    let (seq, operation, offset, maximum) = (*seq, *operation, *offset, *maximum_bytes);
    let progress = plugin_read_projection_capture_page(runtime, instance_id, operation, offset, maximum, page, cx)?;
    if !progress.complete { return Ok(Some(PluginExchangeOutput::default())); }
    let data = std::mem::take(page);
    if data.len() > maximum as usize || (data.is_empty() && !progress.terminal) {
        push_os_fault(frames, Some(seq), "projection-capture", "projection capture page exceeds its request or is empty without ending".into()).await;
        return Ok(None);
    }
    frames.push(protocol::AppFrame::ProjectionCapturePage { in_reply_to: seq, operation, offset, data, terminal: progress.terminal });
    Ok(None)
}

/// 🛑️ Cancels (`cancel`) or acknowledges one capture; a close the capture's state does not allow is refused in-band.
pub(super) async fn arm_close_projection_capture<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    identity: Identity<'_, '_>,
    cx: &mut semio_framework_job::StepContext<'_>,
    frames: &mut Vec<protocol::AppFrame>,
    command: &mut protocol::AppCommand,
) -> Result<Option<PluginExchangeOutput>, Failure> {
    let (seq, operation, cancel) = match command {
        protocol::AppCommand::CancelProjectionCapture { seq, operation } => (*seq, *operation, true),
        protocol::AppCommand::AcknowledgeProjectionCapture { seq, operation } => (*seq, *operation, false),
        _ => unreachable!("arm_close_projection_capture is dispatched only for its own commands"),
    };
    let closed = with_instances_original_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        let allowed = if cancel { instance.app.projection_capture_cancel_allowed(operation, cx) } else { instance.app.projection_capture_ack_allowed(operation, cx) };
        if !allowed { return Ok(None); }
        advance_original_projection_close_output(&mut instance.app, operation, cancel, identity, cx).map(Some)
    }).await?;
    match closed {
        None => push_os_fault(frames, Some(seq), "projection-capture", if cancel { "projection capture cannot be cancelled in its current state" } else { "projection capture cannot be acknowledged before its terminal state" }.into()).await,
        Some((output, false)) => return Ok(Some(output)),
        Some((_, true)) => frames.push(protocol::AppFrame::Done { in_reply_to: seq }),
    }
    Ok(None)
}
