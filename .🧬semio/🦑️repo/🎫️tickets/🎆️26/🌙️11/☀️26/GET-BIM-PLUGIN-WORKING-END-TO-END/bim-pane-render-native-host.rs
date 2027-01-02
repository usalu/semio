pub fn wit_pane_render_to_kernel(
    value: crate::wit_pane_render::PaneRenderOutcome,
) -> semio_framework::kernel::PaneRenderOutcome {
    use semio_framework::kernel::{PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt, PaneRenderSurface};
    use crate::wit_pane_render as wit;
    let request = |body: wit::PaneRefreshRequest| PaneRefreshRequest {
        lifetime: wit_lifetime_to_kernel(body.lifetime),
        transition_sequence: body.transition_sequence,
        pane_epoch: body.pane_epoch,
        refresh_id: body.refresh_id,
        window_id: body.window_id,
        window_kind_id: body.window_kind_id,
    };
    let receipt = |body: wit::PaneRenderReceipt| PaneRenderReceipt {
        request: request(body.request),
        surface: PaneRenderSurface { instance: body.surface.instance, surface: body.surface.surface },
        revision: body.revision,
        patch_receipt: wit_patch_receipt_to_kernel(body.patch_receipt),
    };
    match value {
        wit::PaneRenderOutcome::Refreshed(body) => PaneRenderOutcome::Refreshed(receipt(body)),
        wit::PaneRenderOutcome::Unchanged(body) => PaneRenderOutcome::Unchanged(receipt(body)),
        wit::PaneRenderOutcome::Pending(body) => PaneRenderOutcome::Pending(request(body)),
        wit::PaneRenderOutcome::Rejected(body) => PaneRenderOutcome::Rejected(request(body)),
    }
}
