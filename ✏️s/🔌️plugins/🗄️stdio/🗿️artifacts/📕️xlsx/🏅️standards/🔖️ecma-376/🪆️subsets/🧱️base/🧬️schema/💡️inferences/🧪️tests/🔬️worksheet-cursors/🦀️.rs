//! 🔬️ Public laws for byte-granted worksheet identity and revision cursors.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}, vocabulary::{attribute_value, namespace_scope, REL_TYPE_OFFICE_DOCUMENT_STRICT, R_NS, SML_NS}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{RevisionFieldCursor, RevisionHashStream, RevisionNodeHeaderCursor, RevisionTreeCursor, RevisionTreeFrame, RevisionTreeStatus};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_zip::opc::{resolve_relationship_target, OpcPackage, REL_TYPE_OFFICE_DOCUMENT};

const OFFICE_RELATIONSHIP_NAMESPACES: [&str; 2] = [R_NS, semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::R_NS_STRICT];

#[test]
fn workbook_relationship_selection_is_bounded_and_preserves_precedence() {
    assert!(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json").contains("xl/workbook.xml"));
    let mut package = OpcPackage::default();
    package.add_relationship("", "s", REL_TYPE_OFFICE_DOCUMENT_STRICT, "strict.xml");
    package.add_relationship("", "other", "urn:other", "other.xml");
    package.add_relationship("", "t", REL_TYPE_OFFICE_DOCUMENT, "xl/workbook.xml");
    package.add_relationship("other.xml", "ignored", REL_TYPE_OFFICE_DOCUMENT, "wrong.xml");
    let mut cursor = WorkbookRelationshipCursor::default();
    assert_eq!(cursor.advance(&package, 0), (0, false));
    assert_eq!(cursor.advance(&package, 1), (1, false));
    let checkpoint = cursor;
    assert_eq!(cursor.advance(&package, 1), (1, false));
    assert_eq!(cursor.advance(&package, 1), (1, true));
    assert_eq!(cursor.target(&package), Some("xl/workbook.xml"));
    assert_eq!(cursor.target(&package).map(|target| resolve_relationship_target("", target)), package.resolve_relationship("", REL_TYPE_OFFICE_DOCUMENT));
    let mut resumed = checkpoint;
    assert_eq!(resumed.advance(&package, 2), (2, true));
    assert_eq!(resumed.target(&package), cursor.target(&package));
    let mut strict_only = OpcPackage::default();
    strict_only.add_relationship("", "s", REL_TYPE_OFFICE_DOCUMENT_STRICT, "strict.xml");
    let mut cursor = WorkbookRelationshipCursor::default();
    assert_eq!(cursor.advance(&strict_only, 1), (1, false));
    assert_eq!(cursor.advance(&strict_only, 1), (0, true));
    assert_eq!(cursor.target(&strict_only), Some("strict.xml"));
}

#[test]
fn worksheet_part_lookup_preserves_first_match_and_slash_rules() {
    let snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
    let path = "///xl/worksheets/sheet1.xml";
    let mut cursor = WorksheetPartCursor::default();
    assert_eq!(cursor.advance(&snapshot, path.as_bytes(), 0), (0, false));
    for _ in 0..4 { assert!(!cursor.advance(&snapshot, path.as_bytes(), 1).1); }
    let checkpoint = cursor;
    while !cursor.advance(&snapshot, path.as_bytes(), 2).1 {}
    assert_eq!(cursor.part_index().and_then(|index| snapshot.xml_parts.get(index)), snapshot.xml_part(path));
    let mut resumed = checkpoint;
    while !resumed.advance(&snapshot, path.as_bytes(), 1).1 {}
    assert_eq!(resumed.part_index(), cursor.part_index());
    let mut missing = WorksheetPartCursor::default();
    while !missing.advance(&snapshot, b"not/a/part.xml", 3).1 {}
    assert_eq!(missing.part_index(), None);
}

#[test]
fn workbook_sheets_cursor_skips_shadowed_namespaces_and_resumes() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let root = XmlNode::Element { name: "p:workbook".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS.into() }], children: vec![
        XmlNode::Element { name: "p:sheets".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: "urn:other".into() }], children: Vec::new() },
        XmlNode::Element { name: "p:sheets".into(), attrs: Vec::new(), children: Vec::new() },
    ] };
    let mut cursor = WorkbookSheetsCursor::default();
    assert_eq!(cursor.advance(&root, 0), Ok((0, false)));
    for _ in 0..4 { assert!(!cursor.advance(&root, 1).unwrap().1); }
    let checkpoint = cursor;
    while !cursor.advance(&root, 2).unwrap().1 {}
    assert_eq!(cursor.child_index(), Some(1));
    let mut resumed = checkpoint;
    while !resumed.advance(&root, 1).unwrap().1 {}
    assert_eq!(resumed.child_index(), cursor.child_index());
}

