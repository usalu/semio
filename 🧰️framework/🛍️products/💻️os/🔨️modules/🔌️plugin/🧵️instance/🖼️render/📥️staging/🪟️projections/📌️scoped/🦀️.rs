//! 📌️ Admission of a mounted panel refresh into the typed UI outbox.

use semio_framework::kernel::UiDirtyScope;
use semio_plugin_ownership::bounded_ownership::ArtifactFixedQueue;

/// 🖼️ Acknowledges a panel refresh after a queued scope covers its body.
pub(super) fn admit_mounted_panel_refresh(
    pending: Option<&'static str>,
    cancelled: bool,
    outbox: &mut ArtifactFixedQueue<UiDirtyScope>,
    acknowledge: impl FnOnce(&'static str),
) -> bool {
    let Some(panel) = pending else { return true };
    if cancelled { return false; }
    if !outbox.items.iter().any(|scope| scope.wants_panel_body(panel)) {
        if !outbox.can_push() { return false; }
        let refresh = UiDirtyScope::Partial {
            window_bodies: Vec::new(),
            panel_bodies: vec![panel.into()],
            utilities: false,
            tools: false,
            engagements: false,
            measures: false,
            labels: false,
        };
        if outbox.push(refresh).is_err() { return false; }
    }
    acknowledge(panel);
    true
}
