//! 🧪️ Schema and example test mounts.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_gis_gisterrain_relocated_engine_tests::{gis_terrain_mesh_child_handle, gis_terrain_mesh_content_key, gis_terrain_mesh_from_snapshot, schema, GisTerrainSnapshot};

#[path = "."]
mod mirror {
    #[path = "."]
    pub mod standards {
        #[path = "."]
        pub mod v1 {
            #[path = "."]
            pub mod subsets {
                #[path = "."]
                pub mod any {
                    pub use semio_gis_gisterrain_relocated_engine_tests::standards::v1::subsets::any::io;
                    #[path = "."]
                    pub mod schema {
                        pub use semio_gis_gisterrain_relocated_engine_tests::standards::v1::subsets::any::schema::*;
                    #[cfg(test)]
                    #[path = "../../../🦀️.rs"]
                    pub mod relocated_engine_tests;
                        #[path = "."]
                        pub mod diff {
                            pub use semio_gis_gisterrain_relocated_engine_tests::standards::v1::subsets::any::schema::diff::*;
                        #[cfg(test)]
                        #[path = "../../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs"]
                        pub mod tests;
                        }
                        #[path = "."]
                        pub mod operations {
                            pub use semio_gis_gisterrain_relocated_engine_tests::standards::v1::subsets::any::schema::operations::*;
                        #[cfg(test)]
                        #[path = "../../../../../⚙️operations/🧪️tests/🔬️unit/🦀️.rs"]
                        pub mod tests;
                        #[cfg(test)]
                        #[path = "../../../../../⚙️operations/🧪️tests/🔬️kinds-conformance/🦀️.rs"]
                        pub mod kinds_conformance;
                        }
                    }
                }
            }
        }
    }
#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod demo {
        #[cfg(test)]
        #[path = "../../../../../../📚️examples/🎬️demo/🦀️.rs"]
        mod component;
        #[cfg(test)]
        pub use component::source;
        #[cfg(test)]
        #[path = "../../../../../../📚️examples/🎬️demo/🧪️tests/🧩️example/🦀️.rs"]
        pub mod tests;
    }
    #[cfg(test)]
    #[path = "."]
    pub mod alpine_valley {
        #[path = "../../../../../../📚️examples/🏞️alpine-valley/🦀️.rs"]
        mod component;
        pub use component::source;
        #[path = "../../../../../../📚️examples/🏞️alpine-valley/🧪️tests/🧩️example/🦀️.rs"]
        pub mod tests;
    }
    #[cfg(test)]
    #[path = "."]
    pub mod volcano_crater {
        #[path = "../../../../../../📚️examples/🌋️volcano-crater/🦀️.rs"]
        mod component;
        pub use component::source;
        #[path = "../../../../../../📚️examples/🌋️volcano-crater/🧪️tests/🧩️example/🦀️.rs"]
        pub mod tests;
    }
}
}
pub use mirror::{examples, standards};
