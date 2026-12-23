use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding, with_encoding};
use semio_framework_test_fixtures::fixture_text;
use std::{future::Future, task::{Context, Poll, Waker}};
use semio_framework::{io_schema::IoOutcome, io_schema::IoPayload};
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::json::v_rfc8259::any::FormsIntoJson;
use crate::standards::v1::subsets::any::io::import::deserializers::artifacts::json::v_rfc8259::any::JsonIntoForms;
use semio_s_artifact_forms_forms_snapshot::FormsSnapshot;

fn ready<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let Poll::Ready(output) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) else { panic!("io future is ready") };
    output
}

/// 🔮️ `serde_json` (test-only) reads the exported bytes as the committed document, and the import reads them back.
#[test]
fn json_export_is_the_whole_document_and_reads_back() {
    let source = fixture_text!("../../../../../🧪️tests/🧫️fixtures/🔬️contract/💾️persistence/🔣️.json");
    let spec: FormsSnapshot = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    let outcome = with_encoding(|owner| {
        let mut control = IoRunControl::encoding(owner.native(), original_grant());
        ready(FormsIntoJson::serialize(&spec, &ArchiveChildren::empty(), &mut control))
    }).expect("json");
    let IoOutcome { value: IoPayload::Binary(bytes), .. } = outcome else { panic!("binary") };
    let exported: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(exported, serde_json::from_str::<serde_json::Value>(source).unwrap());
    let read = with_decoding(|owner| {
        let mut control = IoRunControl::decoding(owner.native(), original_grant());
        ready(JsonIntoForms::deserialize(&IoPayload::Binary(bytes), &mut control))
    }).expect("import");
    assert_eq!(read.value, spec);
}
