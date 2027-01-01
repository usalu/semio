//! 🔭️ The document Original read of a mounted tool: the revocable read authority, its wake, the read session and the paged reader.
#[path="../🎯️completion-and-owned-context/📖️original-authority.rs"]
mod original_authority;
#[path="../🎯️completion-and-owned-context/📖️original-wake.rs"]
mod original_wake;
#[path="../🎯️completion-and-owned-context/📖️original-session.rs"]
mod original_session;
#[path="../🎯️completion-and-owned-context/📚️paged-original.rs"]
mod paged_original;
pub use original_session::DocumentOriginalReadSession;
pub use paged_original::DocumentOriginalPagedRead;
pub use original_wake::DocumentOriginalReadWake;
pub use original_authority::{DocumentOriginalReadAdmission,DocumentOriginalReadAuthority};
#[path="📏️current-range.rs"]
mod current_range;
pub use current_range::{DocumentCurrentByteReadSession, DOCUMENT_CURRENT_BYTE_PAGE_BYTES};
