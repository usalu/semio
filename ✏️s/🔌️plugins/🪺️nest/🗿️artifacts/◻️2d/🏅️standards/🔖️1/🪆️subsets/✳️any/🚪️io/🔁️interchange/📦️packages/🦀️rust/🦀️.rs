//! 🔁️ The Nest2D standard 1 interchange codecs and reports.

pub use semio_s_artifact_nest_2d_schema::schema;

pub mod inferences {
    pub use semio_s_artifact_nest_2d_inferences::schema::inferences::*;
}

#[path = "../../🦀️.rs"]
pub mod interchange;
