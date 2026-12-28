//! 🧪️ Canonical xlsx save laws: neutral fixtures round-trip through import, export and the natural-file route, validated by independent ZIP, XML and spreadsheet readers.

extern crate semio_os_kernel as protocol;

use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::modes::edit::windows::main;
use semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::XlsxEditor;
use semio_plugin::{ArtifactEditor, ArtifactView};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::{XlsxCellValue, XlsxSnapshot};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;

#[test]
fn worksheet_coordinates_match_neutral_references_in_one_byte_turns() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{WorksheetAxis, WorksheetCoordinateCursor};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️array-formulas/🧭️coordinates.json")).unwrap();
    assert_eq!(fixture["schema"], "semio.xlsx.worksheet-coordinate/v1");
    for case in fixture["cases"].as_array().unwrap() {
        let axis = if case["axis"] == "row" { WorksheetAxis::Rows } else { WorksheetAxis::Columns(case["row"].as_u64().unwrap() as u32) };
        let reference = case["reference"].as_str();
        let previous = case["previous"].as_u64().map(|value| value as u32);
        let actual = axis.coordinate(reference, previous);
        if let Some(position) = case["position"].as_u64() {
            assert_eq!(actual, Ok(position as u32));
        } else {
            assert_eq!(actual.as_ref().unwrap_err(), case["error"].as_str().unwrap());
        }
        if let Some(reference) = reference {
            let mut cursor = WorksheetCoordinateCursor::default();
            for _ in 0..=reference.len() {
                let (work, done) = cursor.advance(axis, reference, 1);
                assert!(work <= 1);
                if done { break; }
            }
            assert_eq!(cursor.position(axis, reference), actual);
        }
    }
}

#[test]
fn array_creation_vacancy_matches_neutral_worksheet_in_both_profiles() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{inferences::array_formula::array_formula_bounds, vocabulary::{SML_NS, SML_NS_STRICT}};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::validate_array_vacancy;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️array-formulas/🕳️vacancy.json")).unwrap();
    assert_eq!(fixture["schema"], "semio.xlsx.array-vacancy/v1");
    let array = &fixture["array"];
    for ns in [SML_NS, SML_NS_STRICT] {
        let xml = format!(r#"<worksheet xmlns="{ns}"><sheetData><row r="2"><c r="{}"><f t="array" ref="{}">{}</f></c><c r="{}" s="1"/></row></sheetData><mergeCells><mergeCell ref="{}"/></mergeCells></worksheet>"#,
            array["anchor"].as_str().unwrap(), array["range"].as_str().unwrap(), array["formula"].as_str().unwrap(),
            fixture["styledCell"].as_str().unwrap(), fixture["merge"].as_str().unwrap());
        let document = xml_document_from_text(&xml).unwrap();
        for case in fixture["cases"].as_array().unwrap() {
            let target = array_formula_bounds(case["target"].as_str().unwrap()).unwrap();
            let outcome = case["outcome"].as_str().unwrap();
            let actual = validate_array_vacancy(document.root.as_ref().unwrap(), target);
            if outcome == "vacant" { assert_eq!(actual, Ok(())); } else { assert_eq!(actual.unwrap_err(), outcome); }
        }
    }
}

