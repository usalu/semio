//! 🧪️ Array creation, retained vacancy, sparse diff and exact worksheet undo laws.

extern crate semio_os_kernel as protocol;
use protocol::ColdMutation;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::*;

#[path = "../🧰️helpers/🦀️.rs"]
mod helpers;
use helpers::{formula_cells, set_cell_at};

#[semio_framework_async_macros::async_test]
async fn retained_formula_validation_charges_whitespace_before_vacancy() {
    use cell_address::array_groups::ArrayGroupStatus;
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    let base = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/vacant.xlsx")).unwrap();
    let payload = create_array_formula::CreateArrayFormula { dynamic: false, worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 2, last_col: 1, formula: String::new() };
    for (formula, valid) in [("", false), ("  ", false), ("\t\n", false), ("\u{2003}\u{a0}", false), ("\u{2003}x ", true), ("\t=1", true), ("\u{200b}", true)] {
        let payload = create_array_formula::CreateArrayFormula { formula: formula.into(), ..payload.clone() };
        let cold = recalculation::xlsx_apply_array_creation(&base, &payload);
        let mut preview = recalculation::ArrayCreationPreview::new(std::sync::Arc::new(base.clone()), payload.clone()).unwrap();
        let mut refused = false;
        loop {
            match preview.advance(1) {
                Err(error) => { assert_eq!(error, "invalid array formula or rectangle"); refused = true; break; }
                Ok((work, ArrayGroupStatus::NeedBudget(required))) => { assert!(work <= 1); assert!(required <= 2); break; }
                Ok((work, _)) => assert!(work <= 1),
            }
        }
        assert_eq!(refused, !valid);
        assert_eq!(cold.is_ok(), valid);
        if refused { assert!(preview.prepared_diff().is_err()); }
    }
    let occupied = create_array_formula::CreateArrayFormula { first_col: 0, last_col: 0, formula: "  ".into(), ..payload.clone() };
    let mut preview = recalculation::ArrayCreationPreview::new(std::sync::Arc::new(base.clone()), occupied).unwrap();
    assert_eq!(preview.advance(1).unwrap(), (1, ArrayGroupStatus::Progress));
    assert_eq!(preview.advance(1).unwrap_err(), "invalid array formula or rectangle");
    let invalid = create_array_formula::CreateArrayFormula { first_row: 0, ..payload.clone() };
    assert!(recalculation::ArrayCreationPreview::new(std::sync::Arc::new(base.clone()), invalid).is_err());
    let formula = "\u{2003}".repeat(4096) + "1";
    let payload = create_array_formula::CreateArrayFormula { formula, ..payload };
    let mut preview = recalculation::ArrayCreationPreview::new(std::sync::Arc::new(base), payload).unwrap();
    for _ in 0..4096 { assert_eq!(preview.advance(1).unwrap(), (1, ArrayGroupStatus::Progress)); }
    assert_eq!(preview.next_release_bytes(), 0);
    assert!(preview.prepared_diff().is_err());
}

