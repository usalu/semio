use super::*;

const HUB_ROUNDTRIP: &str = include_str!("hub-roundtrip.tsv");

#[test]
fn document_roundtrip_keeps_title_heading_and_visible_prose() {
    let source = HUB_ROUNDTRIP.lines().next().unwrap();
    let row: [&str; 7] = source.split('\t').collect::<Vec<_>>().try_into().unwrap();
    let ["document", title, heading, prose, hidden, assigned, hidden_loss] = row else { panic!("document fixture"); };
    let run = |text: &str| DocRun { text: text.into(), style: RunStyle::default() };
    let document = SemioDocumentSnapshot {
        schema: STDIO_SEMIODOCUMENT_DOCUMENT_SCHEMA.into(),
        styles: vec![DocStyle { id: TITLE_STYLE.into(), name: "Title".into(), based_on: None }],
        images: Vec::new(),
        blocks: vec![
            DocBlock::Heading { level: 1, style_id: Some(TITLE_STYLE.into()), runs: vec![run(title)] },
            DocBlock::Heading { level: 2, style_id: None, runs: vec![run(heading)] },
            DocBlock::Paragraph { style_id: None, runs: vec![run(prose)] },
        ],
    };
    let (mut note, diagnostics) = document_to_note(&document);
    assert_eq!(note.title.as_deref(), Some(title));
    assert!(diagnostics.iter().any(|entry| entry.code.as_str() == assigned));
    let mut hidden_block = text_block("fixture-hidden".into(), "Text", [0.0, 0.0, 100.0, 30.0], 0.0, &lines_of(hidden), BODY_SIZE, "normal");
    hide(&mut hidden_block);
    note.blocks.push(hidden_block);
    let (output, diagnostics) = note_to_document(&note);
    let [DocBlock::Heading { level: 1, style_id: Some(style), runs: title_runs }, DocBlock::Heading { level: 2, runs: head_runs, .. }, DocBlock::Paragraph { runs: prose_runs, .. }] = output.blocks.as_slice() else { panic!("unexpected document blocks"); };
    assert_eq!(style, TITLE_STYLE);
    assert_eq!(title_runs[0].text, title);
    assert_eq!(head_runs[0].text, heading);
    assert_eq!(prose_runs[0].text, prose);
    assert_eq!(diagnostics.iter().filter(|entry| entry.code.as_str() == hidden_loss).count(), 1);
}

#[test]
fn drawing_roundtrip_bakes_translation_into_the_stroke_without_changing_its_points() {
    let source = HUB_ROUNDTRIP.lines().nth(1).unwrap();
    let row: [&str; 12] = source.split('\t').collect::<Vec<_>>().try_into().unwrap();
    let ["drawing", tx, ty, x0, y0, x1, y1, left, top, width, height, title_loss] = row else { panic!("drawing fixture"); };
    let number = |value: &str| value.parse::<f64>().unwrap();
    let (x0, y0, x1, y1) = (number(x0), number(y0), number(x1), number(y1));
    let [left, top, width, height] = [left, top, width, height].map(number);
    let mut note = empty_note_snapshot();
    note.title = Some("Waldnotiz".into());
    note.blocks.push(NoteBlockNode::Ink {
        id: "fixture-ink".into(), name: "Ink".into(), x: number(tx), y: number(ty), width, height,
        rotation: 0.0, visible: true, locked: false, points: vec![[x0, y0], [x1, y1]], stroke_width: 2.0, color: [0.25, 0.5, 0.75, 1.0],
    });
    let (drawing, diagnostics) = note_to_drawing(&note);
    assert!(diagnostics.iter().any(|entry| entry.code.as_str() == title_loss));
    let (returned, _) = drawing_to_note(&drawing);
    let [NoteBlockNode::Ink { x, y, width: stored_width, height: stored_height, points, stroke_width, color, .. }] = returned.blocks.as_slice() else { panic!("unexpected drawing blocks"); };
    assert_eq!([*x, *y, *stored_width, *stored_height], [left, top, width, height]);
    assert_eq!(points.as_slice(), [[0.0, 0.0], [width, height]]);
    assert_eq!((*stroke_width, *color), (2.0, [0.25, 0.5, 0.75, 1.0]));
}