#[test]
fn workbook_sheet_and_id_cursors_resolve_shadowed_namespaces() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let sheet = |shadow: bool| XmlNode::Element { name: "p:sheet".into(), attrs: [if shadow { vec![XmlAttr { name: "xmlns:p".into(), value: "urn:other".into() }] } else { Vec::new() }, vec![XmlAttr { name: "name".into(), value: "Grüße".into() }, XmlAttr { name: "r:id".into(), value: "rId1".into() }]].concat(), children: Vec::new() };
    let root = XmlNode::Element { name: "p:workbook".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS.into() }, XmlAttr { name: "xmlns:r".into(), value: R_NS.into() }], children: vec![XmlNode::Element { name: "p:sheets".into(), attrs: Vec::new(), children: vec![sheet(true), sheet(false)] }] };
    let XmlNode::Element { children, .. } = &root else { unreachable!() };
    let sheets = &children[0];
    let mut cursor = WorkbookSheetCursor::default();
    assert_eq!(cursor.advance(&root, sheets, "Grüße", 0), Ok((0, false)));
    for _ in 0..8 { assert!(!cursor.advance(&root, sheets, "Grüße", 1).unwrap().1); }
    let checkpoint = cursor;
    while !cursor.advance(&root, sheets, "Grüße", 1).unwrap().1 {}
    assert_eq!(cursor.child_index(), Some(1));
    let mut resumed = checkpoint;
    while !resumed.advance(&root, sheets, "Grüße", 2).unwrap().1 {}
    assert_eq!(resumed.child_index(), cursor.child_index());
    let XmlNode::Element { children, .. } = sheets else { unreachable!() };
    let selected = &children[1];
    let ancestors = [&root, sheets, selected];
    let mut id = WorksheetAttributeCursor::new(true);
    while !id.advance(&ancestors, 1).unwrap().1 {}
    let scope = namespace_scope(&namespace_scope(&namespace_scope(&[], &root), sheets), selected);
    assert_eq!(id.value(selected), attribute_value(selected, &scope, &OFFICE_RELATIONSHIP_NAMESPACES, "id").unwrap());
}

#[test]
fn stream_is_bounded_resumable_and_cancel_safe() {
    let fixture = include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json");
    for expected in ["cbf29ce484222325", "08ba5307b55eaf76", "a430d84680aabd0b"] { assert!(fixture.contains(expected)); }
    let mut stream = RevisionHashStream::default();
    assert_eq!(stream.advance(b"hello", 0), 0);
    assert_eq!(stream.revision(), "cbf29ce484222325");
    assert_eq!(stream.advance(b"hello", 2), 2);
    let partial = stream;
    assert_eq!(stream.advance(b"llo", 1), 1);
    assert_eq!(stream.advance(b"lo", 9), 2);
    assert_eq!(stream.revision(), "a430d84680aabd0b");
    let mut resumed = partial;
    assert_eq!(resumed.advance(b"llo", 3), 3);
    assert_eq!(resumed.revision(), stream.revision());
    assert_eq!(partial.revision(), "08ba5307b55eaf76");
}

