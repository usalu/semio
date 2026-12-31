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
                        }
                        #[path = "."]
                        pub mod change_rule_node {
                            #[path = "../../../🔵️change-rule-node/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod delete_rule_node {
                            #[path = "../../../🔴️delete-rule-node/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod create_rule_edge {
                            #[path = "../../../🔗️create-rule-edge/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod change_rule_edge {
                            #[path = "../../../🪢️change-rule-edge/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod delete_rule_edge {
                            #[path = "../../../✂️delete-rule-edge/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod rename_rule_variable {
                            #[path = "../../../🏷️rename-rule-variable/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod edit_condition {
                            #[path = "../../../❓️edit-condition/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod set_assignment {
                            #[path = "../../../📝️set-assignment/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod remove_assignment {
                            #[path = "../../../🧽️remove-assignment/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod set_parameter_spec {
                            #[path = "../../../🎛️set-parameter-spec/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod remove_parameter_spec {
                            #[path = "../../../🗜️remove-parameter-spec/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod change_strategy {
                            #[path = "../../../♟️change-strategy/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod edit_working_graph {
                            #[path = "../../../🖼️edit-working-graph/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod change_parameter_binding {
                            #[path = "../../../🔧️change-parameter-binding/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod remove_parameter_binding {
                            #[path = "../../../🧹️remove-parameter-binding/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod change_rule_layout_point {
                            #[path = "../../../📐️change-rule-layout-point/🦀️.rs"]
                            mod component;
                            pub use component::*;
                        }
                        #[path = "."]
                        pub mod remove_rule_layout_point {
                            #[path = "../../../🗑️remove-rule-layout-point/🦀️.rs"]
                            mod component;
                            pub use component::*;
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
