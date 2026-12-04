use semio_s_artifact_stdio_xlsx_base_retained_store::ContentTypeStagedText;

#[path = "../../relationship-source.rs"]
pub mod relationship_source;

#[path = "../../relationship-frame.rs"]
pub mod relationship_frame;

#[path = "../../relationship-producer.rs"]
pub mod relationship_producer;

#[path = "../../relationship-refusal.rs"]
pub mod relationship_refusal;

#[path = "../../relationship-preparation.rs"]
pub mod relationship_preparation;

pub use relationship_preparation::{RetainedRelationship, RetainedRelationshipMutation};
