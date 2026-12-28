//! 🌐️ The one document-socket I/O reactor of the gateway process.

use crate::errors::{GatewayError, GatewayErrorCode};

/// 🌐️ The process's document-socket I/O reactor, for the hub DOCUMENT SOCKET and nothing else: the one [`semio_os_kernel::sync::DocumentSocketReactor`] the native artifact actors poll their own socket against, so this gateway owns no runtime of its own.
///
/// 🐛️ A hub document opened here dials its socket on a `WorkerPool` thread that no Tokio runtime owns (`semio_os_services::TokioHostRuntime` carries no reactor despite the name), so the first dial panicked with "there is no reactor running" until the caller entered a reactor around `ArtifactHost::open` and the guest codec calls (measured live on hub 7681, 2026-09-22). The same reactor drives the event pump of [`semio_os_kernel::sync::ArtifactHost::pump_events_key`].
pub fn hub_socket_reactor() -> Result<&'static semio_os_kernel::sync::DocumentSocketReactor, GatewayError> {
    semio_os_kernel::sync::DocumentSocketReactor::shared().map_err(|error| GatewayError::new(GatewayErrorCode::Internal, format!("starting the hub document-socket reactor: {error}")))
}
