use super::presentation_into_semio_document::PresentationIntoSemioDocument;
use super::presentation_into_semio_presentation::PresentationIntoSemioPresentation;
use super::semio_presentation_into_presentation::SemioPresentationIntoPresentation;
use crate::{FigureTileDraft, FigureTileFrame, FigureTileSource, PresentationSnapshot};
use semio_framework::io_schema::{IoEntryDescriptor, IoOutcome, IoPayload};
use semio_framework_artifact_reference::ArtifactDialect;
use semio_framework_test_fixtures::fixture_text;
use semio_framework_test_original_snapshot_owners::{original_grant, with_decoding, with_encoding};
use semio_os_kernel::io::io_mechanism::{ArchiveChildren, Deserializer, IoRunControl, Serializer};
use semio_s_artifact_stdio_semio_document::schema::snapshot::{DocBlock, SemioDocumentSnapshot};
use semio_s_artifact_stdio_semio_presentation::schema::snapshot::{SemioPresentationSnapshot, SlideShape};

fn vectors() -> serde_json::Value {
    serde_json::from_str(fixture_text!("../../../../🚪️io/🧪️tests/🧫️fixtures/🌉️hub-deck.json")).expect("neutral deck vectors")
}

fn frame(row: &serde_json::Value) -> FigureTileFrame {
    let at = |index: usize| row[index].as_f64().expect("frame number");
    FigureTileFrame { x: at(0), y: at(1), width: at(2), height: at(3) }
}

fn deck() -> PresentationSnapshot {
    let vectors = vectors();
    let source = &vectors["source"];
    let text = |value: &serde_json::Value| value.as_str().expect("text").to_string();
    let source = FigureTileSource { src: format!("data:{};base64,{}", text(&source["mime"]), text(&source["payload"])), kind: "image".into(), frame: frame(&source["frame"]), source_aspect: source["sourceAspect"].as_f64(), pdf_page: None };
    let tiles = vectors["tiles"].as_array().expect("tiles").iter().map(|row| FigureTileDraft { id: text(&row["id"]), name: text(&row["name"]), crop: frame(&row["crop"]) }).collect::<Vec<_>>();
    crate::presentation_snapshot_with_tiles(&source, &tiles)
}

fn export<T: Serializer<PresentationSnapshot>>(snapshot: &PresentationSnapshot) -> IoOutcome<IoPayload> {
    with_encoding(|owner| semio_framework_async::poll::resolve_ready(T::serialize(snapshot, &ArchiveChildren::empty(), &mut IoRunControl::encoding(owner.native(), original_grant())))).expect("export")
}

fn binary<S: pack::snapshot::ArtifactPack>(outcome: &IoOutcome<IoPayload>) -> S {
    let IoPayload::Binary(bytes) = &outcome.value else { panic!("binary hub snapshot") };
    S::decode_pack(bytes).expect("hub snapshot pack")
}

fn codes<T>(outcome: &IoOutcome<T>) -> Vec<String> {
    outcome.diagnostics.iter().map(|diagnostic| diagnostic.code.to_string()).collect()
}

fn expected(value: &serde_json::Value) -> Vec<String> {
    value.as_array().expect("codes").iter().map(|code| code.as_str().expect("code").to_string()).collect()
}

#[test]
fn slides_keep_tile_order_and_emu_placement() {
    let vectors = vectors();
    let outcome = export::<PresentationIntoSemioPresentation>(&deck());
    assert_eq!(codes(&outcome), expected(&vectors["exportCodes"]));
    let hub: SemioPresentationSnapshot = binary(&outcome);
    let tiles = vectors["tiles"].as_array().expect("tiles");
    assert_eq!(hub.slides.iter().map(|slide| slide.id.as_str()).collect::<Vec<_>>(), tiles.iter().map(|tile| tile["id"].as_str().expect("id")).collect::<Vec<_>>());
    for (slide, row) in hub.slides.iter().zip(vectors["slideFramesEmu"].as_array().expect("frames")) {
        let [SlideShape::Picture { frame, image }] = slide.shapes.as_slice() else { panic!("one picture per slide") };
        assert_eq!(serde_json::json!([frame.origin.x, frame.origin.y, frame.width, frame.height]).as_array().expect("actual").iter().map(|number| number.as_f64()).collect::<Vec<_>>(), row.as_array().expect("row").iter().map(|number| number.as_f64()).collect::<Vec<_>>());
        assert_eq!(image.bytes, semio_framework_value::bytes::decode_base64(vectors["source"]["payload"].as_str().expect("payload")).expect("bytes"));
    }
}

