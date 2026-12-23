//! 🪣 Owns the Grid3D WFC fill tool run: the interactive collapse job, its tick payload and the publication laws.

pub mod schema {
    pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::schema::snapshot;
    pub use semio_s_artifact_wfc_grid3d_inferences::standards::v1::subsets::any::schema::inferences;
    pub use semio_s_artifact_wfc_grid3d_inferences::standards::v1::subsets::any::schema::scene_internals;
}
pub mod host {
    pub use semio_s_artifact_wfc_grid3d_inferences::host::inferences;
}
pub mod examples {
    pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::examples::*;
}

#[path = "../../🦀️.rs"]
mod component;
pub use component::*;
