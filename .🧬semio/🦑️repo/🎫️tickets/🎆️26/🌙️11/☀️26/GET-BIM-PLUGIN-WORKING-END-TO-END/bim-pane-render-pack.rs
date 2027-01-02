use super::{ActorInstanceLifetime, ActorUiPatchReceipt, PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt, PaneRenderSurface};
use semio_framework_actor_pack as pack;

const MAX_TARGET_BYTES: usize = 512;
const TARGET: &str = "TurnResult::pane_render_outcome.target";
const OUTCOME: &str = "TurnResult::pane_render_outcome";

async fn write_target(out: &mut Vec<u8>, value: &str) {
    pack::write_u16(out, value.len() as u16).await;
    out.extend_from_slice(value.as_bytes());
}

async fn read_target(bytes: &[u8], pos: &mut usize) -> Result<String, pack::PackError> {
    let length = usize::from(pack::read_u16(bytes, pos, TARGET).await?);
    if length == 0 || length > MAX_TARGET_BYTES {
        return Err(pack::PackError::InvalidPaneRenderOutcome("invalid target length"));
    }
    let end = pos.checked_add(length).ok_or(pack::PackError::InvalidPaneRenderOutcome("target offset overflow"))?;
    let value = bytes.get(*pos..end).ok_or(pack::PackError::Truncated(*pos, TARGET))?;
    let text = std::str::from_utf8(value).map_err(|_| pack::PackError::InvalidUtf8(TARGET, *pos))?;
    if value.iter().any(|byte| *byte < 32 || *byte == 127) {
        return Err(pack::PackError::InvalidPaneRenderOutcome("invalid target characters"));
    }
    *pos = end;
    Ok(text.to_owned())
}

/// 📤 Writes the optional exact proof. The receipt repeats the request's lifetime and surface by construction.
pub async fn pack_pane_render_outcome(value: Option<&PaneRenderOutcome>, out: &mut Vec<u8>) -> Result<(), pack::PackError> {
    let Some(value) = value else {
        pack::write_u8(out, 0).await;
        return Ok(());
    };
    value.validate().map_err(pack::PackError::InvalidPaneRenderOutcome)?;
    let (tag, request, receipt) = match value {
        PaneRenderOutcome::Pending(request) => (1, request, None),
        PaneRenderOutcome::Rejected(request) => (2, request, None),
        PaneRenderOutcome::Refreshed(receipt) => (3, &receipt.request, Some(receipt)),
        PaneRenderOutcome::Unchanged(receipt) => (4, &receipt.request, Some(receipt)),
    };
    pack::write_u8(out, tag).await;
    pack::write_u64(out, request.lifetime.activation_generation).await;
    pack::write_u32(out, request.lifetime.instance_id).await;
    pack::write_u64(out, request.lifetime.guest_lifetime).await;
    pack::write_u64(out, request.transition_sequence).await;
    pack::write_u64(out, request.pane_epoch).await;
    pack::write_u64(out, request.refresh_id).await;
    write_target(out, &request.window_id).await;
    write_target(out, &request.window_kind_id).await;
    if let Some(receipt) = receipt {
        pack::write_u64(out, receipt.revision).await;
        pack::write_u64(out, receipt.patch_receipt.patch_sequence).await;
    }
    Ok(())
}

/// 📥 Validates the bounded packed proof before making it available to reconstruction.
pub async fn unpack_pane_render_outcome(bytes: &[u8], pos: &mut usize) -> Result<Option<PaneRenderOutcome>, pack::PackError> {
    let start = *pos;
    let tag = pack::read_u8(bytes, pos, OUTCOME).await?;
    if tag == 0 {
        return Ok(None);
    }
    if tag > 4 {
        return Err(pack::PackError::InvalidTag { what: OUTCOME, tag, offset: start });
    }
    let lifetime = ActorInstanceLifetime {
        activation_generation: pack::read_u64(bytes, pos, OUTCOME).await?,
        instance_id: pack::read_u32(bytes, pos, OUTCOME).await?,
        guest_lifetime: pack::read_u64(bytes, pos, OUTCOME).await?,
    };
    let request = PaneRefreshRequest {
        lifetime,
        transition_sequence: pack::read_u64(bytes, pos, OUTCOME).await?,
        pane_epoch: pack::read_u64(bytes, pos, OUTCOME).await?,
        refresh_id: pack::read_u64(bytes, pos, OUTCOME).await?,
        window_id: read_target(bytes, pos).await?,
        window_kind_id: read_target(bytes, pos).await?,
    };
    let outcome = match tag {
        1 => PaneRenderOutcome::Pending(request),
        2 => PaneRenderOutcome::Rejected(request),
        _ => {
            let surface = PaneRenderSurface { instance: lifetime.instance_id, surface: request.window_id.clone() };
            let revision = pack::read_u64(bytes, pos, OUTCOME).await?;
            let patch_sequence = pack::read_u64(bytes, pos, OUTCOME).await?;
            let receipt = PaneRenderReceipt { request, surface, revision, patch_receipt: ActorUiPatchReceipt { lifetime, patch_sequence } };
            if tag == 3 { PaneRenderOutcome::Refreshed(receipt) } else { PaneRenderOutcome::Unchanged(receipt) }
        }
    };
    outcome.validate().map_err(pack::PackError::InvalidPaneRenderOutcome)?;
    Ok(Some(outcome))
}
