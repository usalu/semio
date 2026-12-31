//! 🧳️ Owned thumbnail staging and validation.

extern crate semio_os_kernel as protocol;

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod io {
                    #[path = "../../🧳️staging.rs"]
                    pub mod thumbnail_staging;
                    #[path = "../../📖️original-leaves.rs"]
                    mod original_preview;
                    pub use original_preview::original_job::OriginalPreviewJob;
                    #[path = "../../🏠️viewer-cache.rs"]
                    pub mod viewer_cache;
                    #[path = "../../🏠️frames-cache.rs"]
                    pub mod frames_cache;
                    #[path = "../../🧵️gallery-job.rs"]
                    pub mod gallery_job;
                }
            }
        }
    }
}
