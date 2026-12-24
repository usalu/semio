use crate::{forms_steps, FormsSnapshot};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl};
use semio_framework::io_schema::IoResult;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding, with_encoding};
use std::{future::Future, task::{Context, Poll, Waker}};
use semio_framework::{io_schema::IoOutcome, io_schema::IoPayload};
use semio_s_artifact_stdio_csv::CsvSnapshot;
use crate::standards::v1::subsets::any::io::export::serializers::artifacts::csv::v_rfc4180::any::*;
use semio_os_kernel::io::io_mechanism::{Deserializer, Serializer};
use crate::standards::v1::subsets::any::io::text::snapshot::onboarding_example_spec;

fn ready<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    let Poll::Ready(output) = future.as_mut().poll(&mut Context::from_waker(Waker::noop())) else { panic!("io future is ready") };
    output
}

fn export<S: Serializer<FormsSnapshot>>(spec: &FormsSnapshot) -> IoResult<IoPayload> {
    with_encoding(|owner| {
        let mut control = IoRunControl::encoding(owner.native(), original_grant());
        ready(S::serialize(spec, &ArchiveChildren::empty(), &mut control))
    })
}

fn import<D: Deserializer<FormsSnapshot>>(payload: &IoPayload) -> IoResult<FormsSnapshot> {
    with_decoding(|owner| {
        let mut control = IoRunControl::decoding(owner.native(), original_grant());
        ready(D::deserialize(payload, &mut control))
    })
}

#[test]
fn export_writes_the_definition_table_one_row_per_question() {
    let spec = onboarding_example_spec();
    let question_count: usize = forms_steps(&spec).iter().map(|step| step.blocks.len()).sum();
    let IoOutcome { value: IoPayload::Binary(bytes), .. } = export::<FormsIntoCsv>(&spec).expect("serialize") else {
        panic!("expected a binary payload");
    };
    let csv = <CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("decode");
    assert_eq!(csv.records.len(), question_count + 1, "header + one row per question, no side channel");
    assert_eq!(csv.records[0].fields.iter().map(|field| field.value.as_str()).collect::<Vec<_>>(), semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::DEFINITION_COLUMNS);
}

/// 🔮️ The third-party `csv` and `zip` readers (test-only) read the real bytes stdio's codecs write.
#[test]
fn csv_and_zip_are_real_files_read_by_third_party_readers() {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as exporters;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as importers;
    use std::io::Read;
    let spec = onboarding_example_spec();
    let IoOutcome { value: IoPayload::Binary(pack), .. } = export::<FormsIntoCsv>(&spec).expect("csv") else { panic!("binary") };
    let text = semio_s_artifact_stdio_csv::standards::v_rfc4180::subsets::any::io::text::snapshot::encode_csv(&<CsvSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&pack).expect("csv pack"));
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    assert_eq!(reader.headers().expect("header").iter().collect::<Vec<_>>(), semio_s_artifact_forms_forms_archive_codecs::standards::v1::subsets::any::io::tables::DEFINITION_COLUMNS);
    assert_eq!(reader.records().count(), forms_steps(&spec).iter().map(|step| step.blocks.len()).sum::<usize>());
    let zip = export::<exporters::zip::v2_0::any::FormsIntoZip>(&spec).expect("zip");
    let IoPayload::Binary(zip_pack) = &zip.value else { panic!("binary") };
    let bytes = semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::encode_zip(&<semio_s_artifact_stdio_zip::ZipSnapshot as pack::snapshot::ArtifactPack>::decode_pack(zip_pack).expect("zip pack")).expect("zip bytes");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("the zip crate opens the archive");
    let mut member = String::new();
    archive.by_name(&semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::document_archive_member::<FormsSnapshot>()).expect("dsl member").read_to_string(&mut member).expect("utf-8");
    assert_eq!(member, pack::snapshot::ArtifactDsl::print_dsl(&spec));
    assert_eq!(import::<importers::zip::v2_0::any::ZipIntoForms>(&zip.value).expect("zip back").value, spec);
}

#[test]
fn csv_tsv_and_xlsx_read_back_the_steps_they_wrote() {
    use crate::standards::v1::subsets::any::io::export::serializers::artifacts as exporters;
    use crate::standards::v1::subsets::any::io::import::deserializers::artifacts as importers;
    let spec = onboarding_example_spec();
    let csv = import::<importers::csv::v_rfc4180::any::CsvIntoForms>(&export::<FormsIntoCsv>(&spec).expect("csv").value).expect("csv back").value;
    let tsv = import::<importers::tsv::v_iana::any::TsvIntoForms>(&export::<exporters::tsv::v_iana::any::FormsIntoTsv>(&spec).expect("tsv").value).expect("tsv back").value;
    let xlsx = import::<importers::xlsx::v_ecma_376::any::XlsxIntoForms>(&export::<exporters::xlsx::v_ecma_376::any::FormsIntoXlsx>(&spec).expect("xlsx").value).expect("xlsx back").value;
    for (format, back) in [("csv", csv), ("tsv", tsv), ("xlsx", xlsx)] {
        assert_eq!(forms_steps(&back), forms_steps(&spec), "{format}");
    }
}
