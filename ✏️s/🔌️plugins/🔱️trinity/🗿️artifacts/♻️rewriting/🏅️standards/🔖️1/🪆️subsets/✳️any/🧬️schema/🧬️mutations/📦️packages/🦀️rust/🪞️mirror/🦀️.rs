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
                    pub use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::schema::layout;
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::model;
                    #[path = "."]
                    pub mod snapshot {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::snapshot::*;
                        pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::snapshot::json;
                    }
                    #[path = "."]
                    pub mod inferences {
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences::*;
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences::*;
                        #[path = "."]
                        pub mod bounds {
                            pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences::bounds::*;
                            #[cfg(test)]
                            //#region 🧪️Tests
                            #[path = "../../../../💡️inferences/📦bounds/🧪️tests/🔬️unit/🦀️.rs"]
                            pub mod tests;
                        }
                        #[cfg(test)]
                        //#region 🧪️Tests
                        #[path = "../../../../💡️inferences/🧪️tests/🔬️unit/🦀️.rs"]
                        pub mod tests;
                    }
                    pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::diff;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::mutations::support;
                        #[path = "."]
                        pub mod create_rule_node {
                            #[path = "../../../🟢️create-rule-node/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🟢️create-rule-node/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🟢️create-rule-node/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_rule_node {
                            #[path = "../../../🔵️change-rule-node/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔵️change-rule-node/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔵️change-rule-node/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod delete_rule_node {
                            #[path = "../../../🔴️delete-rule-node/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔴️delete-rule-node/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔴️delete-rule-node/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod create_rule_edge {
                            #[path = "../../../🔗️create-rule-edge/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔗️create-rule-edge/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔗️create-rule-edge/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_rule_edge {
                            #[path = "../../../🪢️change-rule-edge/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🪢️change-rule-edge/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🪢️change-rule-edge/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod delete_rule_edge {
                            #[path = "../../../✂️delete-rule-edge/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../✂️delete-rule-edge/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../✂️delete-rule-edge/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod rename_rule_variable {
                            #[path = "../../../🏷️rename-rule-variable/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🏷️rename-rule-variable/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🏷️rename-rule-variable/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod edit_condition {
                            #[path = "../../../❓️edit-condition/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../❓️edit-condition/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../❓️edit-condition/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod set_assignment {
                            #[path = "../../../📝️set-assignment/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../📝️set-assignment/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../📝️set-assignment/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod remove_assignment {
                            #[path = "../../../🧽️remove-assignment/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🧽️remove-assignment/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🧽️remove-assignment/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod set_parameter_spec {
                            #[path = "../../../🎛️set-parameter-spec/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🎛️set-parameter-spec/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🎛️set-parameter-spec/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod remove_parameter_spec {
                            #[path = "../../../🗜️remove-parameter-spec/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🗜️remove-parameter-spec/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🗜️remove-parameter-spec/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_strategy {
                            #[path = "../../../♟️change-strategy/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../♟️change-strategy/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../♟️change-strategy/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod edit_working_graph {
                            #[path = "../../../🖼️edit-working-graph/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🖼️edit-working-graph/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🖼️edit-working-graph/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_parameter_binding {
                            #[path = "../../../🔧️change-parameter-binding/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🔧️change-parameter-binding/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🔧️change-parameter-binding/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod remove_parameter_binding {
                            #[path = "../../../🧹️remove-parameter-binding/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🧹️remove-parameter-binding/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🧹️remove-parameter-binding/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod change_rule_layout_point {
                            #[path = "../../../📐️change-rule-layout-point/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../📐️change-rule-layout-point/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../📐️change-rule-layout-point/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                        #[path = "."]
                        pub mod remove_rule_layout_point {
                            #[path = "../../../🗑️remove-rule-layout-point/🦀️.rs"]
                            mod component;
                            pub use component::*;
                            #[path = "../../../🗑️remove-rule-layout-point/🔺️diff/🦀️.rs"]
                            pub mod diff;
                            #[path = "../../../🗑️remove-rule-layout-point/↩️inverse/🦀️.rs"]
                            pub mod inverse;
                        }
                    }
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::rule;
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod export {
                        #[path = "."]
                        pub mod serializers {
                            #[path = "."]
                            pub mod artifacts {
                                #[path = "."]
                                pub mod txt {
                                    #[path = "."]
                                    pub mod v_utf_8 {
                                        #[path = "."]
                                        pub mod any {
                                            #[path = "../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔤️txt/🔖️utf-8/✳️any/🦀️.rs"]
                                            mod component;
                                            pub use component::*;
                                        }
                                    }
                                }
                                #[path = "."]
                                pub mod json {
                                    #[path = "."]
                                    pub mod v_rfc8259 {
                                        #[path = "."]
                                        pub mod any {
                                            #[path = "../../../../../🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs"]
                                            mod component;
                                            pub use component::*;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
