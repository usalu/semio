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
        #[path = "../../../🎮️command/🦀️.rs"]
        mod command;
        pub use command::TrinityRewritingCommand;
        pub use semio_s_artifact_trinity_rewriting_layout::editor::rewriting::{ids, terminology};
        pub use semio_s_artifact_trinity_rewriting_viewer::viewer::rewriting::{messages, rule_views};
        #[path = "../../../🪟️window/🎚️config/🦀️.rs"] pub mod window_config;
        #[path = "../../../📄️document/🦀️.rs"] pub mod document;
        #[path = "../../../📚️examples/🦀️.rs"] pub mod examples;
        #[path = "../../../🧮️expression-editor/🦀️.rs"] pub mod expression_editor;
        #[path = "../../../✋️rule-gestures/🦀️.rs"] pub mod rule_gestures;
        #[path = "../../../🚦️outcome/🦀️.rs"] pub mod outcome;
        #[path = "../../../🏃️preview/🦀️.rs"] pub mod preview;
        #[path = "../../../🏁️apply/🦀️.rs"] pub mod apply;
        #[path = "."] pub mod commands {
            #[path = "../../../🎮️commands/👁️preview-controls/🦀️.rs"] pub mod preview_controls;
            #[path = "../../../🎮️commands/🧾️rule-edits/🦀️.rs"] pub mod rule_edits;
        }
    }
}
