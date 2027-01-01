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
        pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::ids;
        pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::terminology;
        pub use crate::viewer::rewriting::{messages, rule_views};
        #[path = "../../🖌️ui/🦀️.rs"]
        pub mod ui;
        #[path = "../../🪟️window/🎚️config/🧵️job/🦀️.rs"]
        pub mod window_job;
        #[path = "../../🪟️window/🫧️transient/🦀️.rs"]
        pub mod window_selection;
        pub use semio_s_artifact_trinity_rewriting_editor_support::editor::rewriting::{TrinityRewritingCommand, window_config, document, examples, expression_editor, rule_gestures, outcome, preview, apply};
        #[path = "../../🧱️canvases/🦀️.rs"]
        pub mod canvases;
        #[path = "."]
        pub mod commands {
            pub use semio_s_artifact_trinity_rewriting_editor_support::editor::rewriting::commands::{preview_controls, rule_edits};
            #[path = "../../🎮️commands/🖥️set-viewport/🦀️.rs"] pub mod set_viewport;
            #[path = "../../🎮️commands/🔬️set-lod/🦀️.rs"] pub mod set_lod_mode;
            #[path = "../../🎮️commands/🎲️board-events/🦀️.rs"]
            pub mod apply_board_events;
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
pub use semio_s_artifact_trinity_rewriting_viewer::viewer;
