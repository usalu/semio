//! 🧾️ Routes a bounded replay command to the mounted archive authority.
use super::{find_instance, push_app_fault, with_instances_original_mut, PluginApp, PluginRuntime};
use protocol::channel::replay_coverage_wire::{decode_command_body, encode_reply_body};
use semio_framework_job::StepContext;
use semio_os_kernel as protocol;
use semio_plugin_ownership::bounded_ownership::PluginLifecycleFailure;

pub(super) async fn advance<PA: PluginApp>(
    runtime: &PluginRuntime<PA>,
    instance_id: u32,
    frames: &mut Vec<protocol::AppFrame>,
    sequence: u64,
    body: &[u8],
    cx: &mut StepContext<'_>,
) -> Result<bool, PluginLifecycleFailure> {
    let request = decode_command_body(sequence, body)
        .ok_or_else(|| super::plugin_internal_fault("invalid replay coverage command"))?;
    let result = with_instances_original_mut(runtime, |list| {
        let mut instance = find_instance(list, instance_id)?;
        instance.app.replay_coverage_turn(request, cx).map_err(Into::into)
    }).await;
    match result {
        Ok(Some(reply)) => {
            let body = encode_reply_body(reply)
                .ok_or_else(|| super::plugin_internal_fault("invalid replay coverage reply"))?;
            frames.push(protocol::AppFrame::ReplayCoverage { in_reply_to: sequence, body });
        }
        Ok(None) => return Ok(false),
        Err(failure) => match failure.contained_fault() {
            Some(fault) => push_app_fault(frames, Some(sequence), fault).await,
            None => return Err(failure),
        },
    }
    Ok(true)
}
