use super::*;

#[test]
fn seal_telemetry_accumulates_and_drains() {
    take_seal_traversal_costs();
    take_seal_windows();
    note_seal_traversal(0, RetainedCloneProgress { copied_items: 2, copied_bytes: 9, ..Default::default() });
    note_seal_traversal(0, RetainedCloneProgress { copied_items: 1, copied_bytes: 4, ..Default::default() });
    note_seal_window(SealWindow::Refused, 7);
    note_seal_window(SealWindow::Refused, 3);
    assert_eq!(take_seal_traversal_costs(), vec![("semantic", SealTraversalCost { advances: 2, copied_items: 3, copied_bytes: 13 })]);
    assert_eq!(take_seal_windows(), [(0, 0), (2, 10), (0, 0)]);
    assert!(take_seal_traversal_costs().is_empty());
    assert_eq!(take_seal_windows(), [(0, 0); 3]);
}
