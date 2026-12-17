use super::*;

#[test]
fn dense_cut_uses_one_clear_and_one_recalculation_with_exact_undo() {
    use calamine::{Data, Reader};
    let case: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/dense-cut.json")).unwrap();
    let selected: Vec<String> = serde_json::from_value(case["selected"].clone()).unwrap();
    let before = base();
    let operations = cut(&before, &selected, PREFIX);
    assert_eq!(operations.len(), case["mutationCount"].as_u64().unwrap() as usize);
    assert!(matches!(operations[0], XlsxMutation::ClearCells(_)));
    let after = applied(&before, &operations);
    let first = applied(&before, &cut(&before, &ids(&["rId1!B1"]), PREFIX));
    let scalar = applied(&first, &cut(&first, &ids(&["rId1!B2"]), PREFIX));
    assert_eq!(after, scalar);
    assert_eq!(value(&after, "Sheet1", 1, 1), None);
    assert_eq!(value(&after, "Sheet1", 2, 1), None);
    let restored = undone(&before, &operations);
    assert_eq!(restored, before);
    assert_eq!(applied(&restored, &operations), after);
    let mut oracle: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(encode_xlsx(&after).unwrap())).unwrap();
    let grid = oracle.worksheet_range(case["worksheet"].as_str().unwrap()).unwrap();
    assert!(matches!(grid.get_value((0, 1)), None | Some(Data::Empty)));
    assert!(matches!(grid.get_value((1, 1)), None | Some(Data::Empty)));
    let dependent = &case["dependent"];
    assert_eq!(grid.get_value((dependent["row"].as_u64().unwrap() as u32 - 1, dependent["column"].as_u64().unwrap() as u32)), Some(&Data::Float(dependent["value"].as_f64().unwrap())));
}

#[test]
fn dense_cut_inverse_rejects_an_unrelated_restoration() {
    use protocol::ColdMutation;
    let before = base();
    let operations = cut(&before, &ids(&["rId1!B1", "rId1!B2"]), PREFIX);
    let after_clear = applied(&before, &operations[..1]);
    let mut inverse = operations[0].inverse(&before).unwrap().remove(0);
    let encoded = protocol::OpBinary::encode_op(&inverse).unwrap();
    assert_eq!(<XlsxMutation as protocol::OpBinary>::decode_op(&encoded).unwrap(), inverse);
    let text = protocol::OpText::print_op(&inverse);
    assert_eq!(<XlsxMutation as protocol::OpText>::parse_op(&text).unwrap(), inverse);
    let XlsxMutation::ClearCells(clear) = &mut inverse else { panic!("expected clear inverse") };
    clear.cells[0].column = 0;
    assert!(!matches!(apply_xlsx_mutation(&mut after_clear.clone(), &inverse).admit(), protocol::MutationAdmission::Admitted(_)));
}
