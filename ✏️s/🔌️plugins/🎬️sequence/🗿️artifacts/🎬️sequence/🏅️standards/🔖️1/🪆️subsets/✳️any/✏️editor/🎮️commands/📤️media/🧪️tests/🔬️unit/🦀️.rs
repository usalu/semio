use super::*;

#[test]
fn an_oversized_or_unreadable_file_is_refused() {
    let current = SequenceWorkingScene::default();
    assert!(import_leaves(&current, "a.csv", &vec![b'a'; SEQUENCE_FILE_RAW_BYTES as usize + 1]).is_err());
    assert!(import_leaves(&current, "a.pdf", b"%PDF").is_err());
    assert!(export_effects(&SequenceHostSnapshot { schema: String::new(), steps: Vec::new(), edges: Vec::new() }, "pdf", None).is_err());
}

#[test]
fn a_data_url_and_plain_text_are_the_same_file() {
    assert_eq!(opened_file_bytes("data:text/csv;base64,aWQKYQo=").unwrap(), b"id\na\n");
    assert_eq!(opened_file_bytes("id\na\n").unwrap(), b"id\na\n");
}

#[test]
fn a_loss_notice_speaks_the_view_language() {
    let losses = [Loss { code: "sequence.exchange.separator", place: "row 2".into() }];
    let text = |german| match loss_notice(&losses, german) {
        Some(Effect::Notify { message }) => message,
        other => panic!("{other:?}"),
    };
    assert!(text(Some(false)).contains("line break"));
    assert!(text(Some(true)).contains("Zeilenumbruch"));
    assert!(text(None).contains("line break") && text(None).contains("Zeilenumbruch"));
    assert!(loss_notice(&[], Some(true)).is_none());
}
