//! 📑 Owns the 3D WFC fill tool run: the graph collapse job, its tick payload and the transient it publishes.

pub use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::Wfc3dSnapshot;

pub mod inferences {
    pub use semio_s_artifact_wfc_3d_inferences::standards::v1::subsets::any::schema::inferences::*;
}
pub mod editor {
    pub mod wfc3d {
        pub use semio_s_artifact_wfc_3d_transient::editor::wfc3d::transient;
    }
}

#[path = "../../🦀️.rs"]
mod component;
pub use component::*;
