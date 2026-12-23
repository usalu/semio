//! ⚖️ mut-family of `semio-s-artifact-wfc-grid3d` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

pub mod diff {
    pub use crate::standards::v1::subsets::any::schema::diff::*;
}
pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}
#[cfg(test)]
pub mod examples {
    pub use crate::standards::v1::subsets::any::examples::*;
}

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod examples {
                    pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::examples::blocks;
                    pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::examples::pipes_3d;
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod text {
                        #[path = "."]
                        pub mod snapshot {
                            pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::io::text::snapshot::*;
                            #[cfg(test)]
                            #[path = "../../../../../🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                    }
                }
                #[path = "."]
                pub mod schema {
                    #[path = "."]
                    pub mod diff {
                        pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::schema::diff::*;
                        #[cfg(test)]
                        #[path = "../../../../🔺️diff/🧪️tests/🔬️unit/🦀️.rs"]
                        pub mod tests;
                    }
                    pub use semio_s_artifact_wfc_grid3d_snapshot::standards::v1::subsets::any::schema::snapshot;
                    #[path = "."]
                    pub mod mutations {
                        #[path = "."]
                        pub mod change_tile_weight {
                            #[path = "../../🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        pub use semio_s_artifact_wfc_grid3d_settings::standards::v1::subsets::any::schema::mutations::change_tile_media;
                        #[path = "."]
                        pub mod create_rule {
                            #[path = "../../../🚦️create-rule/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🚦️create-rule/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🚦️create-rule/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod delete_rule {
                            #[path = "../../../❌️delete-rule/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../❌️delete-rule/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../❌️delete-rule/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod pin_cell {
                            #[path = "../../../📌️pin-cell/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../📌️pin-cell/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../📌️pin-cell/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod unpin_cell {
                            #[path = "../../../📍️unpin-cell/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../📍️unpin-cell/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../📍️unpin-cell/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod mask_cell {
                            #[path = "../../../🚫️mask-cell/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🚫️mask-cell/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🚫️mask-cell/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod unmask_cell {
                            #[path = "../../../🔓️unmask-cell/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔓️unmask-cell/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔓️unmask-cell/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod restrict_cell {
                            #[path = "../../../🎚️restrict-cell/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🎚️restrict-cell/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🎚️restrict-cell/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }

                        #[path = "."]
                        pub mod unrestrict_cell {
                            #[path = "../../../🕊️unrestrict-cell/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🕊️unrestrict-cell/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🕊️unrestrict-cell/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod set_cell_pins {
                            #[path = "../../../🧳️set-cell-pins/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🧳️set-cell-pins/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🧳️set-cell-pins/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod replace_content {
                            #[path = "../../../🔁️replace-content/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔁️replace-content/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔁️replace-content/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_rule {
                            #[path = "../../../🔀️change-rule/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔀️change-rule/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔀️change-rule/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        pub use semio_s_artifact_wfc_grid3d_settings::standards::v1::subsets::any::schema::mutations::change_tile_label;
                        #[path = "."]
                        pub mod rename_tile {
                            #[path = "../../../🏷️rename-tile/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🏷️rename-tile/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🏷️rename-tile/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                }
            }
        }
    }
}
