//! 🪞️ The mirrored module nest of this crate, kept out of the lib root so the root stays pure wiring.

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::*;
                    pub use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::schema::layout;
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::errors;
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::model;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::application;
                    #[cfg(any(test, feature = "testkit"))]
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::test_support;
                    #[path = "."]
                    pub mod snapshot {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::snapshot::*;
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::snapshot::*;
                        pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::snapshot::json;
                        #[cfg(test)]
                        #[path = "../../../../♻️retirement/🧪️tests/🔬️document-retirement/🦀️.rs"]
                        pub mod document_retirement_tests;
                    }
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences;
                    #[path = "."]
                    pub mod diff {
                        pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::diff::*;
                        pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::diff::*;
                        #[cfg(test)]
                        #[path = "../../../../🔺️diff/🧪️tests/🗂️map-ownership/🦀️.rs"]
                        pub mod map_ownership_tests;
                    }
                    #[path = "."]
                    pub mod operations {
                        #[path = "../../../🦀️.rs"]
                        mod component;
                        pub use component::*;
                        #[cfg(test)]
                        #[path = "../../../🧪️tests/🧭️vectors/🦀️.rs"]
                        mod vector_tests;
                    }
                    #[path = "."]
                    pub mod mutations {
                        #[path = "../../../../🧬️mutations/🦀️.rs"]
                        mod component;
                        pub use component::*;
                        pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::mutations::support;
                        #[path = "."]
                        pub mod edit_working_graph {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::edit_working_graph::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::edit_working_graph::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::edit_working_graph::inverse;
                        }
                        #[path = "."]
                        pub mod create_rule_node {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::create_rule_node::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::create_rule_node::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::create_rule_node::inverse;
                        }
                        #[path = "."]
                        pub mod change_rule_node {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_node::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_node::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_node::inverse;
                        }
                        #[path = "."]
                        pub mod delete_rule_node {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::delete_rule_node::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::delete_rule_node::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::delete_rule_node::inverse;
                        }
                        #[path = "."]
                        pub mod create_rule_edge {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::create_rule_edge::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::create_rule_edge::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::create_rule_edge::inverse;
                        }
                        #[path = "."]
                        pub mod change_rule_edge {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_edge::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_edge::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_edge::inverse;
                        }
                        #[path = "."]
                        pub mod delete_rule_edge {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::delete_rule_edge::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::delete_rule_edge::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::delete_rule_edge::inverse;
                        }
                        #[path = "."]
                        pub mod rename_rule_variable {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::rename_rule_variable::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::rename_rule_variable::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::rename_rule_variable::inverse;
                        }
                        #[path = "."]
                        pub mod edit_condition {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::edit_condition::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::edit_condition::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::edit_condition::inverse;
                        }
                        #[path = "."]
                        pub mod set_assignment {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::set_assignment::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::set_assignment::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::set_assignment::inverse;
                        }
                        #[path = "."]
                        pub mod remove_assignment {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_assignment::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_assignment::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_assignment::inverse;
                        }
                        #[path = "."]
                        pub mod set_parameter_spec {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::set_parameter_spec::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::set_parameter_spec::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::set_parameter_spec::inverse;
                        }
                        #[path = "."]
                        pub mod remove_parameter_spec {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::inverse;
                        }
                        #[path = "."]
                        pub mod change_strategy {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_strategy::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_strategy::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_strategy::inverse;
                        }
                        #[path = "."]
                        pub mod change_parameter_binding {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_parameter_binding::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_parameter_binding::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_parameter_binding::inverse;
                        }
                        #[path = "."]
                        pub mod remove_parameter_binding {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::inverse;
                        }
                        #[path = "."]
                        pub mod change_rule_layout_point {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::inverse;
                        }
                        #[path = "."]
                        pub mod remove_rule_layout_point {
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::*;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::diff;
                            pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::inverse;
                        }
                        #[path = "."]
                        pub mod drag_rule_nodes {
                            #[path = "../../../../🧬️mutations/🫳️drag-rule-nodes/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../../🧬️mutations/🫳️drag-rule-nodes/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../../🧬️mutations/🫳️drag-rule-nodes/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod set_rule_layout_points {
                            #[path = "../../../../🧬️mutations/📍️set-rule-layout-points/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../../🧬️mutations/📍️set-rule-layout-points/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../../🧬️mutations/📍️set-rule-layout-points/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::rule;
                }
                #[path = "../../../../../🪆️content/🦀️.rs"]
                pub mod content;
                #[path = "."]
                pub mod io {
                    #[path = "../../../../../🚪️io/🦀️.rs"]
                    mod component;
                    pub use component::*;
                    #[path = "."]
                    pub mod import {
                        #[path = "."]
                        pub mod deserializers {
                            #[path = "."]
                            pub mod artifacts {
                                pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::io::import::deserializers::artifacts::{json, txt};
                            }
                        }
                    }
                    #[path = "."]
                    pub mod export {
                        #[path = "."]
                        pub mod serializers {
                            #[path = "."]
                            pub mod artifacts {
                                pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::io::export::serializers::artifacts::{json, txt};
                            }
                        }
                    }
                    #[path = "."]
                    pub mod binary {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::io::binary::snapshot;
                        #[path = "../../../../../🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
                        pub mod mutations;
                    }
                    #[path = "."]
                    pub mod text {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::io::text::snapshot;
                        pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::io::text::diff;
                        #[path = "../../../../../🚪️io/📝️text/🧬️mutations/🦀️.rs"]
                        pub mod mutations;
                    }
                }
            }
        }
    }
}
#[path = "."]
pub mod examples {
    pub use semio_s_artifact_trinity_rewriting_layout::examples::{blank, cap_open_ports, grow_chain, oscillating, prune_stubs};
    #[path = "."]
    pub mod demo {
        #[cfg(test)]
        #[path = "../../../../../📚️examples/🎬️demo/🧪️tests/🧩️example/🦀️.rs"]
        pub mod tests;
    }
}
