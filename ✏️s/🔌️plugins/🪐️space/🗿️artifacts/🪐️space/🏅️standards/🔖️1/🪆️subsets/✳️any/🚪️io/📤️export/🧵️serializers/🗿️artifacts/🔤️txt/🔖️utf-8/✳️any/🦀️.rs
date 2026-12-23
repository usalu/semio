//! 🏢️ space index → txt: the body is the index's own canonical DSL text, verbatim.
use crate::standards::v1::subsets::any::schema::snapshot::SSpaceSnapshot;

pub fn serialize_bytes(snapshot: &SSpaceSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    Ok(<SSpaceSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(snapshot).into_bytes())
}
