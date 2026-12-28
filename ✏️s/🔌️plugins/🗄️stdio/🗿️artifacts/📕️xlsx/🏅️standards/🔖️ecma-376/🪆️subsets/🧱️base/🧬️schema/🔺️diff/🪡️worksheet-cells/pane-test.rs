use super::*;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use xlsx_inferences::cell_address::xlsx_worksheet_address;
use xlsx_model::{construction::build_minimal_xlsx, diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartModification, XlsxXmlPartsDelta}, snapshot::{XlsxSheet, XlsxWorkbook}};

fn apply(snapshot: &XlsxSnapshot, address: &XlsxWorksheetAddress, document: XmlDiff) -> XlsxSnapshot {
    let diff = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta { modified: vec![XlsxXmlPartModification { id: address.part_path.clone(), patch: XlsxXmlPartDiff { content_type: None, document: Some(document) } }], ..Default::default() }), ..Default::default() };
    protocol::apply_diff_cold(&diff, snapshot).unwrap()
}

#[test]
fn pane_patch_preserves_views_and_selections_and_undoes_exactly() {
    for line in include_str!("pane-fixture.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, action, original, expected] = fields.as_slice() else { panic!("pane fixture") };
        let mut before = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], ..Default::default() });
        let initial = xlsx_worksheet_address(&before, "Sheet1").unwrap();
        before.xml_parts.iter_mut().find(|part| part.path == initial.part_path).unwrap().document = xml_document_from_text(original).unwrap();
        let address = xlsx_worksheet_address(&before, "Sheet1").unwrap();
        let revision = pane_view_revision(&before, &address.part_path, 0).unwrap();
        let edit = if *action == "freeze" { PaneEdit::FreezeTopRow } else { PaneEdit::Unfreeze };
        assert!(worksheet_pane_patch(&before, &address.part_path, 0, "stale", edit).is_err(), "{id}");
        let patch = worksheet_pane_patch(&before, &address.part_path, 0, &revision, edit).unwrap();
        if original == expected { assert!(patch.is_none(), "{id}"); continue; }
        let patch = patch.unwrap_or_else(|| panic!("{id} needs a patch"));
        let after = apply(&before, &address, patch.document.clone());
        let expected = xml_document_from_text(expected).unwrap();
        assert_eq!(after.xml_part(&address.part_path).unwrap().document, expected, "{id}");
        assert_eq!(pane_view_revision(&after, &address.part_path, 0).unwrap(), patch.after_revision);
        assert!(worksheet_pane_patch(&after, &address.part_path, 0, &revision, edit).is_err(), "{id}");
        assert!(patch.undo(&before, &address.part_path).is_err(), "{id}");
        assert_eq!(apply(&after, &address, patch.undo(&after, &address.part_path).unwrap()), before, "{id}");
        let (reverse, redo_revision, reverse_edit) = worksheet_pane_restore(&after, &address.part_path, 0, &patch.after_revision, &patch.restore).unwrap();
        assert_eq!(reverse, patch.undo(&after, &address.part_path).unwrap(), "{id}");
        let restored = apply(&after, &address, reverse);
        assert_eq!(restored, before, "{id}");
        assert_eq!(pane_view_revision(&restored, &address.part_path, 0).unwrap(), redo_revision);
        let redo = match reverse_edit {
            Some(redo) => worksheet_pane_restore(&restored, &address.part_path, 0, &redo_revision, &redo).unwrap().0,
            None => worksheet_pane_patch(&restored, &address.part_path, 0, &redo_revision, PaneEdit::FreezeTopRow).unwrap().unwrap().document,
        };
        assert_eq!(apply(&restored, &address, redo), after, "{id}");
    }
    let mut large = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Large".into(), cells: Vec::new() }],
        ..Default::default()
    });
    let path = xlsx_inferences::cell_address::xlsx_worksheet_part_path(&large, "Large").unwrap();
    let part = large.xml_parts.iter_mut().find(|part| part.path == path).unwrap();
    let data = format!("<worksheet xmlns=\"{}\"><sheetData>{}</sheetData></worksheet>",
        xlsx_model::vocabulary::SML_NS, "<row/>".repeat(20_000));
    part.document = xml_document_from_text(&data).unwrap();
    let revision = pane_view_revision(&large, &path, 0).unwrap();
    assert!(worksheet_pane_patch(&large, &path, 0, &revision, PaneEdit::FreezeTopRow).unwrap().is_some());

}
