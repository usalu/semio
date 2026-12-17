//! 🧪 Exact sparse worksheet text shape under original Source custody.

use super::journal::{source_bank::Bank, turn};
use semio_framework_value::{RetainedCloneProgress, native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xml::{
    schema::{diff::{XmlChildAdded, XmlNodeDiff, diff_at_path}, snapshot::XmlNode},
    standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text,
};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::xml_edits::replacements_leaf;
use semio_s_artifact_stdio_xlsx_base_numeric_semantic::sparse_text::{OriginalSparseTextLeaf, OriginalSparseTextPatch, SparseTextSites, SparseTextStatus};

#[test]
fn original_sparse_numeric_patch_yields_only_exact_text_leaves() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("sparse-text.json")).unwrap();
    let worksheet = xml_document_from_text(fixture["worksheetXml"].as_str().unwrap()).unwrap().root.unwrap();
    let source = FixtureSource::from_owner(worksheet);
    let alternative = FixtureSource::from_owner(source.borrow().get().clone());
    let stock = serde_json::json!({"items": 1 << 20, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    for case in fixture["edges"].as_array().unwrap() {
        let paths: Vec<Vec<usize>> = serde_json::from_value(case["paths"].clone()).unwrap();
        let values: Vec<String> = serde_json::from_value(case["values"].clone()).unwrap();
        let mut diff = diff_at_path(&[], replacements_leaf(paths.iter().zip(values).map(|(path, text)| (path.as_slice(), XmlNode::Text { text })).collect()));
        let XmlNodeDiff::Element(root_delta) = diff.root.as_mut().unwrap() else { unreachable!() };
        match case["change"].as_str() {
            Some("metadata") => root_delta.attributes = Some(Default::default()),
            Some("added") => root_delta.children.as_mut().unwrap().added.push(XmlChildAdded { index: 0, item: XmlNode::Text { text: "extra".into() } }),
            Some("duplicate") => {
                let XmlNodeDiff::Element(data_delta) = &mut root_delta.children.as_mut().unwrap().modified[0].diff else { unreachable!() };
                let rows = &mut data_delta.children.as_mut().unwrap().modified;
                rows[1].index = rows[0].index;
            }
            Some("empty") => root_delta.children.as_mut().unwrap().modified.clear(),
            None => (),
            Some(other) => panic!("unknown patch change {other}"),
        }
        let diff = FixtureSource::from_owner(diff);
        let rebound = FixtureSource::from_owner(diff.borrow().get().clone());
        let sources = SparseTextSites { original: source.borrow(), diff: diff.borrow() };
        let mut patch = None;
        let quote = OriginalSparseTextPatch::receive_demand();
        turn(&mut bank, &mut native, quote, 0, |effect| {
            assert_eq!(OriginalSparseTextPatch::receive(&sources, &mut patch, effect).result.unwrap(), None);
            Ok(RetainedCloneProgress::default())
        });
        assert!(patch.is_none());
        turn(&mut bank, &mut native, quote, 2, |effect| OriginalSparseTextPatch::receive(&sources, &mut patch, effect).result.map(Option::unwrap_or_default));
        let patch = patch.as_mut().unwrap();
        let quote = OriginalSparseTextPatch::advance_demand();
        let mut candidate = None;
        for wrong in [
            SparseTextSites { original: alternative.borrow(), ..sources },
            SparseTextSites { diff: rebound.borrow(), ..sources },
        ] {
            turn(&mut bank, &mut native, quote, patch.advance_work(&sources), |effect| {
                assert!(patch.advance(&wrong, &mut candidate, effect).result.is_err());
                Ok(RetainedCloneProgress::default())
            });
        }
        assert!(candidate.is_none());
        assert_eq!(patch.status(), SparseTextStatus::Pending);
        let mut leaves = Vec::new();
        for _ in 0..1000 {
            if patch.status() != SparseTextStatus::Pending { break; }
            turn(&mut bank, &mut native, quote, patch.advance_work(&sources), |effect| match patch.advance(&sources, &mut candidate, effect).result {
                Ok(step) => Ok(step.unwrap_or_default()),
                Err(error) => {
                    assert_eq!(patch.status(), SparseTextStatus::Refused);
                    Ok(error.retained_progress())
                }
            });
            if let Some(candidate) = candidate.take() {
                let mut leaf = None;
                turn(&mut bank, &mut native, OriginalSparseTextLeaf::inspect_demand(), OriginalSparseTextLeaf::inspect_work(), |effect| {
                    let foreign = SparseTextSites { diff: rebound.borrow(), ..sources };
                    assert!(candidate.inspect(&foreign, &mut leaf, effect).result.is_err());
                    Ok(RetainedCloneProgress::default())
                });
                turn(&mut bank, &mut native, OriginalSparseTextLeaf::inspect_demand(), OriginalSparseTextLeaf::inspect_work(), |effect| candidate.inspect(&sources, &mut leaf, effect).result.map(Option::unwrap_or_default));
                let leaf = leaf.unwrap();
                leaves.push((leaf.path, leaf.old, leaf.new));
            }
        }
        assert_eq!(serde_json::to_value(leaves).unwrap(), case["leaves"], "{}", case["id"]);
        let expected = if case["accepted"] == true { SparseTextStatus::Complete } else { SparseTextStatus::Refused };
        assert_eq!(patch.status(), expected, "{}", case["id"]);
    }
}
