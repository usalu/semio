//! 📸️ Persisted 3D nesting snapshot and its owned serialization implementations.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as store;

#[path = "../../🦀️.rs"]
pub mod snapshot;
pub mod schema { pub use crate::snapshot; }
#[path = "../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
pub mod text_snapshot;
#[path = "../../../../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
pub mod binary_snapshot;
#[path = "../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
pub mod sqlite_snapshot;
pub mod io {
    pub mod text { pub use crate::text_snapshot as snapshot; }
    pub mod binary { pub use crate::binary_snapshot as snapshot; }
    pub use crate::sqlite_snapshot as sqlite;
}