#[semio_framework_async_macros::async_test]
async fn retained_vacancy_records_cell_and_absent_row_slots() {
    use cell_address::array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::WorksheetAxis;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    for namespace in ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"] {
        for (rows, expected_row, expected_slot) in [
            ("<row r=\"2\"><c r=\"A2\"/><x:item xmlns:x=\"urn:foreign\"/><c r=\"C2\"/></row>", Some(0), (2, Some(0))),
            ("<row r=\"2\"><c/><c r=\"C2\"/></row>", Some(0), (1, Some(0))),
            ("<row r=\"1\"/><row r=\"3\"/>", None, (1, Some(1))),
        ] {
            let xml = format!("<worksheet xmlns=\"{namespace}\"><sheetData>{rows}</sheetData></worksheet>");
            let root = xml_document_from_text(&xml).unwrap().root.unwrap();
            let mut cursor = ArrayCreationVacancyCursor::new((2, 1, 2, 1));
            assert!(cursor.insertion_placement().is_err());
            loop {
                let (work, status) = cursor.advance(&root, 1).unwrap();
                assert!(work <= 1 && !matches!(status, ArrayGroupStatus::NeedBudget(_)));
                match status {
                    ArrayGroupStatus::Complete => break,
                    ArrayGroupStatus::NeedStorage(demand) => { cursor.reserve(demand).unwrap(); }
                    _ => {}
                }
            }
            let (row, slot) = cursor.insertion_placement().unwrap();
            assert_eq!(row, expected_row);
            let (axis, coordinate) = if row.is_some() { (WorksheetAxis::Columns(2), 1) } else { (WorksheetAxis::Rows, 2) };
            assert_eq!(slot.resolve(axis, coordinate).unwrap(), expected_slot);
        }
        let xml = format!("<worksheet xmlns=\"{namespace}\"><sheetData><row r=\"2\"><c r=\"B2\"/></row></sheetData></worksheet>");
        let root = xml_document_from_text(&xml).unwrap().root.unwrap();
        let mut cursor = ArrayCreationVacancyCursor::new((2, 1, 2, 1));
        loop {
            match cursor.advance(&root, 4) {
                Err(error) => { assert_eq!(error, "array rectangle contains an occupied cell"); break; }
                Ok((_, ArrayGroupStatus::NeedStorage(demand))) => { cursor.reserve(demand).unwrap(); }
                Ok((_, ArrayGroupStatus::Complete)) => panic!("occupied array anchor was accepted"),
                _ => {}
            }
        }
        assert!(cursor.insertion_placement().is_err());
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_vacancy_selects_first_matching_empty_row() {
    use cell_address::array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    for namespace in ["http://schemas.openxmlformats.org/spreadsheetml/2006/main", "http://purl.oclc.org/ooxml/spreadsheetml/main"] {
        for (rows, expected) in [("<row r=\"1\"/><row/>", Some(1)), ("<row r=\"5\"/><row r=\"2\"/><row r=\"2\"/>", Some(1)), ("<row r=\"1\"/><row r=\"3\"/>", None)] {
            let xml = format!("<worksheet xmlns=\"{namespace}\"><sheetData>{rows}</sheetData></worksheet>");
            let root = xml_document_from_text(&xml).unwrap().root.unwrap();
            let mut cursor = ArrayCreationVacancyCursor::new((2, 1, 2, 1));
            assert!(cursor.matching_row_index().is_err());
            loop {
                let (work, status) = cursor.advance(&root, 4).unwrap();
                assert!(work <= 4);
                match status {
                    ArrayGroupStatus::Complete => break,
                    ArrayGroupStatus::NeedStorage(demand) => { cursor.reserve(demand).unwrap(); }
                    _ => {}
                }
            }
            assert_eq!(cursor.matching_row_index().unwrap(), expected);
        }
        let xml = format!("<worksheet xmlns=\"{namespace}\"><sheetData><row r=\"2\"/><row r=\"bad\"/></sheetData></worksheet>");
        let root = xml_document_from_text(&xml).unwrap().root.unwrap();
        let mut cursor = ArrayCreationVacancyCursor::new((2, 1, 2, 1));
        loop {
            match cursor.advance(&root, 4) {
                Err(error) => { assert_eq!(error, "invalid SpreadsheetML row reference"); break; }
                Ok((_, ArrayGroupStatus::NeedStorage(demand))) => { cursor.reserve(demand).unwrap(); }
                Ok((_, ArrayGroupStatus::Complete)) => panic!("malformed row was accepted"),
                _ => {}
            }
        }
        assert!(cursor.matching_row_index().is_err());
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_row_selection_matches_cold_creation() {
    use cell_address::array_groups::ArrayGroupStatus;
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::stamp_workbook_namespaces;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let bytes = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/vacant.xlsx");
    for (strict, namespace) in [(false, "http://schemas.openxmlformats.org/spreadsheetml/2006/main"), (true, "http://purl.oclc.org/ooxml/spreadsheetml/main")] {
        for rows in ["<row r=\"2\"/>", "<row r=\"1\"/><row/>", "<row r=\"5\"/><row r=\"2\"/><row r=\"2\"/>", "<row r=\"1\"/><row r=\"3\"/>", "<row r=\"2\"><c r=\"A2\"/><c r=\"C2\"/></row>", "<row r=\"2\"><c/><c r=\"C2\"/></row>", "<row r=\"2\"><c r=\"C2\"/><c r=\"A2\"/></row>"] {
            let mut base = stamp_workbook_namespaces(decode_xlsx(bytes).unwrap(), strict);
            let address = cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap();
            let XmlNode::Element { children, .. } = base.xml_part_mut(&address.part_path).unwrap().document.root.as_mut().unwrap() else { unreachable!() };
            let XmlNode::Element { children: target, .. } = &mut children[address.node_path[0]] else { unreachable!() };
            let xml = format!("<sheetData xmlns=\"{namespace}\">{rows}</sheetData>");
            let XmlNode::Element { children: replacement, .. } = xml_document_from_text(&xml).unwrap().root.unwrap() else { unreachable!() };
            *target = replacement;
            let payload = create_array_formula::CreateArrayFormula { dynamic: false, worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 2, last_col: 1, formula: "1+1".into() };
            let expected = recalculation::xlsx_apply_array_creation(&base, &payload).unwrap();
            if rows == "<row r=\"2\"/>" {
                let inverse = ColdMutation::inverse(&XlsxMutation::CreateArrayFormula(payload.clone()), &base).unwrap();
                let Some(XlsxMutation::SetArrayAnchor(anchor)) = inverse.last() else { panic!("expected sparse inverse") };
                assert_eq!(anchor.row_index, Some(0));
                assert_eq!(anchor.child_index, 0);
                assert_eq!(anchor.result_revision, payload.worksheet.revision);
                let mut forged = anchor.clone();
                forged.row_index = None;
                assert!(matches!(ColdMutation::diff(&XlsxMutation::SetArrayAnchor(forged), &expected).admit(), protocol::MutationAdmission::Refused(_)));
            }
            let shared = std::sync::Arc::new(base);
            let mut preview = recalculation::ArrayCreationPreview::new(std::sync::Arc::clone(&shared), payload.clone()).unwrap();
            assert!(preview.anchor_placement().is_err());
            assert!(preview.revision_target(&shared).is_err());
            loop {
                let (work, status) = preview.advance(4).unwrap();
                assert!(work <= 4);
                match status {
                    ArrayGroupStatus::Complete => break,
                    ArrayGroupStatus::NeedStorage(demand) => { preview.reserve(demand).unwrap(); }
                    _ => {}
                }
            }
            while let size @ 1.. = preview.next_release_bytes() { assert_eq!(preview.release_storage(size), size); }
            let post = expected.xml_part(&payload.worksheet.part_path).unwrap().document.root.as_ref().unwrap();
            let groups = cell_address::array_groups::array_formula_groups(post).unwrap();
            let [sheet_data, row, cell] = groups[0].anchor_path.as_slice() else { panic!("expected canonical anchor path") };
            let site = preview.anchor_placement().unwrap();
            assert_eq!(site.worksheet.node_path, [*sheet_data]);
            assert_eq!(site.worksheet.namespace_uri, namespace);
            let (part, path, insertion) = preview.revision_target(&shared).unwrap();
            assert_eq!(path, [*sheet_data]);
            assert_eq!(shared.xml_parts[part].path, payload.worksheet.part_path);
            assert!(preview.revision_target(&(*shared).clone()).is_err());
            use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::revision::WorksheetChildInsertion;
            match (site.row_index, insertion) {
                (Some(expected_row), WorksheetChildInsertion::Cell { sheet_data: s, row, cell }) => assert_eq!((s,row,cell),(*sheet_data,expected_row,site.child_index)),
                (None, WorksheetChildInsertion::Row { sheet_data: s, row }) => assert_eq!((s,row),(*sheet_data,site.child_index)),
                _ => panic!("insertion target changed kind"),
            }
            match site.row_index {
                Some(index) => assert_eq!((site.parent_name, index, site.child_index), ("row", *row, *cell)),
                None => assert_eq!((site.parent_name, site.child_index, *cell), ("sheetData", *row, 0)),
            }
            assert_eq!(preview.finish().unwrap(), (payload, expected));
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn retained_vacancy_preserves_canonical_sheet_data_proof() {
    use cell_address::array_groups::{ArrayCreationVacancyCursor, ArrayGroupStatus};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    for (xml, expected) in [
        ("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><other/><sheetData/></worksheet>", Ok(1)),
        ("<s:worksheet xmlns:s=\"http://purl.oclc.org/ooxml/spreadsheetml/main\"><s:other/><s:sheetData/></s:worksheet>", Ok(1)),
        ("<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><other/></worksheet>", Err("worksheet has no SpreadsheetML sheetData element")),
        ("<worksheet xmlns=\"urn:foreign\"><sheetData/></worksheet>", Err("worksheet root is not a SpreadsheetML worksheet element")),
    ] {
        let root = xml_document_from_text(xml).unwrap().root.unwrap();
        let mut cursor = ArrayCreationVacancyCursor::new((1, 0, 1, 0));
        assert!(cursor.sheet_data_index(&root).is_err());
        loop {
            match cursor.advance(&root, 4).unwrap().1 {
                ArrayGroupStatus::Complete => break,
                ArrayGroupStatus::NeedStorage(demand) => { cursor.reserve(demand).unwrap(); }
                _ => {}
            }
        }
        assert_eq!(cursor.sheet_data_index(&root), expected);
    }
}

#[semio_framework_async_macros::async_test]
async fn array_creation_matches_independent_group_and_undoes() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::stamp_workbook_namespaces;
    use cell_address::array_groups::array_formula_groups;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let vacant = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/vacant.xlsx");
    let expected = decode_xlsx(include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/created.xlsx")).unwrap();
    let groups = |snapshot: &XlsxSnapshot| { let address = cell_address::xlsx_worksheet_address(snapshot, "Sheet1").unwrap(); array_formula_groups(snapshot.xml_part(&address.part_path).unwrap().document.root.as_ref().unwrap()).unwrap() };
    for strict in [false, true] {
        let mut base = stamp_workbook_namespaces(decode_xlsx(vacant).unwrap(), strict);
        let xml = base.part_text("xl/workbook.xml").unwrap().replace("fullCalcOnLoad=\"1\"", "fullCalcOnLoad=\"0\"");
        base.xml_parts.iter_mut().find(|part| part.path == "xl/workbook.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
        let payload = create_array_formula::CreateArrayFormula { dynamic: false, worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, formula: "A2:A4*3".into() };
        let operation = XlsxMutation::CreateArrayFormula(payload.clone());
        let inverse = ::semio_os_kernel::ColdMutation::inverse(&operation, &base).unwrap();
        let mut after = base.clone();
        assert!(apply_xlsx_mutation(&mut after, &operation).messages().is_empty());
        let preview = recalculation::xlsx_apply_array_creation(&base, &payload).unwrap();
        assert_eq!(preview, after);
        let mut owned_paste = base.clone();
        recalculation::xlsx_apply_array_creation_into(&mut owned_paste, &payload).unwrap();
        assert_eq!(owned_paste, preview);
        assert!(recalculation::xlsx_apply_array_creation_into(&mut owned_paste, &payload).is_err());
        assert_eq!(owned_paste, preview);
        use {cell_address::array_groups::ArrayGroupStatus, recalculation::ArrayCreationPreview};
        let owned = std::sync::Arc::new(base.clone());
        let mut retiring = ArrayCreationPreview::new(owned.clone(), payload.clone()).unwrap();
        retiring.begin_retirement();
        assert!(retiring.advance(16).is_err());
        assert!(retiring.prepared_diff().is_err());
        let (returned_owner, returned_creation) = retiring.into_retirement_parts().ok().unwrap();
        assert!(std::sync::Arc::ptr_eq(&owned, &returned_owner));
        assert_eq!(returned_creation.as_ref(), Some(&payload));
        let mut unfinished = ArrayCreationPreview::new(owned.clone(), payload.clone()).unwrap();
        assert_eq!(unfinished.finish().unwrap_err(), "array creation vacancy is incomplete");
        let mut retained = ArrayCreationPreview::new(owned.clone(), payload.clone()).unwrap();
        let mut grant = 1;
        let mut complete = false;
        for _ in 0..100_000 {
            let (work, status) = retained.advance(grant).unwrap();
            assert!(work <= grant);
            match status {
                ArrayGroupStatus::Complete => { complete = true; break; },
                ArrayGroupStatus::NeedBudget(required) => grant = required,
                ArrayGroupStatus::NeedStorage(demand) => { retained.reserve(demand).unwrap(); }
                ArrayGroupStatus::Progress => {}
            }
        }
        assert!(complete);
        while let bytes @ 1.. = retained.next_release_bytes() { assert_eq!(retained.release_storage(bytes), bytes); }
        let (retained_payload, retained_preview) = retained.finish().unwrap();
        assert_eq!(retained_payload, payload);
        assert_eq!(retained_preview, preview);
        let stale = ArrayCreationPreview::new(std::sync::Arc::new(after.clone()), payload.clone());
        assert_eq!(stale.err().as_deref(), Some("XLSX worksheet address is stale"));
        let mut occupied = ArrayCreationPreview::new(owned, create_array_formula::CreateArrayFormula { first_col: 0, last_col: 0, ..payload.clone() }).unwrap();
        let mut refused = None;
        for _ in 0..100_000 {
            match occupied.advance(usize::MAX) {
                Ok((_, ArrayGroupStatus::NeedStorage(demand))) => { occupied.reserve(demand).unwrap(); }
                Err(error) => { refused = Some(error); break; }
                _ => {}
            }
        }
        assert_eq!(refused.as_deref(), Some("array rectangle contains an occupied cell"));
        assert_eq!(occupied.advance(usize::MAX).unwrap_err(), "array creation preview was refused");
        assert!(occupied.finish().is_err());
        let adjacent = create_array_formula::CreateArrayFormula {
            worksheet: cell_address::xlsx_worksheet_address(&after, "Sheet1").unwrap(), first_col: 2, last_col: 2, ..payload.clone()
        };
        let expected_adjacent = recalculation::xlsx_apply_array_creation(&after, &adjacent).unwrap();
        let owner = std::sync::Arc::new(after.clone());
        let mut address_cursor = cell_address::WorksheetAddressCursor::for_snapshot(&owner);
        let mut complete = false;
        for _ in 0..100_000 {
            use cell_address::WorksheetAddressStatus as S;
            match address_cursor.advance(&owner, "Sheet1", 16, 16).unwrap().2 {
                S::Complete => { complete = true; break; }
                S::NeedBudget(required) => assert!(required <= 16),
                demand => { address_cursor.reserve(demand).unwrap(); }
            }
        }
        assert!(complete);
        let verified = address_cursor.finish_authority(&owner).unwrap();
        let mut verified = Some(verified);
        let mut formula = Some(adjacent.formula.clone());
        let backing = formula.as_ref().unwrap().as_ptr();
        let equal_but_foreign = std::sync::Arc::new(after.clone());
        assert!(ArrayCreationPreview::take_from_worksheet(&equal_but_foreign, &mut verified, (2, 2, 4, 2), &mut formula).is_err());
        assert!(verified.is_some());
        assert_eq!(formula.as_ref().unwrap().as_ptr(), backing);
        assert!(ArrayCreationPreview::take_from_worksheet(&owner, &mut verified, (0, 2, 4, 2), &mut formula).is_err());
        assert!(verified.is_some());
        assert_eq!(formula.as_ref().unwrap().as_ptr(), backing);
        let mut adjacent_preview = ArrayCreationPreview::take_from_worksheet(&owner, &mut verified, (2, 2, 4, 2), &mut formula).unwrap();
        assert!(verified.is_none());
        assert!(formula.is_none());
        let mut anchor_formula = None;
        assert!(adjacent_preview.take_anchor_formula(&mut anchor_formula).is_err());
        assert!(anchor_formula.is_none());
        assert_eq!(adjacent_preview.prepared_diff().unwrap_err(), "array creation vacancy is incomplete");
        let mut charged = 0;
        let mut adjacent_ready = false;
        for _ in 0..100_000 {
            let (work, status) = adjacent_preview.advance(16).unwrap();
            assert!(work <= 16);
            match status {
                ArrayGroupStatus::NeedStorage(demand) => {
                    let quote = adjacent_preview.storage_demand(demand);
                    let actual = adjacent_preview.reserve(demand).unwrap();
                    assert_eq!((actual.copy_bytes, actual.release_bytes), (quote.copy_bytes, quote.release_bytes));
                    assert!(actual.capacity_bytes >= quote.capacity_bytes);
                    charged += actual.capacity_bytes;
                    charged -= actual.release_bytes;
                }
                ArrayGroupStatus::Complete => { adjacent_ready = true; break; }
                _ => {}
            }
        }
        assert!(adjacent_ready && charged > 0);
        assert!(adjacent_preview.take_anchor_formula(&mut anchor_formula).is_err());
        assert_eq!(adjacent_preview.prepared_diff().unwrap_err(), "retire array vacancy storage before applying the preview");
        assert!(adjacent_preview.finish().is_err());
        let mut released = 0;
        while let bytes @ 1.. = adjacent_preview.next_release_bytes() {
            assert_eq!(adjacent_preview.release_storage(bytes - 1), 0);
            assert_eq!(adjacent_preview.release_storage(bytes), bytes);
            released += bytes;
        }
        assert_eq!(released, charged);
        adjacent_preview.take_anchor_formula(&mut anchor_formula).unwrap();
        assert_eq!(anchor_formula.as_ref().unwrap().as_ptr(), backing);
        assert!(adjacent_preview.formula().is_none());
        assert!(adjacent_preview.prepared_diff().is_err());
        assert_eq!(adjacent_preview.anchor_placement().unwrap().worksheet, &adjacent.worksheet);
        adjacent_preview.restore_anchor_formula(&mut anchor_formula).unwrap();
        assert_eq!(adjacent_preview.formula().unwrap().as_ptr(), backing);
        let forward = adjacent_preview.prepared_diff().unwrap();
        assert_eq!(protocol::apply_diff_cold(&forward, &after).unwrap(), expected_adjacent);
        assert_eq!(adjacent_preview.finish().unwrap(), (adjacent, expected_adjacent));
        assert_eq!(adjacent_preview.prepared_diff().unwrap_err(), "array creation vacancy is incomplete");
        let prepared = recalculation::xlsx_append_recalculated_caches(&base, preview, vec![operation.clone()]);
        let replayed = recalculation::xlsx_with_recalculated_caches(&base, vec![operation.clone()]);
        assert_eq!(prepared, replayed);
        let actual = groups(&after); let expected = groups(&expected);
        let mut alternate = base.clone();
        let root = alternate.xml_part_mut(&payload.worksheet.part_path).unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { children, .. } = root else { panic!("worksheet root is an element"); };
        let fake_path = vec![children.len()];
        children.push(children[payload.worksheet.node_path[0]].clone());
        let root = alternate.xml_part(&payload.worksheet.part_path).unwrap().document.root.as_ref().unwrap();
        let worksheet = semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_address_in(&alternate, &payload.worksheet.part_path, root, fake_path).unwrap();
        let forged = create_array_formula::CreateArrayFormula { worksheet, ..payload.clone() };
        let outcome = ColdMutation::diff(&XlsxMutation::CreateArrayFormula(forged), &alternate);
        assert!(matches!(outcome.admit(), protocol::MutationAdmission::Refused(_)));
        let outcome = ColdMutation::diff(&operation, &base);
        let protocol::MutationAdmission::Admitted(plan) = outcome.admit() else { panic!("expected admitted array creation") };
        let sheet = plan.diff().xml_parts.as_ref().unwrap().modified.iter().find(|item| item.id == payload.worksheet.part_path).unwrap();
        let mut patch = sheet.patch.document.as_ref().unwrap().root.as_ref().unwrap();
        let (index, parents) = actual[0].anchor_path.split_last().unwrap();
        for index in parents {
            let semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff::Element(element) = patch else { panic!("expected sparse worksheet insertion") };
            patch = &element.children.as_ref().unwrap().modified.iter().find(|child| child.index == *index).unwrap().diff;
        }
        let semio_s_artifact_stdio_xml::schema::diff::XmlNodeDiff::Element(element) = patch else { panic!("expected sparse row insertion") };
        let row = element.children.as_ref().unwrap();
        assert!(row.removed.is_empty() && row.modified.is_empty());
        assert_eq!(row.added.len(), 1);
        assert_eq!(row.added[0].index, *index);
        assert_eq!((actual[0].first_row, actual[0].first_col, actual[0].last_row, actual[0].last_col), (expected[0].first_row, expected[0].first_col, expected[0].last_row, expected[0].last_col));
        assert_eq!(formula_cells(&after).get("Sheet1!B2").map(|entry| entry.0.as_str()), Some("A2:A4*3"));
        assert!(after.part_text("xl/workbook.xml").unwrap().contains("fullCalcOnLoad=\"1\""));
        assert_eq!(decode_xlsx(&encode_xlsx(&after).unwrap()).unwrap().project_workbook().unwrap(), after.project_workbook().unwrap());
        let Some(XlsxMutation::SetArrayAnchor(restore)) = inverse.last() else { panic!("expected sparse array undo") };
        assert!(restore.formula.is_none());
        let mut forged = restore.clone();
        forged.child_index = usize::MAX;
        assert!(matches!(ColdMutation::diff(&XlsxMutation::SetArrayAnchor(forged), &after).admit(), protocol::MutationAdmission::Refused(_)));
        let original = cell_address::resolve_xlsx_worksheet_address(&base, &payload.worksheet).unwrap().node.clone();
        let mut replacement = replace_array_cells::ReplaceArrayCells {
            worksheet: restore.worksheet.clone(), first_row: payload.first_row, first_col: payload.first_col,
            last_row: payload.last_row, last_col: payload.last_col, cells: Vec::new(), restore: Some(original),
        };
        let XmlNode::Element { children: rows, .. } = replacement.restore.as_mut().unwrap() else { unreachable!() };
        let row = rows.iter_mut().find(|row| matches!(row, XmlNode::Element { attrs, .. } if attrs.iter().any(|attr| attr.name == "r" && attr.value == "3"))).unwrap();
        let XmlNode::Element { children: cells, .. } = row else { unreachable!() };
        let cell = cells.iter_mut().find(|cell| matches!(cell, XmlNode::Element { attrs, .. } if attrs.iter().any(|attr| attr.name == "r" && attr.value == "A3"))).unwrap();
        let XmlNode::Element { attrs, .. } = cell else { unreachable!() };
        attrs.retain(|attr| attr.name != "r");
        assert!(matches!(ColdMutation::diff(&XlsxMutation::ReplaceArrayCells(replacement.clone()), &after).admit(), protocol::MutationAdmission::Admitted(_)));
        let XmlNode::Element { attrs, .. } = replacement.restore.as_mut().unwrap() else { unreachable!() };
        attrs.push(semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr { name: "unrelated".into(), value: "change".into() });
        assert!(matches!(ColdMutation::diff(&XlsxMutation::ReplaceArrayCells(replacement), &after).admit(), protocol::MutationAdmission::Refused(_)));
        let anchor = XlsxMutation::SetArrayAnchor(restore.clone());
        let sparse_redo = ColdMutation::inverse(&anchor, &after).unwrap();
        assert_eq!(sparse_redo.len(), 1);
        let mut worksheet_only = after.clone();
        assert!(apply_xlsx_mutation(&mut worksheet_only, &anchor).messages().is_empty());
        assert_eq!(worksheet_only.part_text("xl/workbook.xml"), after.part_text("xl/workbook.xml"));
        assert!(apply_xlsx_mutation(&mut worksheet_only, &sparse_redo[0]).messages().is_empty());
        assert_eq!(worksheet_only, after);
        for mutation in inverse { assert!(apply_xlsx_mutation(&mut after, &mutation).messages().is_empty()); }
        assert_eq!(after, base, "creation undo restores the exact original sparse worksheet and calculation properties");
        for bytes in [include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/occupied.xlsx").as_slice(), include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/overlap.xlsx").as_slice(), include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/merged.xlsx").as_slice()] {
            let occupied = stamp_workbook_namespaces(decode_xlsx(bytes).unwrap(), strict);
            let mut attempted = payload.clone(); attempted.worksheet = cell_address::xlsx_worksheet_address(&occupied, "Sheet1").unwrap();
            assert!(create_array_formula::validate_create_array_formula(&occupied, &attempted).is_err());
            let mut unchanged = occupied.clone();
            assert!(!apply_xlsx_mutation(&mut unchanged, &XlsxMutation::CreateArrayFormula(attempted)).messages().is_empty());
            assert_eq!(unchanged, occupied);
        }
        let mut invalid = payload.clone(); invalid.last_row = 1;
        assert!(create_array_formula::validate_create_array_formula(&base, &invalid).is_err());
        let mut invalid = payload.clone(); invalid.last_col = 16384;
        assert!(create_array_formula::validate_create_array_formula(&base, &invalid).is_err());
        let mut singleton = payload.clone(); singleton.first_row = 6; singleton.last_row = 6;
        assert!(create_array_formula::validate_create_array_formula(&base, &singleton).is_ok());
        let single = XlsxMutation::CreateArrayFormula(singleton);
        let undo = ::semio_os_kernel::ColdMutation::inverse(&single, &base).unwrap();
        let mut single_after = base.clone();
        assert!(apply_xlsx_mutation(&mut single_after, &single).messages().is_empty());
        let single_group = &groups(&single_after)[0];
        assert!(single_group.is_single());
        assert_eq!(single_group.first_row, 6);
        for mutation in undo { assert!(apply_xlsx_mutation(&mut single_after, &mutation).messages().is_empty()); }
        assert_eq!(single_after, base);
        let mut stale = base.clone();
        let edit = set_cell_at(&stale, "Sheet1", 2, 0, XlsxCellValue::Number(12.0));
        assert!(apply_xlsx_mutation(&mut stale, &edit).messages().is_empty());
        assert!(create_array_formula::validate_create_array_formula(&stale, &payload).is_err());
    }
}

#[semio_framework_async_macros::async_test]
async fn array_creation_inverse_footprint_covers_calculation() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::construction::stamp_workbook_namespaces;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let vacant = include_bytes!("../../../../🧪️tests/🧫️fixtures/🧮️array-creation/vacant.xlsx");
    for strict in [false, true] {
        for (calculation, expected) in [("1", 1), ("0", 2)] {
            let mut base = stamp_workbook_namespaces(decode_xlsx(vacant).unwrap(), strict);
            let xml = base.part_text("xl/workbook.xml").unwrap();
            assert!(xml.contains("fullCalcOnLoad=\"1\""));
            let xml = xml.replace("fullCalcOnLoad=\"1\"", &format!("fullCalcOnLoad=\"{calculation}\""));
            base.xml_parts.iter_mut().find(|part| part.path == "xl/workbook.xml").unwrap().document = xml_document_from_text(&xml).unwrap();
            let operation = XlsxMutation::CreateArrayFormula(create_array_formula::CreateArrayFormula { dynamic: false, worksheet: cell_address::xlsx_worksheet_address(&base, "Sheet1").unwrap(), first_row: 2, first_col: 1, last_row: 4, last_col: 1, formula: "A2:A4*3".into() });
            let inverse = ColdMutation::inverse(&operation, &base).unwrap();
            assert_eq!(inverse.len(), expected);
            assert!(matches!(inverse.last(), Some(XlsxMutation::SetArrayAnchor(_))));
            if expected == 2 { assert!(matches!(inverse.first(), Some(XlsxMutation::SetCalculationProperties(_)))); }
            assert!(inverse.len() <= <XlsxMutation as protocol::Mutation<XlsxSnapshot>>::inverse_rows(&operation));
            let mut after = base.clone();
            assert!(apply_xlsx_mutation(&mut after, &operation).messages().is_empty());
            for undo in inverse { assert!(apply_xlsx_mutation(&mut after, &undo).messages().is_empty()); }
            assert_eq!(after, base);
        }
    }
}