#[test]
fn field_prefix_and_unicode_bytes_resume_without_copying() {
    assert!(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json").contains("74141b6312878235"));
    let value = "Grüße";
    let mut stream = RevisionHashStream::default();
    let mut field = RevisionFieldCursor::new(value.len());
    assert_eq!(field.advance(&mut stream, value, 0), Ok(0));
    assert!(!field.is_complete());
    let mut total = 0;
    while !field.is_complete() { total += field.advance(&mut stream, value, 2).unwrap(); }
    assert_eq!(total, 15);
    assert_eq!(stream.revision(), "74141b6312878235");
    assert_eq!(field.advance(&mut stream, value, 1), Ok(0));
    assert!(field.advance(&mut stream, "different", 1).is_err());
}

#[test]
fn node_header_resumes_through_attribute_fields() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    assert!(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json").contains("30a7515947d6fa3d"));
    let node = XmlNode::Element { name: "c".into(), attrs: vec![XmlAttr { name: "r".into(), value: "B2".into() }], children: Vec::new() };
    let mut stream = RevisionHashStream::default();
    let mut cursor = RevisionNodeHeaderCursor::default();
    assert_eq!(cursor.advance(&mut stream, &node, 0), Ok(0));
    let mut total = 0;
    while !cursor.is_complete() { let count = cursor.advance(&mut stream, &node, 2).unwrap(); assert!(count > 0 && count <= 2); total += count; }
    assert_eq!(total, 45);
    assert_eq!(stream.revision(), "30a7515947d6fa3d");
}

#[test]
fn tree_traversal_is_budgeted_and_resumes_a_caller_owned_checkpoint() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    assert!(include_str!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/🔣️.json").contains("4617c07794bfb5ae"));
    let root = XmlNode::Element { name: "r".into(), attrs: Vec::new(), children: vec![XmlNode::Element { name: "c".into(), attrs: vec![XmlAttr { name: "r".into(), value: "B2".into() }], children: vec![XmlNode::Text { text: "Grüße".into() }] }, XmlNode::Element { name: "x".into(), attrs: Vec::new(), children: Vec::new() }] };
    let mut cursor = RevisionTreeCursor::new(true);
    let mut stream = RevisionHashStream::default();
    let mut frames = vec![RevisionTreeFrame::default()];
    assert_eq!(cursor.advance(&mut stream, &root, &mut frames, 0), Ok((0, RevisionTreeStatus::NeedBudget(2))));
    let mut checkpoint = None;
    let mut turns = 0;
    loop {
        let (work, status) = cursor.advance(&mut stream, &root, &mut frames, 16).unwrap();
        assert!(work <= 16);
        turns += 1;
        if turns == 3 { checkpoint = Some((cursor, stream, frames.clone())); }
        match status {
            RevisionTreeStatus::Complete => break,
            RevisionTreeStatus::Progress => assert!(work > 0),
            RevisionTreeStatus::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
            RevisionTreeStatus::NeedBudget(required) => panic!("unexpected work requirement {required}"),
        }
        assert!(turns < 1000);
    }
    assert_eq!(stream.revision(), "4617c07794bfb5ae");
    let (mut resumed, mut resumed_stream, mut resumed_frames) = checkpoint.unwrap();
    loop {
        match resumed.advance(&mut resumed_stream, &root, &mut resumed_frames, 16).unwrap().1 {
            RevisionTreeStatus::Complete => break,
            RevisionTreeStatus::NeedFrames(required) => resumed_frames.resize(required, RevisionTreeFrame::default()),
            RevisionTreeStatus::Progress => {},
            RevisionTreeStatus::NeedBudget(required) => panic!("unexpected work requirement {required}"),
        }
    }
    assert_eq!(resumed_stream.revision(), stream.revision());
}

#[test]
fn owned_worksheet_address_resumes_with_small_grants() {
    let snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] }], shared_strings: vec!["Grüße".into()] });
    for sheet in ["Sheet1", "missing"] {
        let expected = xlsx_worksheet_address(&snapshot, sheet);
        let mut cursor = WorksheetAddressCursor::default();
        let (mut budget, mut copy, mut demands, mut copy_demands, mut result) = (1, 0, 0, 0, None);
        for _ in 0..100_000 {
            match cursor.advance(&snapshot, sheet, budget, copy) {
                Err(error) => { result = Some(Err(error)); break; }
                Ok((work, copied, status)) => {
                    assert!(work <= budget && copied <= copy);
                    match status {
                        WorksheetAddressStatus::Complete => { result = Some(cursor.finish(&snapshot)); break; }
                        WorksheetAddressStatus::NeedBudget(required) => budget = required,
                        WorksheetAddressStatus::NeedOutputCopy(required) => { assert_eq!((work, copied, copy), (0, 0, 0)); copy = required; copy_demands += 1; },
                        WorksheetAddressStatus::Progress => { budget = 1; copy = 0; },
                        demand => { demands += 1; cursor.reserve(demand).unwrap(); },
                    }
                }
            }
        }
        assert_eq!(result.expect("cursor must complete"), expected); assert!(demands > 0); assert_eq!(copy_demands > 0, sheet == "Sheet1");
    }
}

