//! ♻️ `trinity.rewrite.rule` artifact — document entities (constitutional: general).

#![allow(clippy::unnecessary_wraps)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;
extern crate protocol as replication;
extern crate semio_framework_value_derive as value_derive;

// 📜️ `RewritingSnapshot`/`RewriteRuleMutation` derive their `pack::snapshot::ArtifactDsl`/`protocol::OpText`
// impls directly (see `#[derive(dsl::DslRecord)]` above and `#[derive(dsl::DslEnum)]` in `🔧️op`) —
// every field already binds through the `dsl::` engine with no foreign types, so no hand-written
// parser/printer or twin type is needed anywhere in this artifact (unlike `jack`'s `JackSnapshot`).

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        pub use semio_s_artifact_trinity_rewriting_v1::standards::v1::*;

        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                pub use semio_s_artifact_trinity_rewriting_v1::standards::v1::subsets::any::*;

                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::*;

                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::errors;
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::model;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::application;
                    #[cfg(any(test, feature = "testkit"))]
pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::test_support;
                    pub use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::schema::graph_manifest;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences;
                    pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::diff;
                    pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::operations;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::*;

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
                            pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::drag_rule_nodes::*;

                            pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::drag_rule_nodes::diff;
                            pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::drag_rule_nodes::inverse;

                        }
                        #[path = "."]
                        pub mod set_rule_layout_points {
                            pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::set_rule_layout_points::*;

                            pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::set_rule_layout_points::diff;
                            pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::set_rule_layout_points::inverse;

                        }
                    }
                }
                pub use semio_s_artifact_trinity_rewriting_v1::standards::v1::subsets::any::registration;
                pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::content;
                #[path = "."]
                pub mod io {
                    pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io::*;
                    pub mod binary {
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io::binary::*;
                        pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::io::binary::diff;
                        pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::io::binary::inferences;
                    }
                    pub mod sqlite {
                        pub use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::io::sqlite::*;
                        pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::io::sqlite::snapshot;
                    }
                    pub mod text {
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io::text::*;
                        pub use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::io::text::inferences;
                    }

                    #[path = "."]
                    pub mod import {
                        #[path = "."]
                        pub mod deserializers {
                            #[path = "."]
                            pub mod artifacts {
                                pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::io::import::deserializers::artifacts::txt;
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
                                pub use semio_s_artifact_trinity_rewriting_mut_any::standards::v1::subsets::any::io::export::serializers::artifacts::txt;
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

        #[path = "."]
        pub mod examples {
            #[path = "."]
            pub mod demo_session {
                pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::examples::demo_session::*;
            }
        }
    }
}

#[path = "."]
pub mod viewer {
    #[path = "."]
    pub mod rewriting {
        pub use semio_s_artifact_trinity_rewriting_editor::viewer::rewriting::*;
        pub use semio_s_artifact_trinity_rewriting_layout::viewer::rewriting::{config, presence};
    }
}
