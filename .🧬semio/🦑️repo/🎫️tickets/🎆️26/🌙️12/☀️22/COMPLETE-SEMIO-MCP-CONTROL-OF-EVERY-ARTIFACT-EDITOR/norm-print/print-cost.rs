//! 📏️ What printing the reference EN 1990 document costs: the time of each part of the text print.

use std::io::Write;

use pack::snapshot::{ArtifactDsl, ArtifactPack, ArtifactPackMetadata};
use semio_s_artifact_norm_en1990_model::En1990Snapshot;
use semio_s_plugin_norm_compliance::AnnexChoice;

fn measured<T>(label: &str, run: impl FnOnce() -> T) -> T {
    let started = std::time::Instant::now();
    let value = run();
    writeln!(std::io::stderr(), "[print-cost] {label}: {} us", started.elapsed().as_micros()).expect("stderr");
    value
}

#[test]
fn print_cost_of_the_reference_document() {
    let snapshot = En1990Snapshot::example(AnnexChoice::De);
    measured("record_spec", || <En1990Snapshot as ArtifactPack>::record_spec().map(drop));
    measured("schema_hash", <En1990Snapshot as ArtifactPackMetadata>::native_pack_schema_hash);
    let pack = measured("encode_pack", || snapshot.encode_pack());
    let decoded = measured("decode_pack", || En1990Snapshot::decode_pack(&pack).expect("decode"));
    assert_eq!(decoded, snapshot);
    let text = measured("print_dsl", || snapshot.print_dsl());
    measured("print_dsl again", || assert_eq!(snapshot.print_dsl(), text));
    writeln!(std::io::stderr(), "[print-cost] pack {} bytes, text {} bytes", pack.len(), text.len()).expect("stderr");
}

/// 🧳️ The gateway's print of a stored empty pair: parse pack and spr, then print text and operations, as the guest codec does.
#[semio_framework_async_macros::async_test]
async fn print_cost_of_a_stored_pair() {
    use semio_os_kernel::os_store::text_format::{parse_document_pack, parse_document_text, print_document_pack, print_document_text_with, ParsedDocumentText};
    use semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer;
    use semio_s_artifact_norm_en1990_mutations::En1990Mutation;

    let text = En1990Snapshot::example(AnnexChoice::De).print_dsl();
    let parsed: ParsedDocumentText<En1990Snapshot, En1990Mutation> = parse_document_text(&text, "", &ArtifactPackGenesisProducer).await.expect("text");
    let envelope = parsed.into_envelope();
    let files = print_document_pack(&envelope).await.expect("pair");
    envelope.retire_unadopted();
    let started = std::time::Instant::now();
    let parsed: ParsedDocumentText<En1990Snapshot, En1990Mutation> = parse_document_pack(&files.pack, &files.spr, &ArtifactPackGenesisProducer).await.expect("parse");
    writeln!(std::io::stderr(), "[print-cost] parse_document_pack: {} us", started.elapsed().as_micros()).expect("stderr");
    let envelope = parsed.into_envelope();
    let started = std::time::Instant::now();
    let mirror = print_document_text_with(&envelope, <En1990Snapshot as ArtifactDsl>::print_dsl).await.expect("mirror");
    writeln!(std::io::stderr(), "[print-cost] print_document_text_with: {} us (pack {} spr {} dsl {} bytes)", started.elapsed().as_micros(), files.pack.len(), files.spr.len(), mirror.dsl.len()).expect("stderr");
    envelope.retire_unadopted();
}
