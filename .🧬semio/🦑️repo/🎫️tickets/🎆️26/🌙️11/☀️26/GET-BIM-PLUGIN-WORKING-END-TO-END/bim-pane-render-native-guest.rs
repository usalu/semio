fn kernel_pane_render_to_wit(
    value: &semio_framework::kernel::PaneRenderOutcome,
) -> semio_plugin_abi::wasip2::semio::framework::pane_render_proof::PaneRenderOutcome {
    use semio_framework::kernel::{PaneRefreshRequest, PaneRenderOutcome, PaneRenderReceipt};
    use semio_plugin_abi::wasip2::semio::framework::pane_render_proof as wit;
    let request = |body: &PaneRefreshRequest| wit::PaneRefreshRequest {
        lifetime: kernel_lifetime_to_wit(body.lifetime),
        transition_sequence: body.transition_sequence,
        pane_epoch: body.pane_epoch,
        refresh_id: body.refresh_id,
        window_id: body.window_id.clone(),
        window_kind_id: body.window_kind_id.clone(),
    };
    let receipt = |body: &PaneRenderReceipt| wit::PaneRenderReceipt {
        request: request(&body.request),
        surface: wit_ui::SurfaceRef { instance: body.surface.instance, surface: body.surface.surface.clone() },
        revision: body.revision,
        patch_receipt: kernel_patch_receipt_to_wit(body.patch_receipt),
    };
    match value {
        PaneRenderOutcome::Refreshed(body) => wit::PaneRenderOutcome::Refreshed(receipt(body)),
        PaneRenderOutcome::Unchanged(body) => wit::PaneRenderOutcome::Unchanged(receipt(body)),
        PaneRenderOutcome::Pending(body) => wit::PaneRenderOutcome::Pending(request(body)),
        PaneRenderOutcome::Rejected(body) => wit::PaneRenderOutcome::Rejected(request(body)),
    }
}
