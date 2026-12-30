//! 🧫️ Generates a 5,000-block Note archive with its real snapshot and history codecs.

use semio_s_artifact_note_note_schema::{note_text_child_record, NoteBlockNode, NoteTextParagraph, NoteTextRun, NOTE_DOCUMENT_SCHEMA};
use semio_s_artifact_note_note_schema::standards::v1::subsets::any::io::{binary, text};
use semio_os_spr::{decode_document_archive_bytes, decode_history, encode_document_archive_bytes, encode_history, DecodeOptions, DocumentArchivePack, EncodeOptions, HistoryLog};

fn main() {
    let output = std::env::args_os().nth(1).expect("output archive path");
    let mut note = text::snapshot::empty_note_snapshot();
    note.id = "note-big".into();
    note.title = Some("Big".into());
    note.pencil_width = Some(2.0);
    for index in 0..5_000 {
        let id = format!("big-{index}");
        let name = format!("Block {index}");
        let x = (index % 71) as f64 * 200.0;
        let y = (index / 71) as f64 * 140.0;
        let block = match index % 3 {
            0 => NoteBlockNode::Widget { id, name, x, y, width: 180.0, height: 120.0, rotation: 0.0, visible: true, locked: false, widget: "note.sticky".into(), state: format!("{{\"color\":\"yellow\",\"text\":\"Sticky {index}\"}}") },
            1 => NoteBlockNode::Math { id, name, x, y, width: 180.0, height: 120.0, rotation: 0.0, visible: true, locked: false, tex: "a^2+b^2=c^2".into(), display_mode: true },
            _ => {
                let paragraphs = vec![NoteTextParagraph { runs: vec![NoteTextRun { text: format!("Block {index}: the quick brown fox"), ..Default::default() }], ..Default::default() }];
                let content = note_text_child_record(&id, &paragraphs);
                NoteBlockNode::Text { id, name, x, y, width: 180.0, height: 120.0, rotation: 0.0, visible: true, locked: false, content, font_size: 16.0, font_weight: "normal".into(), align: "left".into() }
            }
        };
        note.blocks.push(block);
    }
    let pack = binary::snapshot::encode(&note);
    assert_eq!(binary::snapshot::decode(&pack).expect("decode Note pack"), note);
    let history = HistoryLog { doc_id: note.id.clone(), schema: NOTE_DOCUMENT_SCHEMA.into(), ..Default::default() };
    let spr = semio_framework_async::block_on(encode_history(&history, &EncodeOptions::default())).expect("encode history");
    assert_eq!(semio_framework_async::block_on(decode_history(&spr, &DecodeOptions::default())).expect("decode history"), history);
    let bytes = encode_document_archive_bytes(&DocumentArchivePack { parent_pack: pack, parent_spr: spr, members: Vec::new() }).expect("encode archive");
    let decoded = semio_framework_async::block_on(decode_document_archive_bytes(&bytes)).expect("decode archive");
    assert_eq!(binary::snapshot::decode(&decoded.parent_pack).expect("decode archived Note").blocks.len(), 5_000);
    std::fs::write(&output, &bytes).expect("write archive");
    println!("{} bytes; 5,000 blocks (1,667 sticky, 1,667 math, 1,666 text); empty edit history", bytes.len());
}
