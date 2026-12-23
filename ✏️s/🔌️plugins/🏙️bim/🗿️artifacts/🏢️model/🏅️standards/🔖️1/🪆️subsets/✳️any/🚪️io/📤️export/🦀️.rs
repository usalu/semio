//! 📤️ Foreign formats written from the BIM model: one leaf per target dialect, each a `Serializer<ModelSnapshot>`.





#[path = "📊️csv/🦀️.rs"]
pub mod csv;

pub use semio_s_artifact_bim_model_gbxml::standards::v1::subsets::any::io::export::gbxml;

#[path = "🧵️serializers/🗿️artifacts/🧾️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod json_model;

#[path = "🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
pub mod xlsx;

#[path = "🧵️serializers/🗿️artifacts/🖋️dxf/🔖️r12/✳️any/🦀️.rs"]
pub mod dxf;

#[path = "🧵️serializers/🗿️artifacts/📐️dwg/🔖️ac1024/✳️any/🦀️.rs"]
pub mod dwg;
