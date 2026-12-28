//! 🔬️ Public laws for byte-granted worksheet identity and revision cursors.

use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::*;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxCell, XlsxCellValue, XlsxSheet, XlsxWorkbook}, vocabulary::{attribute_value, namespace_scope, REL_TYPE_OFFICE_DOCUMENT_STRICT, R_NS, SML_NS}};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetQualifiedNameCursor, WorksheetNamespaceCursor};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::{RevisionAddressCursor, RevisionFieldCursor, RevisionHashStream, RevisionNodeHeaderCursor, RevisionTreeCursor, RevisionTreeFrame, RevisionTreeStatus};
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
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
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
    let selected = cursor.part_index().unwrap();
    let mut later = WorksheetPartCursor::after_index(selected).unwrap();
    assert!(!later.is_complete());
    while !later.advance(&snapshot, path.as_bytes(), 1).1 {}
    assert!(later.is_complete());
    assert_eq!(later.part_index(), None);
    let mut repeated = snapshot.clone();
    repeated.xml_parts.push(repeated.xml_parts[selected].clone());
    let mut later = WorksheetPartCursor::after_index(selected).unwrap();
    while !later.advance(&repeated, path.as_bytes(), 1).1 {}
    assert!(later.is_complete());
    assert_eq!(later.part_index(), Some(repeated.xml_parts.len() - 1));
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
    assert_eq!(cursor.index(), 1);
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
    assert_eq!(cursor.index(), 1);
    let mut resumed = checkpoint;
    while !resumed.advance(&root, sheets, "Grüße", 2).unwrap().1 {}
    assert_eq!(resumed.child_index(), cursor.child_index());
    let XmlNode::Element { children, .. } = sheets else { unreachable!() };
    let selected = &children[1];
    let ancestors = [&root, sheets, selected];
    let mut id = WorksheetAttributeCursor::new(true);
    while !id.advance(&ancestors, 1).unwrap().1 {}
    assert_eq!(id.index(), 1);
    assert_eq!(cursor.attribute_index(), 0);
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
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] }], shared_strings: vec!["Grüße".into()] });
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
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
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

    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false,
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
    let control = Mutex::new(RevisionPollTurn::default());
    let mut context = Context::from_waker(Waker::noop());
    for (completed, addressing_worksheet) in [(0, true), (1, false)] {
        assert_eq!(cursor.retained_revision_count(), completed);
        for _ in 0..10_000 {
            let (work, copied, status) = cursor.discover(&owner, "Sheet1", usize::MAX).unwrap();
            assert!(work <= 1);
            let WorksheetDiscoveryStatus::Address(status) = status else {
                assert_eq!((work, copied), (0, 0));
                break;
            };
            match status {
                WorksheetAddressStatus::NeedBudget(required) => assert!(required <= 1),
                WorksheetAddressStatus::Complete => panic!("revision was not intercepted"),
                demand => { cursor.reserve(demand).unwrap(); }
            }
        }
        assert!(cursor.retained_revision_pending(&owner).unwrap());
        assert_eq!(cursor.revision_target(&owner).unwrap().is_some(), addressing_worksheet);
        let mut future = Box::pin(cursor.into_retained_revision(Arc::clone(&owner), Arc::as_ref, &control, |_| true));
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
        let (returned_cursor, source, outcome) = returned.expect("revision must return the original source");
        assert_eq!(std::ptr::from_ref(returned_cursor.as_ref()), cursor_address);
        assert!(allocated > 0);
        assert_eq!(allocated, released);
        assert!(Arc::ptr_eq(&source, &owner));
        outcome.unwrap();
        drop(future);
        cursor = returned_cursor;
        assert_eq!(cursor.retained_revision_count(), completed + 1);
        assert!(!cursor.retained_revision_pending(&owner).unwrap());
    }
    for _ in 0..10_000 {
        let (work, _, status) = cursor.discover(&owner, "Sheet1", usize::MAX).unwrap();
        assert!(work <= 1);
        let WorksheetDiscoveryStatus::Address(status) = status else { panic!("both revisions were delivered") };
        if status == WorksheetAddressStatus::Complete { break; }
        cursor.reserve(status).unwrap();
    }
    assert_eq!(cursor.retained_revision_count(), 2);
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
    let snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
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