#[test]
fn hub_round_trip_restores_everything_but_the_stated_losses() {
    let source_deck = deck();
    let exported = export::<PresentationIntoSemioPresentation>(&source_deck);
    let restored = with_decoding(|owner| semio_framework_async::poll::resolve_ready(SemioPresentationIntoPresentation::deserialize(&exported.value, &mut IoRunControl::decoding(owner.native(), original_grant())))).expect("import");
    assert!(restored.diagnostics.is_empty(), "{:?}", codes(&restored));
    let (source, tiles) = crate::presentation_working_scene(&restored.value);
    let (mut original_source, original_tiles) = crate::presentation_working_scene(&source_deck);
    original_source.source_aspect = None;
    assert_eq!(source, original_source);
    assert_eq!(tiles, original_tiles);
}

#[test]
fn document_holds_one_page_per_tile_in_order() {
    let vectors = vectors();
    let outcome = export::<PresentationIntoSemioDocument>(&deck());
    assert_eq!(codes(&outcome), expected(&vectors["documentCodes"]));
    let hub: SemioDocumentSnapshot = binary(&outcome);
    let kinds = hub.blocks.iter().map(|block| match block { DocBlock::Heading { .. } => "heading", DocBlock::Image { .. } => "image", DocBlock::PageBreak => "pageBreak", _ => "other" }).collect::<Vec<_>>();
    assert_eq!(serde_json::json!(kinds), vectors["documentBlocks"]);
    let headings = hub.blocks.iter().filter_map(|block| match block { DocBlock::Heading { runs, .. } => Some(runs.iter().map(|run| run.text.as_str()).collect::<String>()), _ => None }).collect::<Vec<_>>();
    assert_eq!(headings, vectors["tiles"].as_array().expect("tiles").iter().map(|tile| tile["name"].as_str().expect("name").to_string()).collect::<Vec<_>>());
}

#[test]
fn descriptors_match_the_neutral_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🚪️io/🧪️tests/🧫️fixtures/📇️descriptor-parity.json")).expect("neutral descriptors");
    let actual = super::io().entries.iter().map(|entry| IoEntryDescriptor { from: ArtifactDialect::from(entry.from), into: ArtifactDialect::from(entry.into), fidelity: entry.fidelity, sniffs: entry.sniff.is_some() }).collect::<Vec<_>>();
    assert_eq!(serde_json::from_str::<serde_json::Value>(&semio_framework_pack_json::to_json_string(&actual)).expect("independent JSON oracle"), fixture["entries"]);
}

#[test]
fn registered_rows_carry_the_deck_through_the_hub() {
    let source_deck = deck();
    let rows = super::io().entries;
    let row = |into_hub: bool| rows.iter().find(|row| (if into_hub { row.into } else { row.from }) == super::presentation_into_semio_presentation::SEMIO_PRESENTATION_DIALECT).expect("registered hub row");
    let native = IoPayload::Binary(<PresentationSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&source_deck));
    let run = |entry: &semio_os_kernel::io::io_mechanism::IoEntry, payload: &IoPayload| with_decoding(|decode| with_encoding(|encode| (entry.run)(payload, &mut IoRunControl::new(decode.native(), encode.native(), original_grant())))).expect("hop").value;
    let restored = run(row(false), &run(row(true), &native));
    let IoPayload::Binary(bytes) = restored else { panic!("native snapshot pack") };
    let restored = <PresentationSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&bytes).expect("native pack");
    assert_eq!(crate::presentation_working_scene(&restored).1, crate::presentation_working_scene(&source_deck).1);
}
