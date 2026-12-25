//! ✳️ model of `semio-s-artifact-trinity-rewriting` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::unnecessary_wraps)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as vcs;
extern crate semio_os_kernel as protocol;
extern crate protocol as replication;
extern crate semio_framework_value_derive as value_derive;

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
                    #[path = "."]
                    pub mod graph_manifest {
                        #[path = "../../../../../../🤖️generated/🫲️rewrite-rule/🦀️.rs"]
                        pub mod rewrite_rule;
                    }
                    #[path = "../../../../../../🔨️modules/⚠️errors/🦀️.rs"]
                    pub mod errors;
                    #[path = "../../../../../../🔨️modules/🔺️model/🦀️.rs"]
                    pub mod model;
                    #[path = "."]
                    pub mod snapshot {
                        #[path="../../🧬️schema/📸️snapshot/🔣️json/🦀️.rs"]
                        pub mod json;
                    }
                    #[path = "."]
                    pub mod mutations {
                        #[path = "../../🧬️schema/🧬️mutations/🧰️support/🦀️.rs"]
                        pub mod support;
                    }
                    #[path = "../../../../../../🔨️modules/🔌️rule-text/🦀️.rs"]
                    pub mod expression;
                    #[path="../../🧬️schema/🌳️typed/📜️rule/🦀️.rs"]
                    pub mod rule;
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod binary {
                        #[path = "../../🚪️io/💾️binary/💡️inferences/🦀️.rs"]
                        pub mod inferences;
                        #[path = "."]
                        pub mod mutations {
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🟢️create-rule-node/🦀️.rs"]
                            pub mod create_rule_node;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🔵️change-rule-node/🦀️.rs"]
                            pub mod change_rule_node;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🔴️delete-rule-node/🦀️.rs"]
                            pub mod delete_rule_node;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🔗️create-rule-edge/🦀️.rs"]
                            pub mod create_rule_edge;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🪢️change-rule-edge/🦀️.rs"]
                            pub mod change_rule_edge;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/✂️delete-rule-edge/🦀️.rs"]
                            pub mod delete_rule_edge;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🏷️rename-rule-variable/🦀️.rs"]
                            pub mod rename_rule_variable;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/❓️edit-condition/🦀️.rs"]
                            pub mod edit_condition;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/📝️set-assignment/🦀️.rs"]
                            pub mod set_assignment;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🧽️remove-assignment/🦀️.rs"]
                            pub mod remove_assignment;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🎛️set-parameter-spec/🦀️.rs"]
                            pub mod set_parameter_spec;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🗜️remove-parameter-spec/🦀️.rs"]
                            pub mod remove_parameter_spec;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/♟️change-strategy/🦀️.rs"]
                            pub mod change_strategy;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/📐️change-rule-layout-point/🦀️.rs"]
                            pub mod change_rule_layout_point;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🫳️drag-rule-nodes/🦀️.rs"]
                            pub mod drag_rule_nodes;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🖼️edit-working-graph/🦀️.rs"]
                            pub mod edit_working_graph;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🗑️remove-rule-layout-point/🦀️.rs"]
                            pub mod remove_rule_layout_point;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🔧️change-parameter-binding/🦀️.rs"]
                            pub mod change_parameter_binding;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/🧹️remove-parameter-binding/🦀️.rs"]
                            pub mod remove_parameter_binding;
                            #[path = "../../🚪️io/💾️binary/🧬️mutations/📍️set-rule-layout-points/🦀️.rs"]
                            pub mod set_rule_layout_points;
                        }
                    }
                    #[path = "."]
                    pub mod text {
                        #[path = "."]
                        pub mod mutations {
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🟢️create-rule-node/🦀️.rs"]
                            pub mod create_rule_node;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🔵️change-rule-node/🦀️.rs"]
                            pub mod change_rule_node;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🔴️delete-rule-node/🦀️.rs"]
                            pub mod delete_rule_node;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🔗️create-rule-edge/🦀️.rs"]
                            pub mod create_rule_edge;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🪢️change-rule-edge/🦀️.rs"]
                            pub mod change_rule_edge;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/✂️delete-rule-edge/🦀️.rs"]
                            pub mod delete_rule_edge;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🏷️rename-rule-variable/🦀️.rs"]
                            pub mod rename_rule_variable;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/❓️edit-condition/🦀️.rs"]
                            pub mod edit_condition;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/📝️set-assignment/🦀️.rs"]
                            pub mod set_assignment;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🧽️remove-assignment/🦀️.rs"]
                            pub mod remove_assignment;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🎛️set-parameter-spec/🦀️.rs"]
                            pub mod set_parameter_spec;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🗜️remove-parameter-spec/🦀️.rs"]
                            pub mod remove_parameter_spec;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/♟️change-strategy/🦀️.rs"]
                            pub mod change_strategy;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/📐️change-rule-layout-point/🦀️.rs"]
                            pub mod change_rule_layout_point;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🫳️drag-rule-nodes/🦀️.rs"]
                            pub mod drag_rule_nodes;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🖼️edit-working-graph/🦀️.rs"]
                            pub mod edit_working_graph;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🗑️remove-rule-layout-point/🦀️.rs"]
                            pub mod remove_rule_layout_point;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🔧️change-parameter-binding/🦀️.rs"]
                            pub mod change_parameter_binding;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/🧹️remove-parameter-binding/🦀️.rs"]
                            pub mod remove_parameter_binding;
                            #[path = "../../🚪️io/📝️text/🧬️mutations/📍️set-rule-layout-points/🦀️.rs"]
                            pub mod set_rule_layout_points;
                        }
                    }
                }
            }
        }
    }
}
