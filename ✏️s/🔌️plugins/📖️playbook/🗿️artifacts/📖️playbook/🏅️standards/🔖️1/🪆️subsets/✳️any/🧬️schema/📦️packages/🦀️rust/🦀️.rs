//! 🧬️ schema of `semio-s-artifact-playbook-playbook` — a path-preserving carve of the artifact root mounts.

extern crate semio_framework_schema as framework_schema;

pub use crate::playbook::PLAYBOOK_DOCUMENT_SCHEMA;
pub use crate::schema::snapshot::PlaybookSnapshot;
pub use crate::playbook::PlaybookBlock;
use semio_framework_artifact_playbook_playbook as playbook;
pub use crate::playbook::PlaybookBlockOption;
pub use crate::playbook::PlaybookExpr;
pub use crate::playbook::PlaybookSpec;
pub use crate::playbook::PlaybookStep;
pub use crate::playbook::PlaybookVectorField;
pub use crate::playbook::PLAYBOOK_BUILTIN_KINDS;
pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}
pub use semio_s_artifact_playbook_playbook_snapshot::{PlaybookFlowChild};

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
                    #[path = "../../🦀️.rs"]
                    mod component;
                    pub use component::*;
                    pub use semio_s_artifact_playbook_playbook_snapshot::standards::v1::subsets::any::schema::snapshot;
                    pub use semio_s_artifact_playbook_playbook_snapshot::standards::v1::subsets::any::schema::diff;
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod text {
                        pub use semio_s_artifact_playbook_playbook_snapshot::standards::v1::subsets::any::io::text::diff;
                    }
                    #[path = "../../../🚪️io/💾️binary/🦀️.rs"]
                    pub mod binary;
                }
            }
        }
    }
}
