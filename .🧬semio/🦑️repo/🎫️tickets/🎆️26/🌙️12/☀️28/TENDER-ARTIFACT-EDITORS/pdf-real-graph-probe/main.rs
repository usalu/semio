//! 🧪️ Checks the actual bounded PDF parser against an independently decoded fixture.
use semio_framework_value::ByteReadSource;
use semio_s_artifact_stdio_pdf_mut_family_11::standards::v1_7::subsets::base::{
    io::import::retained_graph::{PdfByteGraphEvent, PdfFilePreparationCursor},
    modules::lexer::CosGrant,
    schema::snapshot::PdfObject,
};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let input = std::fs::read(args.next().expect("PDF fixture path")).expect("fixture bytes");
    let expected = if let Some(path) = args.next() { std::fs::read(path).expect("expected attachment") } else {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../pdf-attachment-copy/cases.json")).unwrap();
        fixture["pdfBody"].as_str().unwrap().as_bytes().to_vec()
    };
    let grant = CosGrant { work: 1, allocation_bytes: 8 * 1024 * 1024, release_bytes: 8 * 1024 * 1024 };
    let mut cursor = PdfFilePreparationCursor::new_attachment_input(100, 8 * 1024 * 1024);
    let mut retained = 0usize;
    let mut ready = false;
    for _ in 0..1_000_000 {
        let turn = cursor.advance(&input, grant, false);
        assert!(turn.work <= 1);
        retained = retained.checked_add(turn.allocated_bytes).unwrap().checked_sub(turn.released_bytes).unwrap();
        match turn.event.expect("PDF parsing") {
            PdfByteGraphEvent::Complete => { ready = true; break; }
            PdfByteGraphEvent::More | PdfByteGraphEvent::Object => {},
            event => panic!("unexpected parser event: {event:?}"),
        }
    }
    assert!(ready, "PDF preparation did not finish");
    let (objects, trailer) = cursor.attachment_input().expect("retained graph");
    assert!(trailer.iter().any(|entry| entry.key == "Root"));
    let mut streams = objects.iter().filter_map(|object| match &object.value {
        PdfObject::Stream { dict, data, filters } if dict.iter().any(|entry| entry.key == "Type" && matches!(&entry.value, PdfObject::Name(name) if name == "EmbeddedFile")) => Some((data, filters)),
        _ => None,
    });
    let (data, filters) = streams.next().expect("fixture attachment");
    assert!(streams.next().is_none(), "fixture has multiple embedded streams");
    assert!(filters.is_empty());
    assert_eq!(data.byte_len(), expected.len());
    let mut actual = vec![0; expected.len()];
    assert_eq!(data.read_bytes(0, &mut actual), expected.len());
    assert_eq!(actual.as_slice(), expected.as_slice());
    cursor.begin_close();
    for _ in 0..1_000_000 {
        let turn = cursor.close_step(grant);
        assert!(turn.work <= 1);
        retained = retained.checked_sub(turn.released_bytes).unwrap();
        if matches!(turn.event.expect("PDF retirement"), PdfByteGraphEvent::Closed) {
            assert_eq!(retained, 0);
            println!("native PDF graph recovered {} exact fixture bytes and retired", expected.len());
            return;
        }
    }
    panic!("PDF graph retirement did not finish");
}
