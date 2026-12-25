//! 📮️ Turns a guest's `Effect::LinkResolve` into a linked read and its answer into the owed `Event::Completed`.

use super::*;
use semio_framework::kernel::{Effect, Event, RequestOutcome};
use semio_os_store_link_schema::{ArtifactLink, LinkPin};
use semio_os_store_sync_folder::linked_read::{Completion, Dialect, HeadSource, LinkedReads, Pin, Refusal, Target, Waiter};

const MAXIMUM_LINK_BYTES: usize = 16 * 1024;

fn target(link: &str) -> Result<Target, Refusal> {
    if link.len() > MAXIMUM_LINK_BYTES {
        return Err(Refusal::TargetUnavailable);
    }
    let link: ArtifactLink = semio_framework_pack_json::from_json_str(link, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|_| Refusal::TargetUnavailable)?;
    let dialect = link.target.dialect;
    let pin = match link.pin {
        LinkPin::Head => Pin::Head,
        LinkPin::Checkpoint { id } => Pin::Checkpoint(id),
        LinkPin::Snapshot { blob } => Pin::Snapshot(blob.hash),
    };
    Ok(Target { artifact_id: link.target.artifact_id, dialect: Dialect { artifact_kind: dialect.artifact_kind, standard: dialect.standard, subset: dialect.subset }, pin })
}

/// 📨️ Takes `effect` of instance `owner` when it is a link read; `false` leaves it to the caller.
pub fn admit_link_resolve<S: HeadSource>(reads: &mut LinkedReads<S>, owner: u32, effect: &Effect) -> bool {
    let Effect::LinkResolve { req, link } = effect else { return false };
    let waiter = Waiter { owner: u64::from(owner), request: req.0 };
    match target(link) {
        Ok(target) => reads.request(waiter, target),
        Err(refusal) => reads.refuse(waiter, refusal),
    }
    true
}

/// ✅️ The instance and the event one completion is delivered as.
pub fn link_completion(completion: Completion) -> (u32, Event) {
    let req = semio_framework::kernel::RequestId(completion.waiter.request);
    let result = match completion.result {
        Ok(bytes) => RequestOutcome::Ok(bytes.to_vec()),
        Err(refusal) => {
            let fault = semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("artifact.link.resolve"), refusal.code());
            RequestOutcome::Err(protocol::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(&fault)))
        }
    };
    (completion.waiter.owner as u32, Event::Completed { req, result })
}
