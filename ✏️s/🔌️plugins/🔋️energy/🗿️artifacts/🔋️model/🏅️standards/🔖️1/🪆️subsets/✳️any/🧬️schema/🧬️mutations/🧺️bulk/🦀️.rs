//! 🧺️ Energy model mutation domain `bulk`: `apply-batch`, many semantic mutations recorded as one operation.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_diff as diff;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;

#[path = "."]
pub mod apply_batch {
    #[path = "🧾️apply-batch/🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "🧾️apply-batch/🔺️diff/🦀️.rs"]
    pub mod diff;
    #[path = "🧾️apply-batch/↩️inverse/🦀️.rs"]
    pub mod inverse;
    #[path = "🧾️apply-batch/🧊️reference/🦀️.rs"]
    mod reference;
}

pub use apply_batch::{apply_batch, compact, ApplyBatch, BatchGroup};
