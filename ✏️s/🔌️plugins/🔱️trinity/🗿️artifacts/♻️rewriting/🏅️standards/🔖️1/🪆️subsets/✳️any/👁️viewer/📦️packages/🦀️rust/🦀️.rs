//! 👁️ Rewriting viewer component.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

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
pub mod viewer {
    #[path = "."]
    pub mod rewriting {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_trinity_rewriting_layout::viewer::rewriting::{config, presence};
        #[path = "../../🗨️messages/🦀️.rs"]
        pub mod messages;
        #[path = "../../🔭️rule-views/🦀️.rs"]
        pub mod rule_views;
        #[path = "../../📝️rule-text/🦀️.rs"]
        pub mod rule_text;
        #[path = "../../🖼️rule-canvas/🦀️.rs"]
        pub mod rule_canvas;
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod view {
                #[path = "../../🎭️modes/👁️view/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod windows {
                    #[path = "../../🎭️modes/👁️view/🪟️windows/📜️rule/🦀️.rs"]
                    pub mod rule;
                    #[cfg(test)]
                    #[path = "../../🎭️modes/👁️view/🪟️windows/📜️rule/🧪️tests/🔬️unit/🦀️.rs"]
                    mod rule_tests;
                }
            }
        }
        #[cfg(test)]
        #[path = "../../🧪️tests/🔬️unit/🦀️.rs"]
        mod tests;
    }
}
