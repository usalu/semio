use semio_os_kernel::io::io_mechanism::ArchiveChildren;
use semio_framework::io_schema::IoPayload;
use semio_s_artifact_stdio_json::JsonSnapshot;
#[allow(unused_imports)]
use crate::WriterSnapshot;
#[allow(unused_imports)]
use semio_os_kernel::io::io_mechanism::Serializer;
#[allow(unused_imports)]
use semio_framework::io_schema::{IoFidelity, IoOutcome, IoResult};
#[allow(unused_imports)]
use semio_framework_artifact_reference::{Dialect, StandardId, SubsetId};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::*;
use semio_os_kernel::io::io_mechanism::Deserializer;

#[semio_framework_async_macros::async_test]
async fn writer_into_json_round_trips_through_json_into_writer() {
    let original = crate::writer_snapshot_with_text("writer.document", "id", "plain", "writer://id", "hello");
    let outcome = semio_framework_test_original_snapshot_owners::with_encoding(|owner| semio_framework_async::poll::resolve_ready(WriterIntoJson::serialize(&original, &semio_os_kernel::io::io_mechanism::ArchiveChildren::empty(), &mut semio_os_kernel::io::io_mechanism::IoRunControl::encoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("serialize");
    let IoPayload::Text(text) = &outcome.value else { panic!("JSON native Text carrier") };
    let json = <JsonSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text).expect("actual JSON native owner");
    let expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&original)).unwrap();
    let observed: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_string(&json.to_pack_value())).unwrap();
    assert_eq!(observed, expected, "independent full Writer JSON fields");
    let back = semio_framework_test_original_snapshot_owners::with_decoding(|owner| semio_framework_async::poll::resolve_ready(crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::JsonIntoWriter::deserialize(&outcome.value, &mut semio_os_kernel::io::io_mechanism::IoRunControl::decoding(owner.native(), semio_framework_test_original_snapshot_owners::original_grant())))).expect("deserialize");
    assert_eq!(back.value, original);
}
