//! ✏️ editor of `semio-s-artifact-trinity-rewriting` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::unnecessary_wraps)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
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
                    pub use semio_s_artifact_trinity_rewriting_schema::standards::v1::subsets::any::schema::*;
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::model;
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::operations;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::schema::mutations::*;
                    }
                    pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::rule;
                    #[cfg(test)]
                    pub use semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::test_support;
                }
                pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::content;
                pub use semio_s_artifact_trinity_rewriting_operations::standards::v1::subsets::any::io;
            }
        }
    }
}
#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod demo {
        pub use semio_s_artifact_trinity_rewriting_layout::examples::demo::*;
    }
    pub use semio_s_artifact_trinity_rewriting_layout::examples::{blank, cap_open_ports, grow_chain, oscillating, prune_stubs};
}
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod rewriting {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../🪟️window/🎚️config/🦀️.rs"]
        pub mod window_config;
        pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::ids;
        pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::terminology;
        pub use crate::viewer::rewriting::{messages, rule_views};
        #[path = "../../🖌️ui/🦀️.rs"]
        pub mod ui;
        #[path = "../../📄️document/🦀️.rs"]
        pub mod document;
        #[path = "../../📚️examples/🦀️.rs"]
        pub mod examples;
        #[path = "../../🧮️expression-editor/🦀️.rs"]
        pub mod expression_editor;
        #[path = "../../✋️rule-gestures/🦀️.rs"]
        pub mod rule_gestures;
        #[path = "../../🧱️canvases/🦀️.rs"]
        pub mod canvases;
        #[path = "../../🚦️outcome/🦀️.rs"]
        pub mod outcome;
        #[path = "../../🏃️preview/🦀️.rs"]
        pub mod preview;
        #[path = "../../🏁️apply/🦀️.rs"]
        pub mod apply;
        #[path = "."]
        pub mod commands {
            #[path = "../../🎮️commands/🕸️node-graph-edit/🦀️.rs"]
            pub mod node_graph_edit;
            #[path = "../../🎮️commands/🧾️rule-edits/🦀️.rs"]
            pub mod rule_edits;
            #[path = "../../🎮️commands/👁️preview-controls/🦀️.rs"]
            pub mod preview_controls;
            #[path = "../../🎮️commands/🩹️patch-nodes/🦀️.rs"]
            pub mod patch_nodes;
            #[path = "../../🎮️commands/➕️add-working-node/🦀️.rs"]
            pub mod add_working_node_command;
            #[path = "../../🎮️commands/♻️reset-rule/🦀️.rs"]
            pub mod reset_rule;
            #[path = "../../🎮️commands/🎯️set-active-example/🦀️.rs"]
            pub mod set_active_example;
            #[path = "../../🎮️commands/🧹️reorganize/🦀️.rs"]
            pub mod reorganize;
            #[path = "../../🎮️commands/🖥️set-viewport/🦀️.rs"]
            pub mod set_viewport;
            #[path = "../../🎮️commands/🔬️set-lod/🦀️.rs"]
            pub mod set_lod_mode;
            #[path = "../../🎮️commands/📤️graph/🦀️.rs"]
            pub mod graph_files;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::modes::edit::*;
                #[path = "."]
                pub mod windows {
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/⬅️before/🦀️.rs"]
                    pub mod before;
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/⏭️after/🦀️.rs"]
                    pub mod after;
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/👈️lhs/🦀️.rs"]
                    pub mod lhs;
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/➡️rhs/🦀️.rs"]
                    pub mod rhs;
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/🔎️jack/🦀️.rs"]
                    pub mod jack;
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/🧮️expression/🦀️.rs"]
                    pub mod expression;
                    #[path = "../../🎭️modes/✏️edit/🪟️windows/🎛️parameters/🦀️.rs"]
                    pub mod parameters;
                }
            }
        }
        #[path = "."]
        pub mod panels {
            #[path = "../../📌️panels/🗿️artifact/🦀️.rs"]
            pub mod document;
            #[path = "../../📌️panels/📚️catalogue/🦀️.rs"]
            pub mod catalogue;
            #[path = "../../📌️panels/🔍️inspection/🦀️.rs"]
            pub mod inspection;
        }
    }
}
#[path = "."]
pub mod viewer {
    #[path = "."]
    pub mod rewriting {
        #[path = "../../../👁️viewer/🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_trinity_rewriting_layout::viewer::rewriting::{config, presence};
        #[path = "../../../👁️viewer/🗨️messages/🦀️.rs"]
        pub mod messages;
        #[path = "../../../👁️viewer/🔭️rule-views/🦀️.rs"]
        pub mod rule_views;
        #[path = "../../../👁️viewer/📝️rule-text/🦀️.rs"]
        pub mod rule_text;
        #[path = "../../../👁️viewer/🖼️rule-canvas/🦀️.rs"]
        pub mod rule_canvas;
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod view {
                #[path = "../../../👁️viewer/🎭️modes/👁️view/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod windows {
                    #[path = "../../../👁️viewer/🎭️modes/👁️view/🪟️windows/📜️rule/🦀️.rs"]
                    pub mod rule;
                    #[cfg(test)]
                    #[path = "../../../👁️viewer/🎭️modes/👁️view/🪟️windows/📜️rule/🧪️tests/🔬️unit/🦀️.rs"]
                    mod rule_tests;
                }
            }
        }
        #[cfg(test)]
        #[path = "../../../👁️viewer/🧪️tests/🔬️unit/🦀️.rs"]
        mod tests;
    }
}
