//! 🌡 Owns the bitmap fill tool run: the headless collapse job, its tick payload and the publication laws.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as vcs;

pub mod schema {
    pub use semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::schema::snapshot;
}
pub mod inferences {
    pub use semio_s_artifact_wfc_bitmap_inferences::standards::v1::subsets::any::schema::inferences::*;
    pub use semio_s_artifact_wfc_bitmap_inferences::host::inferences::*;
}
pub mod standards {
    pub mod v1 {
        pub mod subsets {
            pub mod any {
                pub mod io {
                    pub mod text {
                        pub use semio_s_artifact_wfc_bitmap_snapshot::standards::v1::subsets::any::io::text::snapshot;
                    }
                }
            }
        }
    }
}
pub mod editor {
    pub mod bitmap {
        pub use semio_s_artifact_wfc_bitmap_transient::editor::bitmap::transient;
    }
}

#[path = "../../🦀️.rs"]
mod component;
pub use component::*;