#[test]
fn array_formula_index_matches_neutral_ranges_in_both_profiles() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::{SML_NS, SML_NS_STRICT};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::cell_address::array_groups::array_formula_groups;
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧮️array-formulas/🔣️.json")).unwrap();
    assert_eq!(fixture["schema"], "semio.xlsx.array-formula-contract/v1");
    let rows = fixture["groups"].as_array().unwrap();
    let multi = &rows[0];
    let single = &rows[1];
    for profile in fixture["profiles"].as_array().unwrap() {
        let ns = if profile == "strict" { SML_NS_STRICT } else { SML_NS };
        let xml = format!(r#"<worksheet xmlns="{ns}"><sheetData><row r="2"><c r="{}"><f t="array" ref="{}">{}</f><v>2</v></c><c r="{}"><f t="array" ref="{}">{}</f><v>3</v></c></row></sheetData></worksheet>"#, multi["anchor"].as_str().unwrap(), multi["range"].as_str().unwrap(), multi["formula"].as_str().unwrap(), single["anchor"].as_str().unwrap(), single["range"].as_str().unwrap(), single["formula"].as_str().unwrap());
        let document = xml_document_from_text(&xml).unwrap();
        let groups = array_formula_groups(document.root.as_ref().unwrap()).unwrap();
        assert_eq!(groups.len(), rows.len());
        assert!(groups[0].contains(2, 1) && groups[0].contains(4, 1) && !groups[0].contains(5, 1));
        assert!(!groups[0].is_single() && groups[1].is_single());
        let invalid = xml.replace("ref=\"D2\"", "ref=\"B2:B4\"");
        assert!(array_formula_groups(xml_document_from_text(&invalid).unwrap().root.as_ref().unwrap()).is_err());
        let overlap = xml.replace("</sheetData>", "<row r=\"3\"><c r=\"B3\"><f t=\"array\" ref=\"B3:B5\">1</f></c></row></sheetData>");
        assert!(array_formula_groups(xml_document_from_text(&overlap).unwrap().root.as_ref().unwrap()).is_err());
        let outside = xml.replace("ref=\"B2:B4\"", "ref=\"B2:B1048577\"");
        assert!(array_formula_groups(xml_document_from_text(&outside).unwrap().root.as_ref().unwrap()).is_err());
        for case in fixture["geometry"].as_array().unwrap() {
            let ranges = case["ranges"].as_array().unwrap();
            let sheet_rows: String = ranges.iter().map(|range| {
                let range = range.as_str().unwrap();
                let anchor = range.split(':').next().unwrap();
                let row = anchor.trim_start_matches(|c: char| c.is_ascii_alphabetic());
                format!(r#"<row r="{row}"><c r="{anchor}"><f t="array" ref="{range}">1</f></c></row>"#)
            }).collect();
            let document = xml_document_from_text(&format!(r#"<worksheet xmlns="{ns}"><sheetData>{sheet_rows}</sheetData></worksheet>"#)).unwrap();
            let result = array_formula_groups(document.root.as_ref().unwrap());
            if case["overlap"].as_bool().unwrap() {
                assert_eq!(result.unwrap_err(), "overlapping array formula ranges");
            } else {
                let expected: Vec<_> = (0..ranges.len()).map(|row| vec![0, row, 0]).collect();
                assert_eq!(result.unwrap().into_iter().map(|group| group.anchor_path).collect::<Vec<_>>(), expected);
            }
        }
        let no_range = r#"<row r="7"><c r="B7"><f t="array">1</f></c></row>"#;
        let early_overlap = overlap.replace("</sheetData>", &format!("{no_range}</sheetData>"));
        let early_missing = overlap.replace("<row r=\"3\">", &format!("{no_range}<row r=\"3\">"));
        for (markup, expected) in [(early_overlap, "overlapping array formula ranges"), (early_missing, "array formula has no range")] {
            let document = xml_document_from_text(&markup).unwrap();
            assert_eq!(array_formula_groups(document.root.as_ref().unwrap()).unwrap_err(), expected);
        }

    }
}

#[semio_framework_async_macros::async_test]
async fn phonetic_runs_project_base_text_and_restore_exactly() {
    use calamine::{Data, Reader};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::{build_minimal_xlsx, stamp_workbook_namespaces}, snapshot::{XlsxCell, XlsxSheet, XlsxWorkbook}, vocabulary::{SHARED_STRINGS_PART, SML_NS, SML_NS_STRICT}};
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::{apply_xlsx_mutation, insert_shared_string, set_shared_string};
    use semio_s_artifact_stdio_xml::{schema::snapshot::XmlNode, standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🧪️tests/🧫️fixtures/phonetic-text/cases.json")).unwrap();
    assert_eq!(fixture["schema"], "semio.xlsx.phonetic-text/v1");
    let inline = &fixture["inline"];
    let shared = &fixture["shared"];
    let workbook = XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: vec![XlsxCell { row: 1, col: 0, value: XlsxCellValue::InlineString(inline["value"].as_str().unwrap().into()) }, XlsxCell { row: 1, col: 4, value: XlsxCellValue::SharedString(0) }] }], shared_strings: vec![shared["value"].as_str().unwrap().into()] };
    for profile in fixture["profiles"].as_array().unwrap() {
        let strict = profile == "strict";
        let ns = if strict { SML_NS_STRICT } else { SML_NS };
        let mut original = stamp_workbook_namespaces(build_minimal_xlsx(workbook.clone()), strict);
        let sheet = format!(r#"<worksheet xmlns="{ns}"><sheetData><row r="1"><c r="A1" t="inlineStr"><is>{}</is></c><c r="E1" t="s"><v>0</v></c></row></sheetData></worksheet>"#, inline["xml"].as_str().unwrap());
        let pool = format!(r#"<sst xmlns="{ns}"><si>{}</si></sst>"#, shared["xml"].as_str().unwrap());
        for (path, xml) in [("xl/worksheets/sheet1.xml", sheet), (SHARED_STRINGS_PART, pool)] {
            original.xml_parts.iter_mut().find(|part| part.path == path).unwrap().document = xml_document_from_text(&xml).unwrap();
        }
        let bytes = encode_xlsx(&original).unwrap();
        let decoded = decode_xlsx(&bytes).unwrap();
        let resaved = decode_xlsx(&encode_xlsx(&decoded).unwrap()).unwrap();
        assert_eq!(decoded.project_workbook().unwrap(), workbook, "{profile} projection");
        for path in ["xl/worksheets/sheet1.xml", SHARED_STRINGS_PART] {
            assert_eq!(independent_xml_events(&decoded.part_text(path).unwrap()), independent_xml_events(&original.part_text(path).unwrap()), "{profile} unchanged phonetic XML");
            assert_eq!(independent_xml_events(&resaved.part_text(path).unwrap()), independent_xml_events(&original.part_text(path).unwrap()), "{profile} saved phonetic XML");
        }
        let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let values = reference.worksheet_range("Sheet1").unwrap();
        assert_eq!(values.get_value((0, 0)), Some(&Data::String(inline["value"].as_str().unwrap().into())));
        assert_eq!(values.get_value((0, 4)), Some(&Data::String(shared["value"].as_str().unwrap().into())));
        let node = match decoded.xml_parts.iter().find(|part| part.path == SHARED_STRINGS_PART).unwrap().document.root.as_ref().unwrap() { XmlNode::Element { children, .. } => children[0].clone(), _ => unreachable!() };
        let set = |value: &str, node| XlsxMutation::SetSharedString(set_shared_string::SetSharedString { index: 0, value: value.into(), node });
        let same = set(shared["value"].as_str().unwrap(), None);
        let mut unchanged = decoded.clone();
        assert!(apply_xlsx_mutation(&mut unchanged, &same).messages().is_empty());
        assert_eq!(unchanged, decoded);
        let mut current = decoded.clone();
        let mut inverses = Vec::new();
        for value in [shared["edited"].as_str().unwrap(), shared["secondEdit"].as_str().unwrap()] {
            let edit = set(value, None);
            inverses.push(protocol::ColdMutation::inverse(&edit, &current).unwrap());
            assert!(apply_xlsx_mutation(&mut current, &edit).messages().is_empty());
            assert_eq!(current.project_workbook().unwrap().shared_strings[0], value);
            let xml = current.part_text(SHARED_STRINGS_PART).unwrap();
            assert!(!xml.contains("rPh") && !xml.contains("phoneticPr"), "{profile} stale annotation removed");
        }
        let mut raw = current.clone();
        assert!(apply_xlsx_mutation(&mut raw, &set("ignored", Some(node))).messages().is_empty());
        assert_eq!(raw, decoded, "{profile} explicit XML node remains verbatim");
        for inverse in inverses.into_iter().rev().flatten() { assert!(apply_xlsx_mutation(&mut current, &inverse).messages().is_empty()); }
        assert_eq!(current, decoded, "{profile} compound inverse restores annotations");
        let mut plain = decoded.clone();
        let plain_xml = format!(r#"<sst xmlns="{ns}"><si><t>{}</t></si></sst>"#, shared["value"].as_str().unwrap());
        plain.xml_parts.iter_mut().find(|part| part.path == SHARED_STRINGS_PART).unwrap().document = xml_document_from_text(&plain_xml).unwrap();
        let annotated = match decoded.xml_parts.iter().find(|part| part.path == SHARED_STRINGS_PART).unwrap().document.root.as_ref().unwrap() { XmlNode::Element { children, .. } => children[0].clone(), _ => unreachable!() };
        let raw_edit = set("ignored", Some(annotated));
        let inverse = protocol::ColdMutation::inverse(&raw_edit, &plain).unwrap();
        let mut changed = plain.clone();
        assert!(apply_xlsx_mutation(&mut changed, &raw_edit).messages().is_empty());
        for step in inverse { assert!(apply_xlsx_mutation(&mut changed, &step).messages().is_empty()); }
        assert_eq!(changed, plain, "{profile} same-value raw edit inverse restores the original node");
        for empty in fixture["empty"].as_array().unwrap() {
            let mut base = decoded.clone();
            let xml = format!(r#"<sst xmlns="{ns}"><si>{}</si></sst>"#, empty.as_str().unwrap());
            base.xml_parts.iter_mut().find(|part| part.path == SHARED_STRINGS_PART).unwrap().document = xml_document_from_text(&xml).unwrap();
            let edit = set("filled", None);
            let inverse = protocol::ColdMutation::inverse(&edit, &base).unwrap();
            let mut filled = base.clone();
            assert!(apply_xlsx_mutation(&mut filled, &edit).messages().is_empty());
            assert_eq!(filled.project_workbook().unwrap().shared_strings[0], "filled");
            let text = filled.part_text(SHARED_STRINGS_PART).unwrap();
            assert_eq!(text.matches("<t").count(), 1, "{profile} existing empty text node is filled once");
            for step in inverse { assert!(apply_xlsx_mutation(&mut filled, &step).messages().is_empty()); }
            assert_eq!(filled, base, "{profile} empty text undo is exact");
        }
        let mut prefixed = decoded.clone();
        let xml = format!(r#"<s:sst xmlns:s="{ns}"><q:si xmlns:q="{ns}"><q:t>Pool</q:t></q:si></s:sst>"#);
        prefixed.xml_parts.iter_mut().find(|part| part.path == SHARED_STRINGS_PART).unwrap().document = xml_document_from_text(&xml).unwrap();
        let insert = XlsxMutation::InsertSharedString(insert_shared_string::InsertSharedString { value: "new".into(), index: None, node: None });
        let before_insert = prefixed.clone();
        let inverse = protocol::ColdMutation::inverse(&insert, &prefixed).unwrap();
        assert!(apply_xlsx_mutation(&mut prefixed, &insert).messages().is_empty());
        assert_eq!(prefixed.project_workbook().unwrap().shared_strings, vec!["Pool", "new"], "{profile} new node uses a table-scope prefix");
        for step in inverse { assert!(apply_xlsx_mutation(&mut prefixed, &step).messages().is_empty()); }
        assert_eq!(prefixed, before_insert, "{profile} inserted entry inverse preserves the original local prefix");
    }
}

#[semio_framework_async_macros::async_test]
async fn escaped_cell_text_round_trips_in_each_conformance_class() {
    use calamine::{Data, Reader, Xlsx};
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::{build_minimal_xlsx, stamp_workbook_namespaces},
        snapshot::{XlsxCell, XlsxSheet, XlsxWorkbook},
        vocabulary::{SHARED_STRINGS_PART, SML_NS, SML_NS_STRICT},
    };
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
    let cell = |row, col, value| XlsxCell { row, col, value };
    let workbook = |snapshot: &XlsxSnapshot| snapshot.project_workbook().unwrap();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧬️schema/🧪️tests/🧫️fixtures/escaped-cell-text/cases.json")).unwrap();
    let cases = fixture["cases"].as_array().unwrap();
    let inline = cases.iter().find(|case| case["storage"] == "inline").unwrap();
    let shared = cases.iter().find(|case| case["storage"] == "shared").unwrap();
    let boundary = &fixture["escapeBoundary"];
    let inline_xml = inline["xml"].as_str().unwrap();
    let shared_xml = shared["xml"].as_str().unwrap();
    let boundary_xml = boundary["xml"].as_str().unwrap();
    let sheet_path = "xl/worksheets/sheet1.xml";
    let expected = XlsxWorkbook { date_1904: false,
        sheets: vec![XlsxSheet {
            name: "Sheet1".into(),
            cells: vec![
                cell(1, 0, XlsxCellValue::InlineString(inline["value"].as_str().unwrap().into())),
                cell(1, 4, XlsxCellValue::SharedString(0)),
                cell(1, 5, XlsxCellValue::InlineString(boundary["value"].as_str().unwrap().into())),
            ],
        }],
        shared_strings: vec![shared["value"].as_str().unwrap().into()],
    };
    for profile in fixture["profiles"].as_array().unwrap() {
        let strict = profile == "strict";
        let namespace = if strict { SML_NS_STRICT } else { SML_NS };
        for field in ["xml", "fragmentedXml"] {
            let mut input = stamp_workbook_namespaces(build_minimal_xlsx(expected.clone()), strict);
            let inline_text = inline[field].as_str().unwrap();
            let shared_text = shared[field].as_str().unwrap();
            let worksheet = format!(r#"<worksheet xmlns="{namespace}"><sheetData><row r="1"><c r="A1" t="inlineStr"><is><t>{inline_text}</t></is></c><c r="E1" t="s"><v>0</v></c><c r="F1" t="inlineStr"><is><t>{boundary_xml}</t></is></c></row></sheetData></worksheet>"#);
            let pool = format!(r#"<sst xmlns="{namespace}"><si><t>{shared_text}</t></si></sst>"#);
            for (path, xml) in [(sheet_path, worksheet), (SHARED_STRINGS_PART, pool)] {
                let part = input.xml_parts.iter_mut().find(|part| part.path == path).unwrap();
                part.document = xml_document_from_text(&xml).unwrap();
            }
            let decoded = decode_xlsx(&encode_xlsx(&input).unwrap()).unwrap();
            assert_eq!(workbook(&decoded), expected, "{profile} imported strings ({field})");
            assert!(decoded.part_text(sheet_path).unwrap().contains(inline_text));
            assert!(decoded.part_text(SHARED_STRINGS_PART).unwrap().contains(shared_text));
        }
        let written = stamp_workbook_namespaces(build_minimal_xlsx(expected.clone()), strict);
        let written_sheet = written.part_text(sheet_path).unwrap();
        assert!(written_sheet.contains(inline_xml), "{profile} inline text spelling");
        assert!(written_sheet.contains(boundary_xml), "{profile} adjacent escaped text spelling");
        assert!(written.part_text(SHARED_STRINGS_PART).unwrap().contains(shared_xml), "{profile} shared text spelling");
        let bytes = encode_xlsx(&written).unwrap();
        assert_eq!(workbook(&decode_xlsx(&bytes).unwrap()), expected, "{profile} constructed strings");
        let mut reference: Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(bytes)).unwrap();
        let values = reference.worksheet_range("Sheet1").unwrap();
        for (case, col) in [(inline, 0), (shared, 4), (boundary, 5)] {
            assert_eq!(values.get_value((0, col)), Some(&Data::String(case["value"].as_str().unwrap().into())), "{profile} {}", case["id"]);
        }
    }
}

pub(crate) fn canonical_save_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🧬️canonical-xml-save/🔣️.json")).expect("neutral canonical save fixture")
}

pub(crate) fn canonical_fixture_zip(case: &serde_json::Value) -> Vec<u8> {
    use std::io::{Cursor, Write};
    use zip::write::SimpleFileOptions;
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for part in case["parts"].as_array().unwrap() {
        writer.start_file(part["path"].as_str().unwrap(), options).unwrap();
        writer.write_all(part["text"].as_str().unwrap().as_bytes()).unwrap();
    }
    for part in case["binaryParts"].as_array().unwrap() {
        writer.start_file(part["path"].as_str().unwrap(), options).unwrap();
        let bytes: Vec<u8> = serde_json::from_value(part["bytes"].clone()).unwrap();
        writer.write_all(&bytes).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn independent_xml_events(text: &str) -> Vec<String> {
    use quick_xml::{events::Event, Reader, XmlVersion};
    let mut reader = Reader::from_str(text);
    reader.config_mut().expand_empty_elements = true;
    let mut events = Vec::new();
    loop {
        let event = match reader.read_event().expect("independent XML parser") {
            Event::Start(element) => {
                let attrs: Vec<_> = element
                    .attributes()
                    .map(|attribute| {
                        let attribute = attribute.unwrap();
                        (attribute.key.0.to_string(), attribute.normalized_value(XmlVersion::Explicit1_0).unwrap().into_owned())
                    })
                    .collect();
                format!("start:{}:{}", element.name().0, serde_json::to_string(&attrs).unwrap())
            }
            Event::End(element) => format!("end:{}", element.name().0),
            Event::Text(text) => format!("text:{}", text.xml10_content()),
            Event::CData(text) => format!("cdata:{}", text.xml10_content()),
            Event::Comment(text) => format!("comment:{}", &*text),
            Event::PI(text) => format!("pi:{}", &*text),
            Event::Decl(text) => format!("declaration:{}", &*text),
            Event::DocType(text) => format!("doctype:{}", &*text),
            Event::GeneralRef(text) => format!("reference:{}", &*text),
            Event::Eof => break,
            Event::Empty(_) => unreachable!("empty elements are expanded"),
        };
        events.push(event);
    }
    events
}

pub(crate) fn assert_independent_canonical_package(bytes: &[u8], case: &serde_json::Value, edited: bool) {
    use std::io::{Cursor, Read};
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("independent ZIP reader");
    let mut actual_names: Vec<String> = archive.file_names().map(str::to_string).collect();
    let mut expected_names: Vec<String> = case["parts"].as_array().unwrap().iter().chain(case["binaryParts"].as_array().unwrap()).map(|part| part["path"].as_str().unwrap().to_string()).collect();
    actual_names.sort();
    expected_names.sort();
    assert_eq!(actual_names, expected_names, "{} preserves every part identity", case["id"]);
    for part in case["parts"].as_array().unwrap() {
        let path = part["path"].as_str().unwrap();
        let mut actual = String::new();
        archive.by_name(path).unwrap().read_to_string(&mut actual).unwrap();
        let expected = if edited && path == case["sheetPath"].as_str().unwrap() { case["expectedSheetXml"].as_str().unwrap() } else { part["text"].as_str().unwrap() };
        assert_eq!(independent_xml_events(&actual), independent_xml_events(expected), "{} preserves XML field/order at {path}", case["id"]);
    }
    for part in case["binaryParts"].as_array().unwrap() {
        let mut actual = Vec::new();
        archive.by_name(part["path"].as_str().unwrap()).unwrap().read_to_end(&mut actual).unwrap();
        assert_eq!(actual, serde_json::from_value::<Vec<u8>>(part["bytes"].clone()).unwrap());
    }
}

/// 🔮️ The package calamine can read: every part verbatim except cell-level `extLst`, which calamine 0.36 refuses
/// (`cells_reader.rs`: "v, f, or is") although ECMA-376 Part 1 §18.3.1.4 allows it — the values it answers are unaffected.
fn calamine_value_projection(bytes: &[u8]) -> Vec<u8> {
    use std::io::{Cursor, Read, Write};
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("package ZIP");
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).expect("package entry");
        let name = entry.name().to_string();
        let mut content = Vec::new();
        entry.read_to_end(&mut content).expect("package entry bytes");
        if let Ok(mut text) = String::from_utf8(content.clone()) {
            for prefix in ["", "s:"] {
                let (open, close, cell_end) = (format!("<{prefix}extLst>"), format!("</{prefix}extLst>"), format!("</{prefix}c>"));
                let mut from = 0;
                while let Some(found) = text[from..].find(&open) {
                    let start = from + found;
                    let Some(end) = text[start..].find(&close).map(|end| start + end + close.len()) else { break };
                    if text[end..].starts_with(&cell_end) {
                        text.replace_range(start..end, "");
                        from = start;
                    } else {
                        from = end;
                    }
                }
            }
            content = text.into_bytes();
        }
        writer.start_file(name, options).expect("projection entry");
        writer.write_all(&content).expect("projection bytes");
    }
    writer.finish().expect("projection ZIP").into_inner()
}

fn assert_independent_spreadsheet_values(bytes: Vec<u8>, case: &serde_json::Value, edited: bool) {
    use calamine::{Data, Reader};
    let mut reference: calamine::Xlsx<_> = calamine::open_workbook_from_rs(std::io::Cursor::new(calamine_value_projection(&bytes))).expect("Calamine opens neutral package");
    assert_eq!(reference.sheet_names(), ["Data"]);
    let values = reference.worksheet_range("Data").unwrap();
    let formulas = reference.worksheet_formula("Data").unwrap();
    for (column, expected) in case["expectedValues"].as_array().unwrap().iter().enumerate() {
        let value = values.get_value((0, column as u32)).unwrap_or(&Data::Empty);
        let kind = match value {
            Data::Int(_) | Data::Float(_) => "number",
            Data::String(_) => "string",
            Data::Bool(_) => "boolean",
            Data::Error(_) => "error",
            other => panic!("unexpected independent fixture value {other:?}"),
        };
        assert_eq!(kind, expected["kind"].as_str().unwrap(), "{} {}", case["id"], expected["address"]);
        assert_eq!(value.to_string(), expected[if edited { "after" } else { "before" }].as_str().unwrap(), "{} {}", case["id"], expected["address"]);
        assert_eq!(formulas.get_value((0, column as u32)).map(String::as_str).unwrap_or_default(), expected["formula"].as_str().unwrap());
    }
}

#[semio_framework_async_macros::async_test]
async fn canonical_save_fixtures_are_valid_independent_workbooks() {
    for case in canonical_save_fixture()["cases"].as_array().unwrap() {
        let bytes = canonical_fixture_zip(case);
        assert_independent_canonical_package(&bytes, case, false);
        if case["calamine"].as_bool().unwrap() {
            assert_independent_spreadsheet_values(bytes, case, false);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn canonical_xlsx_no_op_save_preserves_all_xml_fields_and_custom_part_paths() {
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::{export::serializers::encode_xlsx, import::deserializers::decode_xlsx};
    for case in canonical_save_fixture()["cases"].as_array().unwrap() {
        let original = canonical_fixture_zip(case);
        let snapshot = decode_xlsx(&original).unwrap_or_else(|error| panic!("{} import: {error}", case["id"]));
        let encoded = encode_xlsx(&snapshot).unwrap_or_else(|error| panic!("{} export: {error}", case["id"]));
        assert_independent_canonical_package(&encoded, case, false);
        if case["calamine"].as_bool().unwrap() {
            assert_independent_spreadsheet_values(encoded, case, false);
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn natural_file_route_preserves_canonical_xlsx_xml_and_reopens() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use semio_s_artifact_stdio_xlsx_base::standards::v_ecma_376::subsets::base::io::import::deserializers::decode_xlsx;
    use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::apply_xlsx_mutation;
    use semio_plugin::app::{Media, MediaPayload};
    use semio_plugin::{BuiltNode, Component, Effect, HistoryView, MediaClass, MediaForm, MediaType, TreeWindows, Trigger, UiValue};
    use semio_ui_locale::Locale;

    fn cell_commit(node: &BuiltNode) -> Option<&semio_plugin::plugin_app_close_prelude::UiMap> {
        let binding = node.bindings.iter().find(|binding| binding.trigger == Trigger::Commit && binding.action.name.as_str() == "set-cell");
        if let (Component::Input(_), Some(UiValue::Map(arguments))) = (&node.component, binding.and_then(|binding| binding.args.as_ref())) {
            return Some(arguments);
        }
        node.children.iter().find_map(cell_commit)
    }

    for case in canonical_save_fixture()["cases"].as_array().unwrap() {
        let codec = XlsxEditor::natural_file_codec().unwrap();
        let media = Media {
            media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
            payload: MediaPayload::Intrinsic { schema: codec.format_kind.into(), value: semio_framework_value::DslValue::Bytes(canonical_fixture_zip(case)) },
        };
        let current = XlsxEditor::reference_birth().unwrap()().unwrap();
        let imported = XlsxEditor::import_media(semio_plugin::NATURAL_FILE_PORT, &media, &ArtifactView::new(&current, &HistoryView::empty()))
            .unwrap_or_else(|error| panic!("{} import: {error}", case["id"]));
        assert!(imported.artifact_mutations.is_empty());
        let [Effect::LoadDocument { pack, .. }] = imported.effects.as_slice() else { panic!("expected a single document load effect"); };
        let mut snapshot = <XlsxSnapshot as pack::snapshot::ArtifactPack>::decode_pack(pack).unwrap();
        let grid = main::render(&snapshot, Locale::En, &TreeWindows::unhosted(), semio_plugin::UiPublicationRevision(23)).unwrap();
        let mut arguments = semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(grid), |grid| {
            cell_commit(grid).expect("A1 commit binding").iter().map(|(key, value)| {
                let value = match value {
                    UiValue::Text(text) => serde_json::json!(text.as_str()),
                    UiValue::Number(number) => serde_json::json!(number as u32),
                    _ => panic!("unexpected argument type"),
                };
                (key.as_str().to_string(), value)
            }).collect::<serde_json::Map<_, _>>()
        });
        assert_eq!(arguments["sheetName"], "Data");
        assert_eq!(arguments["row"], 1);
        assert_eq!(arguments["column"], 0);
        arguments.insert("value".into(), serde_json::json!("99.25"));
        let args = semio_framework_pack_json::from_json_str(&serde_json::Value::Object(arguments).to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let command = XlsxEditor::command_from_action("set-cell", &mut Some(args), &mut None).unwrap();
        let emit = semio_plugin::artifact_app_laws::reduce_editor_command::<XlsxEditor>(&command, &snapshot).unwrap();
        let [edit, recalculated] = emit.artifact_mutations.as_slice() else { panic!("expected the A1 edit and the recalculated C1 cache"); };
        assert!(matches!(edit, XlsxMutation::SetCell(set) if set.value == XlsxCellValue::Number(99.25)));
        assert!(matches!(recalculated, XlsxMutation::SetCell(set) if matches!(&set.value, XlsxCellValue::Formula { expr, cached: Some(cached) } if expr == "A1*2" && **cached == XlsxCellValue::Number(198.5))));
        for mutation in &emit.artifact_mutations {
            apply_xlsx_mutation(&mut snapshot, mutation);
        }
        let encoded = <XlsxEditor as ArtifactEditor>::encode_natural_file(&snapshot).unwrap_or_else(|error| panic!("{} natural export: {error}", case["id"]));
        assert_independent_canonical_package(&encoded, case, true);
        let independently_reopened = decode_xlsx(&encoded).unwrap_or_else(|error| panic!("{} independent reopen: {error}", case["id"]));
        assert_eq!(independently_reopened.project_workbook().unwrap().sheets[0].cells[0].value, XlsxCellValue::Number(99.25));
        let reopened = <XlsxEditor as ArtifactEditor>::decode_natural_file(&encoded).unwrap_or_else(|error| panic!("{} natural reopen: {error}", case["id"]));
        assert_eq!(reopened.project_workbook().unwrap().sheets[0].cells[0].value, XlsxCellValue::Number(99.25));
        if case["calamine"].as_bool().unwrap() {
            assert_independent_spreadsheet_values(encoded, case, true);
        }
    }
}

#[test]
fn worksheet_cell_text_streams_authored_values_and_rich_runs() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_cell_text::{WorksheetCellTextCursor, WorksheetCellTextStatus as S};
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::worksheet_cells::{WorksheetCellCursor, WorksheetCellStatus as C};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}, vocabulary::SML_NS};
    use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/cell-text.json")).unwrap();
    let cases = fixture["worksheet"].as_array().unwrap();
    let rows = cases.iter().enumerate().map(|(index, case)| format!(
        "<row r=\"{}\"><c r=\"{}\" t=\"{}\">{}</c></row>", index + 1,
        case["address"].as_str().unwrap(), case["type"].as_str().unwrap(), case["body"].as_str().unwrap(),
    )).collect::<String>();
    let strings = fixture["sharedStrings"].as_array().unwrap().iter().map(|entry| entry.as_str().unwrap()).collect::<String>();
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook {
        date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: vec!["placeholder".into()],
    });
    snapshot.xml_part_mut("xl/sharedStrings.xml").unwrap().document = xml_document_from_text(&format!("<sst xmlns=\"{SML_NS}\">{strings}</sst>")).unwrap();
    let worksheet = xml_document_from_text(&format!("<worksheet xmlns=\"{SML_NS}\"><sheetData>{rows}</sheetData></worksheet>")).unwrap();
    let root = worksheet.root.as_ref().unwrap();
    for grant in [1, 2, 7] {
        let mut cells = WorksheetCellCursor::default();
        let mut next_case = 0;
        let mut path = Vec::new();
        let mut reader = WorksheetCellTextCursor::default();
        loop {
            let (work, status) = cells.advance(root, grant).unwrap();
            assert!(work <= grant);
            let position = match status { C::Cell(position) => position, C::Complete => break, _ => continue };
            reader.reset_cell();
            let mut output = String::new();
            assert_eq!(reader.advance(&snapshot, b"xl/workbook.xml", root, position, &mut path, 0), Ok((0, S::Progress)));
            let mut complete = false;
            for _ in 0..10_000 {
                let (work, status) = reader.advance(&snapshot, b"xl/workbook.xml", root, position, &mut path, grant).unwrap();
                assert!(work <= grant);
                match status {
                    S::Character(value) => { assert!(work > 0); output.push(value); }
                    S::NeedPathBytes(required) => { assert!(required > path.len()); path.resize(required, 0); }
                    S::Complete => { complete = true; break; }
                    S::Progress => {}
                }
            }
            assert!(complete);
            assert_eq!(output, cases[next_case]["text"].as_str().unwrap());
            next_case += 1;
        }
        assert_eq!(next_case, cases.len());
    }
}
