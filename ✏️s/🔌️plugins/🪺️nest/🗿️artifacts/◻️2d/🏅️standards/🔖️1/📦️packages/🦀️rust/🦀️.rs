//! 🔖️ v1 of `semio-s-artifact-nest-2d`: the document, mutations, diff, inference types, codecs and declarations.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as store;

pub mod diff {
    pub use semio_s_artifact_nest_2d_diff::diff::*;
}
pub mod mutations {
    pub use semio_s_artifact_nest_2d_mut_any::mutations::*;
}
pub mod inferences {
    pub use semio_s_artifact_nest_2d_inferences::standards::v1::subsets::any::schema::inferences::*;
}
pub mod schema {
    pub use semio_s_artifact_nest_2d_schema::schema::{nest2d_artifact_schema_descriptor, snapshot, Nest2dArtifact};
    pub use super::diff;
    pub use super::inferences;
    pub use super::mutations;
}

#[path = "../../🦀️.rs"]
mod standard;
pub use standard::*;

#[path = "../../🪆️subsets/✳️any/🚪️io/🦀️.rs"]
pub mod io;

#[doc(hidden)]
#[path = "../../🪆️subsets/✳️any/🏪️document-store/🦀️.rs"]
pub mod document_store;

pub use diff::Nest2dDiff;
pub use mutations::{inverse_nest2d_mutation, Nest2dEnvelope, Nest2dMutation, Nest2dStore};
pub use schema::snapshot::{Nest2dPlacement, Nest2dSnapshot, NEST_2D_DOCUMENT_SCHEMA};

#[path = "."]
pub mod examples {
    #[path = "../../🪆️subsets/✳️any/📚️examples/🗄️cabinet-panels/🦀️.rs"]
    pub mod cabinet_panels;
    #[path = "../../🪆️subsets/✳️any/📚️examples/👕️sweatshirt-marker/🦀️.rs"]
    pub mod sweatshirt_marker;
    #[path = "../../🪆️subsets/✳️any/📚️examples/🐄️leather-hide/🦀️.rs"]
    pub mod leather_hide;
    #[path = "../../🪆️subsets/✳️any/📚️examples/🛤️curved-rails/🦀️.rs"]
    pub mod curved_rails;
    #[path = "../../🪆️subsets/✳️any/📚️examples/🦀️.rs"]
    mod roster;
    pub use roster::*;
}
#[path = "../../🪆️subsets/✳️any/🖼️scene/🦀️.rs"]
pub mod scene;
