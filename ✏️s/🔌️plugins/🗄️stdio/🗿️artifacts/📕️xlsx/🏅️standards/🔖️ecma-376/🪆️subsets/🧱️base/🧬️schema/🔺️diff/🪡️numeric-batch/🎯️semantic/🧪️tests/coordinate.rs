//! 🧪️ Source-bound first-physical worksheet coordinate laws.

#[path = "../../🧪️tests/🦀️.rs"]
mod journal;

#[path = "sparse-text-law.rs"]
mod sparse_text;

#[path = "numeric-value-law.rs"]
mod numeric_value;

use journal::{source_bank::Bank, turn};
use semio_framework_value::{RetainedCloneProgress, native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient}, retirement::arc_custody::ArcLease};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xml::standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text;
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorksheetAddressCursor, WorksheetAddressStatus, XlsxWorksheetAddress};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook}};
use semio_s_artifact_stdio_xlsx_base_numeric_semantic::{
    coordinate::{CoordinateOutcome, NumericCoordinateSource, NumericWorksheetSources, OriginalCoordinateProof, OriginalCoordinateSelection},
    coordinate::batch::{OriginalBatchCoordinateSelection, OriginalBatchCoordinateMatch, BatchCoordinateStatus},
    worksheet_address::{OriginalWorksheetMatch, WorksheetMatchSources, WorksheetMatchStatus},
};
use std::sync::Arc;

#[derive(Clone, semio_framework_value::RetireOwned)]
struct Coordinate { worksheet: XlsxWorksheetAddress, cells: Vec<(u32, u32)> }
unsafe impl NumericCoordinateSource for Coordinate {
    fn worksheet_address(&self) -> &XlsxWorksheetAddress { &self.worksheet }
    fn coordinate_count(&self) -> usize { self.cells.len() }
    fn numeric_coordinate(&self, index: usize) -> Option<(u32, u32)> { self.cells.get(index).copied() }
}