#[test]
fn owned_worksheet_storage_is_accounted_and_released_on_abort() {
    let snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
    let mut cursor = WorksheetAddressCursor::default();
    let mut retained = 0;
    for _ in 0..100_000 {
        let (_, _, status) = cursor.advance(&snapshot, "Sheet1", 16, 16).unwrap();
        if matches!(status, WorksheetAddressStatus::NeedOutputCapacity(_)) {
            let quote = cursor.storage_demand(status);
            assert!(quote.capacity_bytes > 0);
            let actual = cursor.reserve(status).unwrap();
            assert!(actual.capacity_bytes >= quote.capacity_bytes);
            retained += actual.capacity_bytes;
            break;
        }
        let quote = cursor.storage_demand(status);
        let actual = cursor.reserve(status).unwrap();
        assert_eq!(actual.copy_bytes, quote.copy_bytes);
        assert_eq!(actual.release_bytes, quote.release_bytes);
        retained += actual.capacity_bytes;
        retained -= actual.release_bytes;
    }
    assert!(retained > 0);
    let mut released = 0;
    while let bytes @ 1.. = cursor.next_release_bytes() {
        assert_eq!(cursor.release_storage(bytes - 1), 0);
        assert_eq!(cursor.next_release_bytes(), bytes);
        assert_eq!(cursor.release_storage(bytes), bytes);
        released += bytes;
    }
    assert_eq!(released, retained);
    assert!(cursor.advance(&snapshot, "Sheet1", 16, 16).is_err());
    assert!(cursor.finish(&snapshot).is_err());
}

#[test]
fn one_unit_pinned_worksheet_revision_resumes_shared_string_lookup() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::RevisionPollTurn;
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    use std::{future::Future, sync::{Arc, Mutex}, task::{Context, Poll, Waker}};

    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }],
        shared_strings: vec!["Grüße".into()],
    });
    let location = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    let part = snapshot.xml_part_mut(&location.part_path).unwrap();
    let XmlNode::Element { children, .. } = part.document.root.as_mut().unwrap() else { panic!("worksheet root") };
    let XmlNode::Element { attrs, children, .. } = &mut children[location.node_path[0]] else { panic!("sheetData") };
    attrs.push(XmlAttr { name: "t".into(), value: "s".into() });
    children.push(XmlNode::Element { name: "v".into(), attrs: Vec::new(), children: vec![XmlNode::Text { text: "0".into() }] });
    let expected = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    let owner = Arc::new(snapshot);

    let mut cursor = Box::new(WorksheetAddressCursor::for_snapshot(&owner));
    let cursor_address = std::ptr::from_ref(cursor.as_ref());
    let mut budget = 1;
    for _ in 0..10_000 {
        if cursor.revision_target(&owner).unwrap().is_some() { break; }
        let (_, _, status) = cursor.advance(&owner, "Sheet1", budget, usize::MAX).unwrap();
        match status {
            WorksheetAddressStatus::NeedBudget(required) => budget = required,
            WorksheetAddressStatus::Complete => panic!("revision was not intercepted"),
            demand => { cursor.reserve(demand).unwrap(); }
        }
    }
    assert!(cursor.revision_target(&owner).unwrap().is_some());
    let control = Arc::new(Mutex::new(RevisionPollTurn::default()));
    let mut future = Box::pin(cursor.into_retained_revision(Arc::clone(&owner), Arc::as_ref, control.as_ref(), |_| true));
    let mut context = Context::from_waker(Waker::noop());
    let mut returned = None;
    let (mut allocated, mut released) = (0, 0);
    for _ in 0..10_000 {
        {
            let mut turn = control.lock().unwrap();
            turn.funded = true;
            turn.copy_bytes = usize::MAX;
            turn.capacity_bytes = usize::MAX;
            turn.release_bytes = usize::MAX;
        }
        let step = future.as_mut().poll(&mut context);
        {
            let receipt = control.lock().unwrap();
            assert!(receipt.work <= 1);
            allocated += receipt.reserved;
            released += receipt.released;
        }
        if let Poll::Ready(value) = step { returned = Some(value); break; }
    }
    let (mut cursor, source, outcome) = returned.expect("revision must return the original source");
    assert_eq!(std::ptr::from_ref(cursor.as_ref()), cursor_address);
    assert!(allocated > 0);
    assert_eq!(allocated, released);
    assert!(Arc::ptr_eq(&source, &owner));
    outcome.unwrap();
    drop(future);
    assert!(cursor.revision_target(&owner).unwrap().is_none());

    for _ in 0..10_000 {
        let (_, _, status) = cursor.advance(&owner, "Sheet1", 64, usize::MAX).unwrap();
        if status == WorksheetAddressStatus::Complete { break; }
        cursor.reserve(status).unwrap();
    }
    let (address, _) = cursor.finish_authority(&owner).unwrap().into_parts(&owner).unwrap();
    assert_eq!(address, expected);
    let mut releases = 0;
    while let bytes @ 1.. = cursor.next_release_bytes() {
        assert_eq!(cursor.release_storage(bytes - 1), 0);
        assert_eq!(cursor.next_release_bytes(), bytes);
        assert_eq!(cursor.release_storage(bytes), bytes);
        releases += 1;
    }
    assert!(releases > 0);
    cursor.retire_snapshot_binding(&owner).unwrap();
    assert_eq!(Arc::weak_count(&owner), 0);
}