#[test]
fn worksheet_revision_keeps_the_canonical_fnv_stream() {
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("Grüße".into()) }] }], shared_strings: Vec::new() };
    let snapshot = build_minimal_xlsx(workbook);
    let address = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    let root = snapshot.xml_part(&address.part_path).unwrap().document.root.as_ref().unwrap();
    let mut hash = 0xcbf29ce484222325u64;
    let old = |hash: &mut u64, bytes: &[u8]| { for byte in bytes { *hash ^= u64::from(*byte); *hash = hash.wrapping_mul(0x100000001b3); } };
    fn legacy(hash: &mut u64, node: &XmlNode, deep: bool, old: &impl Fn(&mut u64, &[u8])) {
        let field = |hash: &mut u64, text: &str| { old(hash, &(text.len() as u64).to_le_bytes()); old(hash, text.as_bytes()); };
        match node {
            XmlNode::Element { name, attrs, children } => { old(hash, &[0]); field(hash, name); old(hash, &(attrs.len() as u64).to_le_bytes()); for attr in attrs { field(hash, &attr.name); field(hash, &attr.value); } old(hash, &(children.len() as u64).to_le_bytes()); if deep { for child in children { legacy(hash, child, true, old); } } }
            XmlNode::Text { text } | XmlNode::CData { text } | XmlNode::Comment { text } => field(hash, text),
            XmlNode::ProcessingInstruction { target, data } => { field(hash, target); field(hash, data); }
        }
    }
    let mut node = root;
    for &index in &address.node_path {
        let XmlNode::Element { children, .. } = node else { panic!("expected element") };
        legacy(&mut hash, node, false, &old);
        old(&mut hash, &(index as u64).to_le_bytes());
        for child in children { legacy(&mut hash, child, false, &old); }
        node = &children[index];
    }
    legacy(&mut hash, node, true, &old);
    assert_eq!(address.revision, format!("{hash:016x}"));
    let mut cursor = RevisionAddressCursor::default();
    let mut stream = RevisionHashStream::default();
    let mut frames = vec![RevisionTreeFrame::default()];
    let mut budget = 1;
    let mut turns = 0;
    loop {
        let (work, status) = cursor.advance(&mut stream, root, &address.node_path, &mut frames, budget).unwrap();
        assert!(work <= budget);
        turns += 1;
        match status {
            RevisionTreeStatus::Complete => break,
            RevisionTreeStatus::Progress => {},
            RevisionTreeStatus::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
            RevisionTreeStatus::NeedBudget(required) => budget = required,
        }
        assert!(turns < 10000);
    }
    assert_eq!(stream.revision(), address.revision);
}

#[test]
fn worksheet_relationship_owner_and_id_resume_by_byte() {
    let mut package = OpcPackage::default();
    package.add_relationship("", "root", REL_TYPE_OFFICE_DOCUMENT, "xl/workbook.xml");
    package.add_relationship("xl/workbook.xml", "rId2", "urn:sheet", "worksheets/sheet2.xml");
    package.add_relationship("xl/workbook.xml", "rId1", "urn:sheet", "worksheets/sheet1.xml");
    package.add_relationship("xl/workbook.xml", "s1", "urn:one/sharedStrings", "first.xml");
    package.add_relationship("xl/workbook.xml", "s2", "urn:two/sharedStrings", "second.xml");
    let mut cursor = WorksheetRelationshipCursor::default();
    assert_eq!(cursor.advance(&package, b"xl/workbook.xml", "rId1", 0), (0, false));
    for _ in 0..4 { assert!(!cursor.advance(&package, b"xl/workbook.xml", "rId1", 1).1); }
    let checkpoint = cursor;
    while !cursor.advance(&package, b"xl/workbook.xml", "rId1", 2).1 {}
    assert_eq!(cursor.target(&package), Some("worksheets/sheet1.xml"));
    let mut resumed = checkpoint;
    while !resumed.advance(&package, b"xl/workbook.xml", "rId1", 1).1 {}
    assert_eq!(resumed.target(&package), cursor.target(&package));
    let mut absent = WorksheetRelationshipCursor::default();
    while !absent.advance(&package, b"xl/workbook.xml", "missing", 3).1 {}
    assert_eq!(absent.target(&package), None);
}



fn fixture_node_mut_at_path<'a>(mut node: &'a mut XmlNode, path: &[usize]) -> Option<&'a mut XmlNode> {
    for &index in path { node = match node { XmlNode::Element { children, .. } => children.get_mut(index)?, _ => return None }; }
    Some(node)
}

#[test]
fn worksheet_data_cursor_uses_the_root_namespace() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let root = XmlNode::Element { name: "p:worksheet".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS.into() }], children: vec![
        XmlNode::Element { name: "p:sheetData".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS_STRICT.into() }], children: Vec::new() },
        XmlNode::Element { name: "p:sheetData".into(), attrs: Vec::new(), children: Vec::new() },
    ] };
    let mut cursor = WorksheetDataCursor::default();
    while !cursor.advance(&root, SML_NS, 1).unwrap().1 {}
    assert_eq!(cursor.child_index(), Some(1));
    assert!(validate_cell_edit_worksheet_location(&root, &[1]).is_ok());
}

