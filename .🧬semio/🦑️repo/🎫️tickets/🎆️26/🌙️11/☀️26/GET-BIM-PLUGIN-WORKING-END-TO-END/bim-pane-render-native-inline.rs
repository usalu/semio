fn pane_request<S: Sink>(sink: &mut S, value: &semio_framework_kernel::PaneRefreshRequest) {
    sink.put(br#"{"lifetime":"#);
    lifetime(sink, &value.lifetime);
    sink.put(br#","transitionSequence":"#);
    uint(sink, value.transition_sequence);
    sink.put(br#","paneEpoch":"#);
    uint(sink, value.pane_epoch);
    sink.put(br#","refreshId":"#);
    uint(sink, value.refresh_id);
    sink.put(br#","windowId":"#);
    text(sink, &value.window_id);
    sink.put(br#","windowKindId":"#);
    text(sink, &value.window_kind_id);
    sink.put(b"}");
}

fn pane_render_receipt<S: Sink>(sink: &mut S, value: &semio_framework_kernel::PaneRenderReceipt) {
    sink.put(br#"{"request":"#);
    pane_request(sink, &value.request);
    sink.put(br#","surface":{"instance":"#);
    uint(sink, u64::from(value.surface.instance));
    sink.put(br#","surface":"#);
    text(sink, &value.surface.surface);
    sink.put(br#"},"revision":"#);
    uint(sink, value.revision);
    sink.put(br#","patchReceipt":"#);
    patch_receipt(sink, &value.patch_receipt);
    sink.put(b"}");
}

fn pane_render<S: Sink>(sink: &mut S, value: &semio_framework_kernel::PaneRenderOutcome) {
    use semio_framework_kernel::PaneRenderOutcome;
    sink.put(br#"{"tag":"#);
    match value {
        PaneRenderOutcome::Refreshed(body) => {
            sink.put(br#""refreshed","val":"#);
            pane_render_receipt(sink, body);
        }
        PaneRenderOutcome::Unchanged(body) => {
            sink.put(br#""unchanged","val":"#);
            pane_render_receipt(sink, body);
        }
        PaneRenderOutcome::Pending(body) => {
            sink.put(br#""pending","val":"#);
            pane_request(sink, body);
        }
        PaneRenderOutcome::Rejected(body) => {
            sink.put(br#""rejected","val":"#);
            pane_request(sink, body);
        }
    }
    sink.put(b"}");
}
