//! 🖥️ The native Store sync actor and the folder event log storage.
//!
//! 🧭️ Native only. Depends on `os-store-sync` and the engine; nothing below depends on it: `ArtifactHost::open` owns the native actor spawn here and the shared registry lives in `ArtifactHostCore`.

#[cfg(not(target_arch = "wasm32"))] #[path = "📥️catalog-root.rs"] pub mod catalog_root;

#[cfg(not(target_arch = "wasm32"))]
#[path = "🎭️actor/🦀️.rs"]
pub mod native_actor;
#[cfg(not(target_arch = "wasm32"))]
pub use native_actor::{ArtifactActorRunnerHandle, ArtifactActorRunnerTicket, ArtifactActorTerminalJob, ArtifactActorTerminalReason, ArtifactActorTerminalState, ArtifactChannels, ArtifactHost, DocumentSocketReactor, DocumentSocketReactorError, DocumentSocketReactorScope};
pub use semio_os_store_sync_folder::{FOLDER_EVENT_MAGIC, FolderEventLogStorage, FolderTextStorage, NativeFolderArchiveSource, NativeFolderArchiveSeal, NativeFolderPairSource, NativeFolderPairSeal, NativeFolderSprPeek, FolderPairScanMeter, FOLDER_ARCHIVE_PAGE_BYTES};