#[test]
fn worksheet_root_lookup_matches_named_cell_address() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let sheet = XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::SharedString(0) }] };
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![sheet], shared_strings: vec!["retained".into()] });
    let address = xlsx_cell_address(&snapshot, "Sheet1", 1, 0).unwrap();
    let root = snapshot.xml_part(&address.part_path).unwrap().document.root.as_ref().unwrap();
    assert!(std::ptr::eq(xlsx_worksheet_root_for_cell(&snapshot, "Sheet1", 1, 0).unwrap(), root));
    let root = snapshot.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap();
    let XmlNode::Element { attrs, .. } = fixture_node_mut_at_path(root, &address.node_path).unwrap() else { unreachable!() };
    attrs.insert(0, XmlAttr { name: "bad:t".into(), value: "s".into() });
    for (sheet, row, column) in [("Sheet1", 1, 0), ("Sheet1", 1, 1), ("sheet1", 1, 0), ("Sheet1", 0, 0)] {
        assert_eq!(xlsx_worksheet_root_for_cell(&snapshot, sheet, row, column).unwrap_err(), xlsx_cell_address(&snapshot, sheet, row, column).unwrap_err());
    }
}


#[test]
fn worksheet_namespace_and_qualified_name_resume_with_shadowing() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    let root = XmlNode::Element { name: "p:workbook".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS.into() }], children: Vec::new() };
    let child = XmlNode::Element { name: "p:sheet".into(), attrs: vec![XmlAttr { name: "xmlns:p".into(), value: SML_NS_STRICT.into() }], children: Vec::new() };
    let ancestors = [&root, &child];
    let mut name = WorksheetQualifiedNameCursor::default();
    assert_eq!(name.advance("p:sheet", 0), (0, false));
    while !name.advance("p:sheet", 1).1 {}
    assert_eq!(name.parts("p:sheet"), Some(("p", "sheet")));
    let mut namespace = WorksheetNamespaceCursor::default();
    assert_eq!(namespace.advance(&ancestors, "p", 0), (0, false));
    let checkpoint = namespace;
    while !namespace.advance(&ancestors, "p", 1).1 {}
    let expected = namespace_scope(&namespace_scope(&[], &root), &child);
    assert_eq!(namespace.namespace(&ancestors), expected.iter().find(|(prefix, _)| prefix == "p").map(|(_, uri)| uri.as_str()));
    let mut resumed = checkpoint;
    while !resumed.advance(&ancestors, "p", 1).1 {}
    assert_eq!(resumed.namespace(&ancestors), namespace.namespace(&ancestors));
}


#[test]
fn worksheet_identity_resumes_across_its_storage_and_revision_frontiers() {
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString("Grüße".into()) }] }], shared_strings: Vec::new() };
    let snapshot = build_minimal_xlsx(workbook);
    let address = xlsx_worksheet_address(&snapshot, "Sheet1").unwrap();
    use worksheet_identity::{WorksheetIdentityCursor, WorksheetIdentityPaths, WorksheetIdentityStatus};
    let mut identity = WorksheetIdentityCursor::default();
    let (mut workbook_path, mut worksheet_path, mut shared_path) = (Vec::new(), Vec::new(), Vec::new());
    let mut path_buffers = 0;
    let mut frames = vec![RevisionTreeFrame::default()];
    let mut budget = 1;
    let mut turns = 0;
    assert_eq!(identity.advance(&snapshot, "Sheet1", WorksheetIdentityPaths { workbook: &mut workbook_path, worksheet: &mut worksheet_path, shared_strings: &mut shared_path }, &mut frames, 0), Ok((0, WorksheetIdentityStatus::NeedBudget(1))));
    loop {
        let (work, status) = identity.advance(&snapshot, "Sheet1", WorksheetIdentityPaths { workbook: &mut workbook_path, worksheet: &mut worksheet_path, shared_strings: &mut shared_path }, &mut frames, budget).unwrap();
        assert!(work <= budget);
        if turns == 0 { assert_eq!((work, status), (1, WorksheetIdentityStatus::Progress)); }
        turns += 1;
        match status {
            WorksheetIdentityStatus::Complete => break,
            WorksheetIdentityStatus::Progress => {},
            WorksheetIdentityStatus::NeedBudget(required) => budget = required,
            WorksheetIdentityStatus::NeedFrames(required) => frames.resize(required, RevisionTreeFrame::default()),
            WorksheetIdentityStatus::NeedWorkbookBytes(required) => { workbook_path.resize(required, 0); path_buffers += 1; }
            WorksheetIdentityStatus::NeedWorksheetBytes(required) => { worksheet_path.resize(required, 0); path_buffers += 1; }
            WorksheetIdentityStatus::NeedSharedStringBytes(_) => panic!("ordinary sheetData has no shared string"),
        }
        assert!(turns < 10000);
    }
    assert_eq!(path_buffers, 2);
    assert_eq!(identity.worksheet_path(&worksheet_path), Some(address.part_path.as_bytes()));
    assert_eq!(identity.sheet_data_index(), address.node_path.first().copied());
    assert_eq!(identity.worksheet_namespace(&snapshot), Some(address.namespace_uri.as_str()));
    assert_eq!(identity.revision().unwrap().revision(), address.revision);
}

