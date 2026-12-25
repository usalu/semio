//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "../../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "../../../🪆️subsets/✳️any/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::*;
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::model;
                    #[cfg(any(test, feature = "testkit"))]
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::test_support;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences;
                    pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::operations;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::*;
                    }
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::rule;
                }
                #[path = "../../../../../🔨️modules/🧩️registration/🦀️.rs"]
                pub mod registration;
                pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::content;
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod text {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::io::text::snapshot;
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io::text::mutations;
                        pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::io::text::diff;
                    }
                    #[path = "."]
                    pub mod binary {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::io::binary::snapshot;
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io::binary::mutations;
                    }
                    #[path = "."]
                    pub mod sqlite {
                        #[path = "."]
                        pub mod snapshot {
                            pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::io::sqlite::snapshot::*;
                            #[cfg(test)]
                            #[path = "../../../🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs"]
                            pub mod tests;
                        }
                    }
                    #[path = "."]
                    pub mod import {
                        #[path = "."]
                        pub mod deserializers {
                            #[path = "."]
                            pub mod artifacts {
                                pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::io::import::deserializers::artifacts::json;
                            }
                        }
                    }
                    #[path = "."]
                    pub mod export {
                        #[path = "."]
                        pub mod serializers {
                            #[path = "."]
                            pub mod artifacts {
                                pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::io::export::serializers::artifacts::json;
                            }
                        }
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod prune_stubs {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::prune_stubs::*;
    }
    #[path = "."]
    pub mod cap_open_ports {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::cap_open_ports::*;
    }
    #[path = "."]
    pub mod oscillating {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::oscillating::*;
    }
    #[path = "."]
    pub mod blank {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::blank::*;
    }
    #[path = "."]
    pub mod grow_chain {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::grow_chain::*;
    }
    #[path = "."]
    pub mod demo {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::demo::*;
    }
}
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod rewriting {
        pub use semio_s_artifact_trinity_rewriting_editor::editor::rewriting::*;
        #[cfg(test)]
        #[path = "../../../🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs"]
        pub mod tests;
    }
}
#[path = "."]
pub mod viewer {
    #[path = "."]
    pub mod rewriting {
        pub use semio_s_artifact_trinity_rewriting_editor::viewer::rewriting::*;
    }
}