#[test]
fn worksheet_authority_requires_the_original_snapshot_and_unique_part() {
    use std::sync::Arc;
    let snapshot = build_minimal_xlsx(XlsxWorkbook { sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
    let owner = Arc::new(snapshot.clone());
    let other = Arc::new(snapshot.clone());
    let expected = xlsx_worksheet_address(&owner, "Sheet1").unwrap();
    let mut cursor = WorksheetAddressCursor::for_snapshot(&owner);
    assert_eq!(cursor.advance(&other, "Sheet1", 1, 0).unwrap_err(), "worksheet authority has a different snapshot");
    assert!(matches!(cursor.revision_target(&other), Err("worksheet authority has a different snapshot")));
    assert!(cursor.revision_target(&owner).unwrap().is_none());
    let drive = |cursor: &mut WorksheetAddressCursor, owner: &Arc<_>| -> Result<(), String> {
        let mut grant = 1;
        loop {
            if let Some(target) = cursor.revision_target(owner)? {
                let part = &owner.xml_parts[target.part_index()];
                assert!(std::ptr::eq(target.root(), part.document.root.as_ref().unwrap()));
                assert_eq!(part.path, expected.part_path);
                assert_eq!(target.path().as_slice(), expected.node_path);
            }
            let (work, _, status) = cursor.advance(owner, "Sheet1", grant, usize::MAX)?;
            assert!(work <= grant);
            match status {
                WorksheetAddressStatus::Complete => return Ok(()),
                WorksheetAddressStatus::NeedBudget(required) => grant = required,
                WorksheetAddressStatus::Progress => {},
                demand => { cursor.reserve(demand)?; }
            }
        }
    };
    drive(&mut cursor, &owner).unwrap();
    assert!(cursor.revision_target(&owner).unwrap().is_none());
    assert!(cursor.finish_authority(&other).is_err());
    let (address, index) = cursor.finish_authority(&owner).unwrap().into_parts(&owner).unwrap();
    assert_eq!(address, expected);
    assert_eq!(owner.xml_parts[index].path, expected.part_path);
    let mut duplicate = snapshot;
    duplicate.xml_parts.push(duplicate.xml_part(&expected.part_path).unwrap().clone());
    let duplicate = Arc::new(duplicate);
    let mut cursor = WorksheetAddressCursor::for_snapshot(&duplicate);
    assert_eq!(drive(&mut cursor, &duplicate).unwrap_err(), format!("duplicate worksheet part {}", expected.part_path));
    assert!(cursor.finish_authority(&duplicate).is_err());
}