#[test]
fn original_coordinate_selects_first_physical_occurrence_in_bounded_turns() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/coordinate.json")).unwrap();
    let xml = cases["worksheetXml"].as_str().unwrap();
    let mut workbook = build_minimal_xlsx(XlsxWorkbook {
        sheets: ["Sheet", "Other"].map(|name| XlsxSheet { name: name.into(), cells: Vec::new() }).into(),
        ..Default::default()
    });
    let paths = workbook.worksheet_part_paths();
    for path in &paths { workbook.xml_part_mut(path).unwrap().document = xml_document_from_text(xml).unwrap(); }
    let workbook = Arc::new(workbook);
    let select = |name| {
        let mut cursor = WorksheetAddressCursor::for_snapshot(&workbook);
        loop {
            let (_, _, step) = cursor.advance(&workbook, name, usize::MAX, usize::MAX).unwrap();
            if step == WorksheetAddressStatus::Complete { break; }
            cursor.reserve(step).unwrap();
        }
        cursor.finish_authority(&workbook).unwrap()
    };
    let authority = select("Sheet");
    let other_authority = select("Other");
    let (address, part) = authority.bound_parts(&workbook).unwrap();
    let (_, other_part) = other_authority.bound_parts(&workbook).unwrap();
    let source = FixtureSource::from_owner(ArcLease::new(Arc::clone(&workbook)));
    let foreign = FixtureSource::from_owner(ArcLease::new(Arc::new(workbook.as_ref().clone())));
    let original = source.borrow().project(0, |lease| lease.0.as_deref().unwrap());
    let foreign = foreign.borrow().project(0, |lease| lease.0.as_deref().unwrap());
    let root = original.project(part, |workbook| workbook.xml_parts[part].document.root.as_ref().unwrap());
    let other_root = original.project(other_part, |workbook| workbook.xml_parts[other_part].document.root.as_ref().unwrap());
    let foreign_root = foreign.project(part, |workbook| workbook.xml_parts[part].document.root.as_ref().unwrap());
    let stock = serde_json::json!({"items": 1000000, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    for case in cases["cases"].as_array().unwrap().iter().chain(std::iter::once(&cases["malformedSelection"])) {
        let authored = FixtureSource::from_owner(Coordinate { worksheet: address.clone(), cells: vec![(case["row"].as_u64().unwrap() as u32, case["column"].as_u64().unwrap() as u32)] });
        let rebound = FixtureSource::from_owner(authored.borrow().get().clone());
        let mutation = authored.borrow();
        let worksheet = WorksheetMatchSources { authored: mutation.project(0, NumericCoordinateSource::worksheet_address), snapshot: original, authority: &authority };
        let mut matching = None;
        let demand = OriginalWorksheetMatch::demand();
        turn(&mut bank, &mut native, demand, 1, |effect| OriginalWorksheetMatch::receive(&worksheet, &mut matching, effect).result.map(Option::unwrap_or_default));
        let matching = matching.as_mut().unwrap();
        let mut selection = None;
        let demand_selection = OriginalCoordinateSelection::receive_demand();
        let sources = NumericWorksheetSources { mutation, snapshot: original, root, authority: &authority };
        turn(&mut bank, &mut native, demand_selection, 3, |effect| {
            assert!(OriginalCoordinateSelection::receive(&sources, matching, 0, &mut selection, effect).result.is_err());
            Ok(RetainedCloneProgress::default())
        });
        for _ in 0..4096 {
            if matching.status() != WorksheetMatchStatus::Pending { break; }
            turn(&mut bank, &mut native, demand, 1, |effect| matching.advance(&worksheet, effect).result.map(Option::unwrap_or_default));
        }
        assert!(matching.status() == WorksheetMatchStatus::Matched);
        let denied = turn(&mut bank, &mut native, demand_selection, 2, |effect| OriginalCoordinateSelection::receive(&sources, matching, 0, &mut selection, effect).result.map(Option::unwrap_or_default));
        assert_eq!(denied, RetainedCloneProgress::default());
        assert!(selection.is_none());
        for binding in cases["bindingCases"].as_array().unwrap() {
            let input = match binding["difference"].as_str() {
                Some("root") => NumericWorksheetSources { root: other_root, ..sources },
                Some("authority") => NumericWorksheetSources { authority: &other_authority, ..sources },
                Some("mutation") => NumericWorksheetSources { mutation: rebound.borrow(), ..sources },
                Some("snapshot") => NumericWorksheetSources { snapshot: foreign, root: foreign_root, ..sources },
                None => NumericWorksheetSources { ..sources },
                Some(other) => panic!("unknown binding change {other}"),
            };
            let admitted = binding["admitted"].as_bool().unwrap();
            turn(&mut bank, &mut native, demand_selection, 3, |effect| {
                let progress = OriginalCoordinateSelection::receive(&input, matching, 0, &mut selection, effect).result;
                if admitted { progress.map(Option::unwrap_or_default) } else {
                    assert!(progress.is_err());
                    Ok(RetainedCloneProgress::default())
                }
            });
            assert_eq!(selection.is_some(), admitted);
        }
        let selection = selection.as_mut().unwrap();
        turn(&mut bank, &mut native, OriginalCoordinateSelection::advance_demand(), 7, |effect| {
            assert!(selection.advance(mutation, foreign, foreign_root, 2, effect).result.is_err());
            Ok(RetainedCloneProgress::default())
        });
        let mut refused = false;
        for _ in 0..10_000 {
            if refused || selection.is_complete() { break; }
            turn(&mut bank, &mut native, OriginalCoordinateSelection::advance_demand(), 7, |effect| match selection.advance(mutation, original, root, 2, effect).result {
                Ok(progress) => Ok(progress.unwrap_or_default()),
                Err(error) => { refused = true; Ok(error.retained_progress()) }
            });
        }
        if case["refused"].as_bool() == Some(true) {
            assert!(refused && !selection.is_complete());
            continue;
        }
        assert!(!refused && selection.is_complete());
        let mut proof = None;
        turn(&mut bank, &mut native, OriginalCoordinateSelection::proof_demand(), 3, |effect| selection.transfer(mutation, original, root, &mut proof, effect).result.map(Option::unwrap_or_default));
        let mut outcome = None;
        turn(&mut bank, &mut native, OriginalCoordinateProof::check_demand(), 3, |effect| proof.as_ref().unwrap().check(mutation, 0, original, root, part, &mut outcome, effect).result.map(Option::unwrap_or_default));
        let expected = case["expected"].as_array().map(|path| CoordinateOutcome::Found(std::array::from_fn(|i| path[i].as_u64().unwrap() as usize))).unwrap_or(CoordinateOutcome::Missing);
        assert_eq!(outcome, Some(expected));
    }
    for case in cases["batches"].as_array().unwrap() {
        let coords = case["coordinates"].as_array().unwrap().iter().map(|coord| {
            (coord[0].as_u64().unwrap() as u32, coord[1].as_u64().unwrap() as u32)
        }).collect();
        let authored = FixtureSource::from_owner(Coordinate { worksheet: address.clone(), cells: coords });
        let mutation = authored.borrow();
        let worksheet = WorksheetMatchSources { authored: mutation.project(0, NumericCoordinateSource::worksheet_address), snapshot: original, authority: &authority };
        let mut matching = None;
        let quote = OriginalWorksheetMatch::demand();
        turn(&mut bank, &mut native, quote, 1, |effect| OriginalWorksheetMatch::receive(&worksheet, &mut matching, effect).result.map(Option::unwrap_or_default));
        let matching = matching.as_mut().unwrap();
        for _ in 0..4096 {
            if matching.status() != WorksheetMatchStatus::Pending { break; }
            turn(&mut bank, &mut native, quote, 1, |effect| matching.advance(&worksheet, effect).result.map(Option::unwrap_or_default));
        }
        let sources = NumericWorksheetSources { mutation, snapshot: original, root, authority: &authority };
        let mut batch = None;
        let demand = OriginalBatchCoordinateSelection::receive_demand();
        turn(&mut bank, &mut native, demand, 3, |effect| OriginalBatchCoordinateSelection::receive(&sources, matching, &mut batch, effect).result.map(Option::unwrap_or_default));
        let batch = batch.as_mut().unwrap();
        let mut hits = Vec::new();
        let demand = OriginalBatchCoordinateSelection::advance_demand();
        let mut candidate = None;
        turn(&mut bank, &mut native, demand, 0, |effect| {
            assert_eq!(batch.advance(mutation, original, root, 2, &mut candidate, effect).result.unwrap(), None);
            Ok(RetainedCloneProgress::default())
        });
        assert!(candidate.is_none());
        for _ in 0..1000 {
            if batch.status().is_terminal() { break; }
            let work = batch.advance_work(2);
            turn(&mut bank, &mut native, demand, work, |effect| match batch.advance(mutation, original, root, 2, &mut candidate, effect).result {
                Ok(step) => Ok(step.unwrap_or_default()),
                Err(error) => {
                    assert_eq!(batch.status(), BatchCoordinateStatus::Refused);
                    Ok(error.retained_progress())
                }
            });
            if let Some(candidate) = candidate.take() {
                let mut hit = None;
                turn(&mut bank, &mut native, OriginalBatchCoordinateMatch::check_demand(), 3, |effect| {
                    assert!(candidate.check(mutation, foreign, foreign_root, &mut hit, effect).result.is_err());
                    Ok(RetainedCloneProgress::default())
                });
                turn(&mut bank, &mut native, OriginalBatchCoordinateMatch::check_demand(), 3, |effect| candidate.check(mutation, original, root, &mut hit, effect).result.map(Option::unwrap_or_default));
                hits.push(hit.unwrap());
            }
        }
        assert_eq!(serde_json::to_value(hits).unwrap(), case["matches"]);
        let status = match case["status"].as_str().unwrap() {
            "complete" => BatchCoordinateStatus::Complete,
            "missing" => BatchCoordinateStatus::Missing,
            "refused" => BatchCoordinateStatus::Refused,
            other => panic!("unknown batch status {other}"),
        };
        assert_eq!(batch.status(), status);
    }

}

#[test]
fn original_worksheet_match_qualifies_only_the_exact_mutation_address() {
    use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::{WorksheetAddressCursor, WorksheetAddressStatus};
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{
        construction::build_minimal_xlsx, snapshot::{XlsxSheet, XlsxWorkbook},
    };
    use semio_s_artifact_stdio_xlsx_base_numeric_semantic::worksheet_address::{OriginalWorksheetMatch, WorksheetMatchSources, WorksheetMatchStatus};
    use std::sync::Arc;
    use semio_framework_value::retirement::arc_custody::ArcLease;
    let law: serde_json::Value = serde_json::from_str(include_str!("worksheet-address.json")).unwrap();
    let workbook = Arc::new(build_minimal_xlsx(XlsxWorkbook {
        sheets: vec![XlsxSheet { name: "Sheet".into(), cells: Vec::new() }, XlsxSheet { name: "Other".into(), cells: Vec::new() }],
        ..Default::default()
    }));
    let mut cursor = WorksheetAddressCursor::for_snapshot(&workbook);
    loop {
        let (_, _, step) = cursor.advance(&workbook, "Sheet", usize::MAX, usize::MAX).unwrap();
        if step == WorksheetAddressStatus::Complete { break; }
        cursor.reserve(step).unwrap();
    }
    let authority = cursor.finish_authority(&workbook).unwrap();
    let (issued, part) = authority.bound_parts(&workbook).unwrap();
    let original = FixtureSource::from_owner(ArcLease::new(Arc::clone(&workbook)));
    let foreign = FixtureSource::from_owner(ArcLease::new(Arc::new(workbook.as_ref().clone())));
    let stock = serde_json::json!({"items": 1000000, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let mut address = issued.clone();
        let changes = case["changes"].as_object().unwrap();
        for (field, value) in changes {
            match field.as_str() {
                "partPath" => address.part_path = value.as_str().unwrap().into(),
                "nodePath" => address.node_path.push(value[0].as_u64().unwrap() as usize),
                "namespaceUri" => address.namespace_uri = value.as_str().unwrap().into(),
                "localName" => address.local_name = value.as_str().unwrap().into(),
                "revision" => address.revision = value.as_str().unwrap().into(),
                other => panic!("unknown address field {other}"),
            }
        }
        let authored = FixtureSource::from_owner(address);
        let source = WorksheetMatchSources {
            authored: authored.borrow(), snapshot: original.borrow().project(0, |lease| lease.0.as_deref().unwrap()), authority: &authority,
        };
        let wrong = WorksheetMatchSources {
            authored: authored.borrow(), snapshot: foreign.borrow().project(0, |lease| lease.0.as_deref().unwrap()), authority: &authority,
        };
        let mut comparison = None;
        let demand = OriginalWorksheetMatch::demand();
        let denied = turn(&mut bank, &mut native, demand, 0, |effect| OriginalWorksheetMatch::receive(&source, &mut comparison, effect).result.map(Option::unwrap_or_default));
        assert_eq!(denied, RetainedCloneProgress::default());
        assert!(comparison.is_none());
        turn(&mut bank, &mut native, demand, 1, |effect| OriginalWorksheetMatch::receive(&source, &mut comparison, effect).result.map(Option::unwrap_or_default));
        let comparison = comparison.as_mut().unwrap();
        turn(&mut bank, &mut native, demand, 1, |effect| {
            assert!(comparison.advance(&wrong, effect).result.is_err());
            Ok(RetainedCloneProgress::default())
        });
        assert!(comparison.status() == WorksheetMatchStatus::Pending);
        for _ in 0..4096 {
            if comparison.status() != WorksheetMatchStatus::Pending { break; }
            turn(&mut bank, &mut native, demand, 1, |effect| comparison.advance(&source, effect).result.map(Option::unwrap_or_default));
        }
        let matched = case["equal"].as_bool().unwrap();
        assert!(comparison.status() == if matched { WorksheetMatchStatus::Matched } else { WorksheetMatchStatus::Refused });
        let mut output = None;
        turn(&mut bank, &mut native, demand, 1, |effect| {
            let result = comparison.qualify(&source, &mut output, effect).result;
            if matched { result.map(Option::unwrap_or_default) } else {
                assert!(result.is_err());
                Ok(RetainedCloneProgress::default())
            }
        });
        assert_eq!(output, matched.then_some(part));
    }
}