#[test]
fn merge_vacancy_preserves_namespaces_and_checks_late_malformed_ranges() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus};
    fn element(name: &str, attrs: &[(&str, &str)], children: Vec<XmlNode>) -> XmlNode {
        XmlNode::Element { name: name.into(), attrs: attrs.iter().map(|(name, value)| XmlAttr { name: (*name).into(), value: (*value).into() }).collect(), children }
    }
    fn scan(root: &XmlNode, target: (u32, u32, u32, u32)) -> Result<bool, &'static str> {
        let mut cursor = ArrayCreationVacancyCursor::new(target);
        assert_eq!(cursor.advance(root, 0).unwrap().0, 0);
        for _ in 0..10000 {
            match cursor.advance(root, 1) {
                Ok((work, ArrayGroupStatus::Complete)) => { assert!(work <= 1); return Ok(false); }
                Ok((work, ArrayGroupStatus::NeedStorage(_))) => { assert!(work <= 1); panic!("no array storage expected"); }
                Ok((work, _)) => assert!(work <= 1),
                Err("array rectangle overlaps merged cells") => return Ok(true),
                Err(error) => return Err(error),
            }
        }
        panic!("merge scan did not finish")
    }
    let merge = |reference| element("p:mergeCell", &[("ref", reference)], vec![]);
    let root = element("p:worksheet", &[("xmlns:p", SML_NS)], vec![
        element("p:sheetData", &[], vec![]),
        element("p:mergeCells", &[], vec![merge("B2:C3")]),
        element("p:mergeCells", &[("xmlns:p", "urn:other")], vec![merge("bad")]),
        element("p:mergeCells", &[], vec![merge("G7:H8")]),
    ]);
    for (target, expected) in [((1, 0, 2, 1), true), ((3, 2, 4, 3), true), ((4, 3, 6, 5), false), ((8, 7, 8, 7), true)] {
        assert_eq!(scan(&root, target), Ok(expected));
    }
    let malformed = element("p:worksheet", &[("xmlns:p", SML_NS)], vec![element("p:mergeCells", &[], vec![merge("B2:C3"), merge("bad")])]);
    assert_eq!(scan(&malformed, (2, 1, 2, 1)).unwrap_err(), "invalid merged cell range");
    let unbound = element("worksheet", &[("xmlns", SML_NS)], vec![element("missing:other", &[], vec![])]);
    assert_eq!(scan(&unbound, (1, 0, 1, 0)).unwrap_err(), "unbound XML namespace prefix in merge element");
}

#[test]
fn vacancy_retirement_preserves_real_diagnostic_and_requires_full_storage_grants() {
    use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus, OverlapStorage};
    let attr=|name:&str,value:&str| XmlAttr{name:name.into(),value:value.into()};
    let element=|name:&str,attrs:Vec<XmlAttr>,children:Vec<XmlNode>| XmlNode::Element{name:name.into(),attrs,children};
    let formula=element("f",vec![attr("t","array"),attr("ref","invalid")],vec![]);
    let cell=element("c",vec![attr("r","A1")],vec![formula]);
    let row=element("row",vec![attr("r","1")],vec![cell]);
    let root=element("worksheet",vec![attr("xmlns",SML_NS)],vec![element("sheetData",vec![],vec![row])]);
    let mut cursor=ArrayCreationVacancyCursor::new((1,0,1,0));
    cursor.reserve(OverlapStorage::Nodes(2)).unwrap();cursor.reserve(OverlapStorage::Expires(2)).unwrap();
    let mut refused=false;for _ in 0..10000 { match cursor.advance_membership(&root,1) { Err(_)=>{refused=true;break},Ok((_,ArrayGroupStatus::NeedStorage(d)))=>{cursor.reserve(d).unwrap();},_=>{} } }assert!(refused);
    cursor.begin_retirement();assert!(!cursor.retirement_ready());assert!(cursor.reserve(OverlapStorage::Nodes(4)).is_err());
    let bytes=cursor.next_release_bytes();assert!(bytes>0);assert_eq!(cursor.release_storage(bytes-1),0);assert_eq!(cursor.next_release_bytes(),bytes);
    assert!(cursor.take_retirement_diagnostic().is_some());assert!(!cursor.retirement_ready());
    while cursor.next_release_bytes()>0 {let bytes=cursor.next_release_bytes();assert_eq!(cursor.release_storage(bytes),bytes)}
    assert!(cursor.retirement_ready());assert!(cursor.take_retirement_diagnostic().is_none());
}
