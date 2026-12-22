//! 🧪️ Drives real XLSX central retained edits through their original native Source and Post.
#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/🧪️tests/source-bank.rs"] mod source_bank;
#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/📽️projection/👁️post/🧪️testing/🦀️.rs"] mod post_fixture;
#[path = "preflight-producer.rs"] mod preflight_producer;
#[path = "native-preflight.rs"] mod native_preflight;
#[path = "commit-producer.rs"] mod commit_producer;
#[path = "native-commit.rs"] mod native_commit;
#[path = "native-post.rs"] mod native_post;
#[path = "native-close.rs"] mod native_close;
#[path = "native-outcome-close.rs"] mod native_outcome_close;

use semio_framework_value::{RetainedWorkPoll, RetirementDemand, native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient, NativeReceivingEffect, NativeReceivingEffectError, NativeReceivingEffectPoll}, retirement::RetireOwned, retained_clone::{RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_os_kernel::{self as protocol, RetainedDiffPreflightStep};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{construction::build_minimal_xlsx, diff::{XlsxDiff, XlsxXmlPartDiff, XlsxXmlPartsDelta}, snapshot::{XlsxSheet, XlsxSnapshot, XlsxWorkbook}, vocabulary::SML_NS};
use semio_s_artifact_stdio_xml::{schema::{diff::{diff_at_path, XmlAttrAdded, XmlAttributesDiff, XmlChildAdded, XmlChildModified, XmlChildrenDiff, XmlElementDiff, XmlNodeDiff}, snapshot::XmlNode}, standards::v1_0::subsets::base::io::text::snapshot::xml_document_from_text};
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::capture_metadata::{WorksheetCaptureMetadataAction, WorksheetMetadataRetryDrive};
use post_fixture::PostFixture;
use source_bank::{Bank, PayoutWorkRefusal, PostRefusal};
use semio_s_artifact_stdio_xlsx_base_worksheet_edit::candidate_frontier::WorksheetCandidateFrontier;
use std::mem::size_of;

const BODY: usize = 4096;
const WORK: u64 = 4096;
const TURNS: usize = 200_000;
fn grant(d: RetirementDemand) -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth } }
fn wide_grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 } }
fn poll_ok<E: NativeReceivingEffectError + std::fmt::Debug>(phase: &str, poll: NativeReceivingEffectPoll<E>) {
    if let NativeReceivingEffectPoll::Complete(turn) = poll { assert!(turn.result.is_ok(), "{phase}: {:?}", turn.result.as_ref().err()); }
}
fn birth_ok(phase: &str, poll: semio_framework_value::OriginalRetirementPoll) {
    if let RetainedWorkPoll::Complete(turn) = poll { assert!(turn.result.is_ok(), "{phase}: {:?}", turn.result.as_ref().err()); }
}

fn retire<T: RetireOwned>(bank: &mut Bank, native: &mut NativeDecodeControl<'_>, value: &mut Option<T>) {
    use native_outcome_close::OutcomeAdvance;
    let mut close = native_outcome_close::NativeOutcomeClose::default();
    for _ in 0..TURNS {
        match close.advance(bank, native, value, BODY, wide_grant()).unwrap() {
            OutcomeAdvance::Complete => { close.finish(); return; },
            OutcomeAdvance::Begin(poll) => poll_ok("begin outcome retirement", poll),
            OutcomeAdvance::Birth(poll) => birth_ok("outcome retirement birth", poll),
            OutcomeAdvance::Action(poll) => poll_ok("retire outcome", poll),
        }
    }
    panic!("native value retirement exceeded its turn bound");
}

fn take_preflight(bank: &mut Bank, native: &mut NativeDecodeControl<'_>, value: &mut Option<RetainedDiffPreflightStep>) -> RetainedDiffPreflightStep {
    let demand = RetirementDemand { copy_bytes: size_of::<Option<RetainedDiffPreflightStep>>() * 2, depth: 1, ..Default::default() };
    let mut frame = NativeReceivingEffect::<semio_framework_value::ValueError>::default();
    let mut output = None;
    for _ in 0..TURNS {
        let poll = bank.run(native, |control| control.receive_effect(demand, 1, &mut frame, |_, effect| {
            let before = effect.performed_work();
            let result = (|| { if !effect.performed(1)? { return Err(semio_framework_value::ValueError::invariant("preflight transfer lacks Work")); } output = value.take(); Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })) })();
            semio_framework_value::RetainedWorkOutcome { result, work: effect.performed_work() - before }
        })).unwrap();
        match poll { NativeReceivingEffectPoll::Pending { .. } => {}, NativeReceivingEffectPoll::Complete(turn) => { assert!(turn.result.is_ok(), "preflight terminal transfer: {:?}", turn.result.as_ref().err()); return output.expect("preflight terminal transfer"); } }
    }
    panic!("preflight terminal transfer exceeded its turn bound");
}

fn document(body: &str) -> semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument { xml_document_from_text(&format!("<worksheet xmlns=\"{SML_NS}\"><sheetData><row r=\"1\">{body}</row></sheetData></worksheet>")).unwrap() }
#[derive(Clone, Copy, Debug)]
enum WorkbookEdit { StructuralReplacement, Compound, CompoundRestore, WholeCell(&'static str), Calculation(&'static str), ContentTypeMove, ContentTypeRemove, ContentTypeInsert, ContentTypeModify, RelationshipMove, RelationshipRemove, RelationshipModify, RelationshipInsert, RelationshipOwnerRemove, RelationshipOwnerInsert, Empty }

fn cell_xml(body: &str) -> XmlNode {
    let Some(XmlNode::Element { children, .. }) = document(body).root else { panic!("worksheet element") };
    let XmlNode::Element { children, .. } = children.into_iter().next().unwrap() else { panic!("sheetData element") };
    let XmlNode::Element { children, .. } = children.into_iter().next().unwrap() else { panic!("row element") };
    children.into_iter().next().unwrap()
}

fn test_input(edit: WorkbookEdit) -> (XlsxSnapshot, XlsxDiff, String, semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument) {
    let mut snapshot = build_minimal_xlsx(XlsxWorkbook { date_1904: false, sheets: vec![XlsxSheet { name: "Sheet1".into(), cells: Vec::new() }], shared_strings: Vec::new() });
    if let WorkbookEdit::Calculation(case) = edit { return calculation_input(snapshot, case); }
    let path = snapshot.worksheet_part_paths().into_iter().next().unwrap();
    let cases: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
    let case = &cases[match edit {
        WorkbookEdit::StructuralReplacement => "replacement", WorkbookEdit::Compound => "compound",
        WorkbookEdit::CompoundRestore => "compoundRestore", WorkbookEdit::WholeCell(name) => name, WorkbookEdit::Empty => "empty", WorkbookEdit::ContentTypeMove => "contentTypeMove", WorkbookEdit::ContentTypeRemove => "contentTypeRemove", WorkbookEdit::ContentTypeInsert => "contentTypeInsert", WorkbookEdit::ContentTypeModify => "contentTypeModify",
        WorkbookEdit::RelationshipMove => "relationshipMove", WorkbookEdit::RelationshipRemove => "relationshipRemove",
        WorkbookEdit::RelationshipModify => "relationshipModify", WorkbookEdit::RelationshipInsert => "relationshipInsert", WorkbookEdit::RelationshipOwnerRemove => "relationshipOwnerRemove",
        WorkbookEdit::RelationshipOwnerInsert => "relationshipOwnerInsert",
        WorkbookEdit::Calculation(_) => unreachable!(),
    }];
    snapshot.xml_part_mut(&path).unwrap().document = document(case["old"].as_str().unwrap());
    let expected = document(case["expected"].as_str().unwrap());
    if matches!(edit, WorkbookEdit::ContentTypeMove | WorkbookEdit::ContentTypeRemove | WorkbookEdit::ContentTypeInsert | WorkbookEdit::ContentTypeModify) {
        use semio_s_artifact_stdio_zip::opc::diff::{OpcContentTypeEntriesDelta, OpcContentTypeInsertion, OpcContentTypeModification, OpcContentTypePatch, OpcContentTypeRelocation, OpcContentTypeRemoval, OpcContentTypeRow, OpcContentTypesDiff, OpcDiff};
        let rows = &mut snapshot.opc.content_types.defaults;
        let start = rows.len();
        let names = case["defaults"].as_array().unwrap();
        rows.extend(names.iter().map(|name| (name.as_str().unwrap().into(), "application/x-semio-fixture".into())));
        let mut delta = OpcContentTypeEntriesDelta::default();
        if let Some(remove) = case["removedIndex"].as_u64() {
            let removed = usize::try_from(remove).unwrap();
            delta.removed.push(OpcContentTypeRemoval { id: names[removed].as_str().unwrap().into(), index: start + removed });
        } else if let Some(insert) = case["insert"].as_object() {
            let index = usize::try_from(insert["index"].as_u64().unwrap()).unwrap();
            let row = OpcContentTypeRow { name: insert["name"].as_str().unwrap().into(), content_type: insert["value"].as_str().unwrap().into() };
            delta.inserted.push(OpcContentTypeInsertion { index: start + index, row });
            *rows = std::mem::take(rows).into_boxed_slice().into_vec();
        } else if let Some(change) = case["modify"].as_object() {
            delta.modified.push(OpcContentTypeModification {
                id: change["name"].as_str().unwrap().into(),
                patch: OpcContentTypePatch { content_type: Some(change["value"].as_str().unwrap().into()) },
            });
        } else {
            delta.moved.push(OpcContentTypeRelocation { id: names.last().unwrap().as_str().unwrap().into(), from: start + names.len() - 1, to: start });
        }
        let opc = OpcDiff { content_types: Some(OpcContentTypesDiff { defaults: Some(delta), overrides: None }), ..Default::default() };
        return (snapshot, XlsxDiff { opc: Some(opc), ..Default::default() }, path, expected);
    }
    if matches!(edit, WorkbookEdit::RelationshipMove | WorkbookEdit::RelationshipRemove | WorkbookEdit::RelationshipModify | WorkbookEdit::RelationshipInsert | WorkbookEdit::RelationshipOwnerRemove) {
        use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode, diff::{OpcDiff, OpcOwnerPatch, OpcOwnerRemoval, OpcOwnersDelta, OpcRelationshipInsertion, OpcRelationshipPatch, OpcRelationshipRelocation, OpcRelationshipRemoval, OpcRelationshipsDelta}};
        let owner = case["owner"].as_str().unwrap();
        let mut rows: Vec<_> = case["relationships"].as_array().unwrap().iter().map(|value| {
            let id = value.as_str().unwrap();
            OpcRelationship { id: id.into(), rel_type: "https://example.invalid/relationships/fixture".into(), target: format!("https://example.invalid/{id}"), target_mode: OpcTargetMode::External }
        }).collect();
        if matches!(edit, WorkbookEdit::RelationshipInsert) { rows = rows.into_boxed_slice().into_vec(); }
        snapshot.opc.relationships.replace_owner(owner.into(), rows);
        if matches!(edit, WorkbookEdit::RelationshipOwnerRemove) {
            let index = snapshot.opc.relationships.groups().position(|(key, _)| key == owner).unwrap();
            let owners = OpcOwnersDelta { removed: vec![OpcOwnerRemoval { id: owner.into(), index }], ..Default::default() };
            let opc = OpcDiff { relationships: Some(owners), ..Default::default() };
            return (snapshot, XlsxDiff { opc: Some(opc), ..Default::default() }, path, expected);
        }
        let mut delta = OpcRelationshipsDelta::default();
        let id = case["selected"].as_str().unwrap().to_string();
        let index = usize::try_from(case["from"].as_u64().unwrap()).unwrap();
        if let Some(to) = case["to"].as_u64() {
            delta.moved.push(OpcRelationshipRelocation { id, from: index, to: usize::try_from(to).unwrap() });
        } else if let Some(target) = case["target"].as_str() {
            if matches!(edit, WorkbookEdit::RelationshipInsert) {
                delta.inserted.push(OpcRelationshipInsertion { index, row: OpcRelationship {
                    id, target: target.into(), rel_type: "https://example.invalid/relationships/fixture".into(), target_mode: OpcTargetMode::External,
                }});
            } else {
                delta = OpcRelationshipsDelta::modification(id, OpcRelationshipPatch { target: Some(target.into()), ..Default::default() });
            }
        } else {
            delta.removed.push(OpcRelationshipRemoval { id, index });
        }
        let owners = OpcOwnersDelta::modification(owner, OpcOwnerPatch { relationships: delta });
        let opc = OpcDiff { relationships: Some(owners), ..Default::default() };
        return (snapshot, XlsxDiff { opc: Some(opc), ..Default::default() }, path, expected);
    }
    if matches!(edit, WorkbookEdit::RelationshipOwnerInsert) {
        use semio_s_artifact_stdio_zip::opc::{OpcRelationship, OpcTargetMode, diff::{OpcDiff, OpcOwnerInsertion, OpcOwnerRow, OpcOwnersDelta}};
        let owners = &mut snapshot.opc.relationships;
        while owners.owner_count() < owners.owner_capacity() {
            let key = format!("zz-fixture-{:04}.xml", owners.owner_count());
            assert!(owners.replace_owner(key, Vec::new()).is_none());
        }
        let owner = case["owner"].as_str().unwrap();
        assert!(owners.relationships(owner).is_none());
        let index = owners.groups().take_while(|(key, _)| key.as_str() < owner).count();
        let relationships = case["relationships"].as_array().unwrap().iter().map(|value| {
            let id = value["id"].as_str().unwrap().into();
            let rel_type = value["type"].as_str().unwrap().into();
            let target = value["target"].as_str().unwrap().into();
            let target_mode = if value["external"].as_bool().unwrap() { OpcTargetMode::External } else { OpcTargetMode::Internal };
            OpcRelationship { id, rel_type, target, target_mode }
        }).collect();
        let owners = OpcOwnersDelta {
            inserted: vec![OpcOwnerInsertion { index, row: OpcOwnerRow { owner: owner.into(), relationships } }],
            ..Default::default()
        };
        let opc = OpcDiff { relationships: Some(owners), ..Default::default() };
        return (snapshot, XlsxDiff { opc: Some(opc), ..Default::default() }, path, expected);
    }
    let patch = match edit {
        WorkbookEdit::Empty => return (snapshot, XlsxDiff::default(), path, expected),
        WorkbookEdit::WholeCell(_) => diff_at_path(&[0, 0, 1], XmlNodeDiff::Replace { node: Some(cell_xml(case["authored"].as_str().unwrap())) }),
        _ => {
            let attributes = |attributes| XmlNodeDiff::Element(XmlElementDiff { attributes: Some(attributes), ..Default::default() });
            let children = match edit {
                WorkbookEdit::Compound => XmlChildrenDiff {
                    removed: vec![0],
                    modified: vec![XmlChildModified { index: 1, diff: attributes(XmlAttributesDiff {
                        order: vec!["r".into()], added: vec![XmlAttrAdded { name: "r".into(), value: "B1".into() }], ..Default::default()
                    }) }],
                    ..Default::default()
                },
                WorkbookEdit::CompoundRestore => XmlChildrenDiff {
                    added: vec![XmlChildAdded { index: 0, item: cell_xml(case["authored"].as_str().unwrap()) }],
                    modified: vec![XmlChildModified { index: 0, diff: attributes(XmlAttributesDiff {
                        order: vec!["s".into()], removed: vec!["r".into()], ..Default::default()
                    }) }],
                    ..Default::default()
                },
                WorkbookEdit::StructuralReplacement => XmlChildrenDiff {
                    removed: vec![0], added: vec![XmlChildAdded { index: 0, item: cell_xml("<c r=\"A1\"><v>9</v></c>") }], ..Default::default()
                },
                _ => unreachable!(),
            };
            diff_at_path(&[0, 0], XmlNodeDiff::Element(XmlElementDiff { children: Some(children), ..Default::default() }))
        }
    };
    let diff = XlsxDiff { xml_parts: Some(XlsxXmlPartsDelta::modification(path.clone(), XlsxXmlPartDiff { content_type: None, document: Some(patch) })), ..Default::default() };
    (snapshot, diff, path, expected)
}

fn calculation_input(
    mut snapshot: XlsxSnapshot, id: &str,
) -> (XlsxSnapshot, XlsxDiff, String, semio_s_artifact_stdio_xml::schema::snapshot::XmlDocument) {
    use semio_s_artifact_stdio_xml::schema::{diff::XmlDiff, snapshot::XmlAttr};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../✏️editor/🧪️tests/🧫️fixtures/📊️mounted-workbook/🔣️.json")).unwrap();
    let case = fixture["calculation"].as_array().unwrap().iter().find(|case| case["id"].as_str() == Some(id)).unwrap();
    let path = snapshot.workbook_part_path().unwrap();
    let part = snapshot.xml_part_mut(&path).unwrap();
    let XmlNode::Element { attrs, children, .. } = part.document.root.as_mut().unwrap() else { panic!("workbook element") };
    let name = match case["prefix"].as_str() {
        Some(prefix) => {
            attrs.push(XmlAttr { name: format!("xmlns:{prefix}"), value: SML_NS.into() });
            format!("{prefix}:calcPr")
        }
        None => "calcPr".into(),
    };
    let calculation = |mode: &str| XmlNode::Element {
        name: name.clone(), attrs: vec![XmlAttr { name: "calcMode".into(), value: mode.into() }], children: Vec::new(),
    };
    let index = children.len();
    let old = case["previousMode"].as_str();
    if let Some(mode) = old { children.push(calculation(mode)); }
    children.push(XmlNode::Element { name: "extLst".into(), attrs: Vec::new(), children: Vec::new() });
    *children = std::mem::take(children).into_boxed_slice().into_vec();
    let mut expected = part.document.clone();
    let XmlNode::Element { children, .. } = expected.root.as_mut().unwrap() else { panic!("expected workbook element") };
    let mut patch = XmlChildrenDiff::default();
    match (old, case["authoredMode"].as_str()) {
        (None, Some(mode)) => {
            let item = calculation(mode);
            children.insert(index, item.clone());
            patch.added.push(XmlChildAdded { index, item });
        }
        (Some(_), Some(mode)) => {
            let node = calculation(mode);
            children[index] = node.clone();
            patch.modified.push(XmlChildModified { index, diff: XmlNodeDiff::Replace { node: Some(node) } });
        }
        (Some(_), None) => {
            children.remove(index);
            patch.removed.push(index);
        }
        (None, None) => unreachable!("central physical case requires one edit"),
    }
    let document = XmlDiff { root: Some(XmlNodeDiff::Element(XmlElementDiff { children: Some(patch), ..Default::default() })), ..Default::default() };
    let xml_parts = XlsxXmlPartsDelta::modification(path.clone(), XlsxXmlPartDiff { content_type: None, document: Some(document) });
    (snapshot, XlsxDiff { xml_parts: Some(xml_parts), ..Default::default() }, path, expected)
}

fn close_plan(bank: &mut Bank, native: &mut NativeDecodeControl<'_>, owner: &mut protocol::RetainedDiffOwner<XlsxSnapshot, XlsxDiff>) -> bool {
    use native_close::CloseAdvance;
    let mut close = native_close::NativeClose::default();
    let mut recovered = false;
    for _ in 0..TURNS {
        let quoted = owner.pending_preflight_close_demand();
        let before = bank.wallet.lock().unwrap().spent;
        match close.advance(bank, native, owner, BODY, wide_grant()).unwrap() {
            CloseAdvance::Complete => { close.finish(); return recovered; },
            CloseAdvance::Recovery(turn) => {
                let progress = turn.result.unwrap_or_else(|error| panic!("native preflight cancellation: {error:?}"));
                account_preflight_close(bank, quoted.expect("original recovery quote"), before, progress);
                recovered = true;
            },
            CloseAdvance::Birth(poll) => birth_ok("central owner close birth", poll),
            CloseAdvance::Action(poll) => poll_ok("central owner close", poll),
        }
    }
    panic!("central owner did not close: pending preflight {:?}, selected demand {:?}, selected Work {:?}", owner.pending_preflight_close_demand(), owner.close_demand(BODY), owner.close_work_demand(BODY));
}

fn account_preflight_close(bank: &mut Bank, quote: RetirementDemand, before: RetainedCloneProgress, progress: RetainedCloneProgress) {
    assert!(progress.fits(grant(quote)), "preflight close exceeded its recovery quote");
    let mut wallet = bank.wallet.lock().unwrap();
    let spent = wallet.spent;
    let remaining = |reported: usize, total: usize, previous: usize| reported.saturating_sub(total - previous);
    let additional = RetainedCloneProgress {
        copied_items: remaining(progress.copied_items, spent.copied_items, before.copied_items),
        copied_bytes: remaining(progress.copied_bytes, spent.copied_bytes, before.copied_bytes),
        retained_capacity_bytes: remaining(progress.retained_capacity_bytes, spent.retained_capacity_bytes, before.retained_capacity_bytes),
        released_bytes: remaining(progress.released_bytes, spent.released_bytes, before.released_bytes),
    };
    assert!(additional.fits(wallet.left), "preflight close exceeded remaining original stock");
    wallet.left.maximum_items -= additional.copied_items;
    wallet.left.maximum_copy_bytes -= additional.copied_bytes;
    wallet.left.maximum_capacity_bytes -= additional.retained_capacity_bytes;
    wallet.left.maximum_release_bytes -= additional.released_bytes;
    wallet.spent = wallet.spent.checked_add(additional).unwrap();
    if wallet.release_watch == Some(additional.released_bytes) { wallet.release_watch = None; }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PreflightEnd { Commit, Cancel, CancelReady, RefuseChangedPost, RefuseChangedWorkbookPath, RefusePayoutGrant, RefusePayoutPost, RefuseRetryGrants(usize), RefuseRetirementReceipt, RefusePayoutWork }

fn run(edit: WorkbookEdit) { run_plan(edit, PreflightEnd::Commit); }

fn run_plan(edit: WorkbookEdit, end: PreflightEnd) {
    let (mut snapshot, diff, path, expected) = test_input(edit);
    let original = FixtureSource::from_owner(snapshot.clone());
    let diff = FixtureSource::from_owner(diff);
    if end == PreflightEnd::RefuseChangedPost {
        use semio_s_artifact_stdio_xml::schema::snapshot::XmlAttr;
        let root = snapshot.xml_part_mut(&path).unwrap().document.root.as_mut().unwrap();
        let XmlNode::Element { children, .. } = root else { panic!("workbook element") };
        let Some(XmlNode::Element { children: extensions, .. }) = children.last_mut() else { panic!("workbook extensions") };
        extensions.push(XmlNode::Element {
            name: "ext".into(), attrs: vec![XmlAttr { name: "uri".into(), value: "urn:semio:changed-post".into() }], children: Vec::new(),
        });
    }
    if end == PreflightEnd::RefuseChangedWorkbookPath {
        let workbook = snapshot.xml_part_mut(&path).unwrap();
        assert_eq!(workbook.path, "xl/workbook.xml");
        workbook.path = "xl/workb00k.xml".into();
    }
    let mut post = PostFixture::new(snapshot);
    let content_type_backing = matches!(edit, WorkbookEdit::ContentTypeMove | WorkbookEdit::ContentTypeRemove | WorkbookEdit::ContentTypeInsert | WorkbookEdit::ContentTypeModify).then(|| {
        let rows = &post.opc.content_types.defaults;
        (rows.as_ptr(), rows.len() - 4, rows.iter().map(|row| (row.0.clone(), (row.0.as_ptr(), row.1.as_ptr()))).collect::<std::collections::BTreeMap<_,_>>())
    });
    let relationship_backing = if matches!(edit, WorkbookEdit::RelationshipMove | WorkbookEdit::RelationshipRemove | WorkbookEdit::RelationshipModify | WorkbookEdit::RelationshipInsert) {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let fixture = &fixtures[match edit {
            WorkbookEdit::RelationshipMove => "relationshipMove",
            WorkbookEdit::RelationshipRemove => "relationshipRemove",
            WorkbookEdit::RelationshipModify => "relationshipModify",
            WorkbookEdit::RelationshipInsert => "relationshipInsert", WorkbookEdit::RelationshipOwnerRemove => "relationshipOwnerRemove",
            _ => unreachable!(),
        }];
        let owner = fixture["owner"].as_str().unwrap().to_string();
        let other_owner = fixture["otherOwner"].as_str().unwrap().to_string();
        let rows = post.opc.relationships.relationships(&owner).unwrap();
        let other = post.opc.relationships.relationships(&other_owner).unwrap().as_ptr();
        let addresses = rows.iter().map(|row| (row.id.clone(), (row.id.as_ptr(), row.rel_type.as_ptr(), row.target.as_ptr()))).collect::<std::collections::BTreeMap<_,_>>();
        let target = fixture["expectedRelationships"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_string()).collect::<Vec<_>>();
        let authored = fixture["target"].as_str().map(|target| (fixture["selected"].as_str().unwrap().to_string(), target.to_string()));
        Some((owner, other_owner, rows.as_ptr(), other, addresses, target, authored))
    } else { None };
    let owner_removal = matches!(edit, WorkbookEdit::RelationshipOwnerRemove).then(|| {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let fixture = &fixtures["relationshipOwnerRemove"];
        let owner = fixture["owner"].as_str().unwrap().to_string();
        let other_owner = fixture["otherOwner"].as_str().unwrap().to_string();
        let owners = &post.opc.relationships;
        let other = owners.relationships(&other_owner).unwrap().as_ptr();
        (owner, other_owner, owners.as_rows().as_ptr(), owners.owner_count(), other)
    });
    let owner_insertion = matches!(edit, WorkbookEdit::RelationshipOwnerInsert).then(|| {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let owners = &post.opc.relationships;
        let prior = owners.groups().map(|(key, rows)| (key.clone(), key.as_ptr(), rows.as_ptr())).collect::<Vec<_>>();
        (fixtures["relationshipOwnerInsert"].clone(), owners.as_rows().as_ptr(), prior)
    });
    let unchanged = (end!=PreflightEnd::Commit).then(|| (*post).clone());
    let untouched = post.xml_part("xl/sharedStrings.xml").unwrap().document.root.as_ref().unwrap();
    let XmlNode::Element { name, .. } = untouched else { panic!("shared strings root") };
    let untouched = name.as_ptr();
    let stock = serde_json::json!({"items": 10000000u64, "itemsPerGrant": 64, "copyBytes": 1u64 << 30, "capacityBytes": 1u64 << 30, "releaseBytes": 1u64 << 30, "depth": 256, "fuel": 1u64 << 36});
    let mut bank = Bank::from_stock(&stock, false);
    let payout_demand = semio_framework_value::retained_clone::OriginalConstructionCompletion::demand();
    match end {
        PreflightEnd::RefusePayoutWork => {
            let error = semio_framework_value::ValueError::invariant("fixture refused the metadata payout Work receipt");
            bank.wallet.lock().unwrap().payout_work_refusal = Some(PayoutWorkRefusal::new(payout_demand, error));
        }
        PreflightEnd::RefusePayoutGrant => {
            let error = semio_framework_value::ValueError::invariant("fixture refused one metadata payout grant");
            bank.wallet.lock().unwrap().grant_errors.push_back((payout_demand, error));
        }
        PreflightEnd::RefusePayoutPost | PreflightEnd::RefuseRetryGrants(_) | PreflightEnd::RefuseRetirementReceipt => {
            let mut wallet = bank.wallet.lock().unwrap();
            let error = if end == PreflightEnd::RefuseRetirementReceipt {
                let mut message = String::with_capacity(6983);
                message.push_str("fixture refused the original payout receipt");
                let release_error = semio_framework_value::ValueError::invariant("fixture refused the receipt for releasing the original refusal");
                wallet.post_release_refusal = Some((message.capacity(), release_error));
                semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, message)
            } else {
                semio_framework_value::ValueError::invariant("fixture refused one metadata payout receipt")
            };
            wallet.post_refusal = Some(PostRefusal::new(payout_demand, error));
        }
        _ => {}
    }

    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let (mut owner, _) = protocol::begin_retained_diff::<XlsxSnapshot, XlsxDiff>(grant(protocol::retained_diff_birth_demand::<XlsxSnapshot, XlsxDiff>()), &mut None).unwrap().unwrap();
    let mut preflight = native_preflight::NativePreflight::default();
    let mut terminal = None;
    let mut settled = false;
    let check_indexed_birth = end == PreflightEnd::Commit && matches!(edit, WorkbookEdit::StructuralReplacement);
    let mut checked_indexed_birth = false;
    let mut insertion_quote = WorksheetCandidateFrontier::insertion_birth_demand();
    insertion_quote.copy_bytes += size_of::<Option<bool>>();
    insertion_quote.depth += 1;
    for _ in 0..TURNS {
        if check_indexed_birth && !checked_indexed_birth && !preflight.pending()
            && owner.preflight_demand(diff.borrow(), original.borrow(), post.borrow(), BODY, WORK).unwrap() == insertion_quote
        {
            assert_eq!(owner.preflight_demand(diff.borrow(), original.borrow(), post.borrow(), 1, WORK).unwrap(), insertion_quote);
            assert_eq!(owner.preflight_work_demand(diff.borrow(), original.borrow(), post.borrow(), 1, WORK).unwrap(), WorksheetCandidateFrontier::insertion_birth_work());
            assert_eq!(owner.preflight_work_demand(diff.borrow(), original.borrow(), post.borrow(), BODY, WORK).unwrap(), WorksheetCandidateFrontier::insertion_birth_work(), "the insertion birth work quote is body independent");
            let (available_items, spent_items) = {
                let mut wallet = bank.wallet.lock().unwrap();
                let available = wallet.left.maximum_items;
                wallet.left.maximum_items = 0;
                (available, wallet.spent)
            };
            let mut item_denial_settled = false;
            for _ in 0..32 {
                let denied = preflight.advance(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), post.borrow(), &mut terminal, BODY, WORK).unwrap();
                if let NativeReceivingEffectPoll::Complete(turn) = denied {
                    assert_eq!(turn.work, 0);
                    assert!(turn.result.is_ok());
                    item_denial_settled = true;
                    break;
                }
            }
            {
                let mut wallet = bank.wallet.lock().unwrap();
                assert_eq!(wallet.spent, spent_items, "a zero item grant must not move any indexed insertion data: the flat contract admits any step once maximum_items > 0, so zero is the only item denial");
                wallet.left.maximum_items = available_items;
            }
            assert!(item_denial_settled && !preflight.pending() && terminal.is_none());
            let (available, spent) = {
                let mut wallet = bank.wallet.lock().unwrap();
                let available = wallet.left.maximum_copy_bytes;
                wallet.left.maximum_copy_bytes = insertion_quote.copy_bytes - 1;
                (available, wallet.spent)
            };
            let mut denial_settled = false;
            for _ in 0..32 {
                let denied = preflight.advance(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), post.borrow(), &mut terminal, 1, WORK).unwrap();
                if let NativeReceivingEffectPoll::Complete(turn) = denied {
                    assert!(turn.result.is_ok());
                    denial_settled = true;
                    break;
                }
            }
            {
                let mut wallet = bank.wallet.lock().unwrap();
                assert_eq!(wallet.spent, spent, "an undergrant must not move any indexed insertion data");
                wallet.left.maximum_copy_bytes = available;
            }
            assert!(denial_settled && !preflight.pending() && terminal.is_none());
            assert_eq!(owner.preflight_demand(diff.borrow(), original.borrow(), post.borrow(), 1, WORK).unwrap(), insertion_quote);
            let available_items = {
                let mut wallet = bank.wallet.lock().unwrap();
                let available = wallet.left.maximum_items;
                wallet.left.maximum_items = 2;
                available
            };
            let mut item_retry_settled = false;
            for _ in 0..32 {
                let retry = preflight.advance(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), post.borrow(), &mut terminal, BODY, WORK).unwrap();
                if let NativeReceivingEffectPoll::Complete(turn) = retry {
                    let step = turn.result.unwrap();
                    assert_eq!(step.progress().copied_items, 2);
                    item_retry_settled = true;
                    break;
                }
            }
            {
                let mut wallet = bank.wallet.lock().unwrap();
                wallet.left.maximum_items += available_items - 2;
            }
            assert!(item_retry_settled && !preflight.pending() && terminal.is_none());
            checked_indexed_birth = true;
        }
        if matches!(edit, WorkbookEdit::Calculation(_)) && !preflight.pending() {
            let demand = owner.preflight_demand(diff.borrow(), original.borrow(), post.borrow(), BODY, WORK).unwrap();
            assert!(demand.copy_bytes <= BODY, "calculation preflight exceeds its original body: {demand:?}");
        }
        let poll=preflight.advance(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), post.borrow(), &mut terminal, BODY, WORK);
        let refusal_observed = match end {
            PreflightEnd::RefusePayoutWork => poll.is_err() && bank.wallet.lock().unwrap().payout_work_refusal.is_none(),
            PreflightEnd::RefusePayoutGrant => poll.is_err() && bank.wallet.lock().unwrap().grant_errors.is_empty(),
            PreflightEnd::RefusePayoutPost | PreflightEnd::RefuseRetryGrants(_) | PreflightEnd::RefuseRetirementReceipt => {
                let refused = bank.wallet.lock().unwrap().post_refusal.is_none();
                refused && poll.is_err()
            },
            _ => false,
        };
        if !refusal_observed {
            match poll.unwrap() {
                NativeReceivingEffectPoll::Pending { .. } => {},
                NativeReceivingEffectPoll::Complete(turn) => { assert!(turn.result.is_ok(), "{edit:?} preflight: {:?}", turn.result.as_ref().err()); if terminal.is_some() { settled = true; break; } },
            }
        }
        let close_demand = if end != PreflightEnd::Commit { owner.pending_preflight_close_demand() } else { None };
        if refusal_observed || (end == PreflightEnd::Cancel && !preflight.pending() && close_demand.is_some()) {
            assert!(terminal.is_none() && !preflight.pending());
            if matches!(end, PreflightEnd::RefusePayoutPost | PreflightEnd::RefuseRetryGrants(_) | PreflightEnd::RefuseRetirementReceipt) {
                let (begin_retry, _) = WorksheetMetadataRetryDrive::default().demand(&WorksheetCaptureMetadataAction::default()).unwrap();
                assert_eq!(close_demand, Some(begin_retry), "refused receipt must select the original worksheet metadata retry");
            }
            if end == PreflightEnd::RefusePayoutWork {
                let frame = NativeReceivingEffect::<semio_framework_value::ValueError>::default();
                let refusal = semio_framework_value::ValueError::invariant("work refusal quote");
                assert_eq!(close_demand, Some(frame.payout_work_refusal_demand(&refusal)));
            }
            preflight.finish();
            if let PreflightEnd::RefuseRetryGrants(count) = end {
                let mut wallet = bank.wallet.lock().unwrap();
                for index in 0..count {
                    let error = if index > 0 && index + 1 == count {
                        let mut message = String::with_capacity(7919);
                        message.push_str("fixture refused the last retry payout grant");
                        wallet.release_watch = Some(message.capacity());
                        semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::WorkLimit, message)
                    } else {
                        semio_framework_value::ValueError::invariant("fixture refused a retry payout grant")
                    };
                    wallet.grant_errors.push_back((payout_demand, error));
                }
            }
            assert!(close_plan(&mut bank, &mut native, &mut owner));
            let wallet = bank.wallet.lock().unwrap();
            assert!(wallet.grant_errors.is_empty());
            assert!(wallet.release_watch.is_none(), "close must pay for releasing the repeated refusal's owned message");
            assert!(wallet.post_release_refusal.is_none(), "the original refusal release must receive its Post");
            drop(wallet);
            assert_eq!(&*post, unchanged.as_ref().unwrap());
            return;
        }
    }
    let expect_refusal = matches!(end, PreflightEnd::RefuseChangedPost | PreflightEnd::RefuseChangedWorkbookPath);
    assert!(expect_refusal || matches!(end, PreflightEnd::Commit | PreflightEnd::CancelReady), "fixture did not reach the requested preflight cutoff");
    if !settled {
        let demand = owner.preflight_demand(diff.borrow(), original.borrow(), post.borrow(), BODY, WORK);
        let work = owner.preflight_work_demand(diff.borrow(), original.borrow(), post.borrow(), BODY, WORK);
        panic!("central preflight stalled for {edit:?}: demand {demand:?}, offered body {BODY}, quoted Work {work:?}, offered Work {WORK}, last native Work {:?}, caller frame pending {}", preflight.last_control_work(), preflight.pending());
    }
    assert!(!check_indexed_birth || checked_indexed_birth, "fixture did not observe indexed insertion birth");
    preflight.finish();
    let (admitted, rows) = match take_preflight(&mut bank, &mut native, &mut terminal) {
        RetainedDiffPreflightStep::Admitted(_, rows) => (true, rows),
        RetainedDiffPreflightStep::Refused(_, rows) => (false, rows),
        _ => panic!("central preflight did not settle"),
    };
    let mut messages = Some(rows);
    retire(&mut bank, &mut native, &mut messages);
    assert_eq!(admitted, !expect_refusal, "{edit:?} Post admission");
    if expect_refusal || end == PreflightEnd::CancelReady {
        close_plan(&mut bank, &mut native, &mut owner);
        assert!(owner.terminal_is_empty());
        assert_eq!(&*post, unchanged.as_ref().unwrap());
        return;
    }
    let _ = post.mutable_read();
    let mut staged = native_commit::NativeCommit::default();
    let mut complete = false;
    let mut tracked = 0;
    for _ in 0..TURNS {
        if !staged.pending() && owner.commit_requires_original_birth() { birth_ok("commit Post birth", native_post::NativeCommitPost::advance_birth(&mut bank, &mut native, &mut owner, wide_grant()).unwrap()); continue; }
        if !staged.pending() && owner.commit_post_demand().is_some() {
            tracked += 1;
            let mut receipt = native_post::NativeCommitPost::new(&owner, diff.borrow(), original.borrow(), &post, BODY).unwrap();
            let mut transferred = false;
            for _ in 0..TURNS { if receipt.advance(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), &mut post).unwrap() { transferred = true; break; } }
            assert!(transferred, "physical commit Post was not transferred");
            let outcome = &receipt.outcome.as_ref().expect("transferred central commit outcome").result;
            assert!(outcome.is_ok(), "{edit:?} physical commit: {:?}", outcome.as_ref().err());
            retire(&mut bank, &mut native, &mut receipt.outcome);
            let ready = receipt.ready;
            receipt.finish();
            if ready { complete = true; break; }
        } else {
            let poll = staged.advance(&mut bank, &mut native, &mut owner, diff.borrow(), original.borrow(), &mut post, BODY).unwrap();
            let settled = matches!(poll, NativeReceivingEffectPoll::Complete(_));
            poll_ok("stage worksheet commit", poll);
            if settled && staged.ready { complete = true; break; }
        }
    }
    assert!(complete, "central commit did not settle");
    staged.finish();
    assert_eq!(post.xml_part(&path).unwrap().document, expected);
    if matches!(edit, WorkbookEdit::Calculation(_)) {
        assert_eq!(tracked, 1, "one workbook child edit requires one tracked original Post");
    }
    if let Some((backing, start, original)) = content_type_backing {
        assert_eq!(tracked, 1, "content-type edit must receive exactly one tracked original Post");
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("cases.json")).unwrap();
        let case = &fixtures[match edit {
            WorkbookEdit::ContentTypeMove => "contentTypeMove",
            WorkbookEdit::ContentTypeRemove => "contentTypeRemove",
            WorkbookEdit::ContentTypeInsert => "contentTypeInsert",
            WorkbookEdit::ContentTypeModify => "contentTypeModify",
        WorkbookEdit::RelationshipMove => "relationshipMove", WorkbookEdit::RelationshipRemove => "relationshipRemove",
        WorkbookEdit::RelationshipModify => "relationshipModify", WorkbookEdit::RelationshipInsert => "relationshipInsert", WorkbookEdit::RelationshipOwnerRemove => "relationshipOwnerRemove",
            _ => unreachable!(),
        }];
        let target = case["expectedDefaults"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect::<Vec<_>>();
        let rows = &post.opc.content_types.defaults;
        assert_eq!(rows.as_ptr() != backing, matches!(edit, WorkbookEdit::ContentTypeInsert));
        assert_eq!(rows[start..].iter().map(|row| row.0.as_str()).collect::<Vec<_>>(), target);
        for (name, value) in rows {
            let authored = [&case["insert"], &case["modify"]].into_iter().find(|row| row["name"].as_str() == Some(name.as_str()));
            if let Some(row) = authored { assert_eq!(value, row["value"].as_str().unwrap()); }
            else { assert_eq!(original[name], (name.as_ptr(), value.as_ptr())); }
        }
    }
    if let Some((owner, other_owner, backing, other, original, target, authored)) = relationship_backing {
        assert_eq!(tracked, 1, "relationship edit must receive exactly one tracked original Post");
        let rows = post.opc.relationships.relationships(&owner).unwrap();
        assert_eq!(rows.as_ptr() != backing, matches!(edit, WorkbookEdit::RelationshipInsert));
        assert_eq!(rows.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), target);
        for row in rows {
            if let Some((id, target)) = &authored {
                if row.id == *id {
                    assert_eq!(&row.target, target);
                    if let Some((original_id, original_type, _)) = original.get(id) {
                        assert_eq!((*original_id, *original_type), (row.id.as_ptr(), row.rel_type.as_ptr()));
                    }
                    continue;
                }
            }
            assert_eq!(original[&row.id], (row.id.as_ptr(), row.rel_type.as_ptr(), row.target.as_ptr()));
        }
        assert_eq!(post.opc.relationships.relationships(&other_owner).unwrap().as_ptr(), other);
    }
    if let Some((owner, other_owner, backing, count, other)) = owner_removal {
        assert_eq!(tracked, 1, "an owner removal must receive exactly one tracked original Post");
        let owners = &post.opc.relationships;
        assert!(owners.relationships(&owner).is_none());
        assert_eq!(owners.owner_count(), count - 1);
        assert_eq!(owners.as_rows().as_ptr(), backing);
        assert_eq!(owners.relationships(&other_owner).unwrap().as_ptr(), other);
    }
    if let Some((fixture, backing, prior)) = owner_insertion {
        use semio_s_artifact_stdio_zip::opc::OpcTargetMode;
        assert_eq!(tracked, 1, "an owner insertion must receive exactly one tracked original Post");
        let owners = &post.opc.relationships;
        assert_eq!(owners.owner_count(), prior.len() + 1);
        assert_ne!(owners.as_rows().as_ptr(), backing);
        for (old, key, rows) in prior {
            let (retained_key, retained_rows) = owners.groups().find(|(owner, _)| owner.as_str() == old.as_str()).unwrap();
            assert_eq!((retained_key.as_ptr(), retained_rows.as_ptr()), (key, rows));
        }
        let rows = owners.relationships(fixture["owner"].as_str().unwrap()).unwrap();
        let authored = fixture["relationships"].as_array().unwrap();
        assert_eq!(rows.len(), authored.len());
        for (row, value) in rows.iter().zip(authored) {
            assert_eq!(Some(row.id.as_str()), value["id"].as_str());
            assert_eq!(Some(row.rel_type.as_str()), value["type"].as_str());
            assert_eq!(Some(row.target.as_str()), value["target"].as_str());
            assert_eq!(Some(row.target_mode == OpcTargetMode::External), value["external"].as_bool());
        }
    }
    let XmlNode::Element { name, .. } = post.xml_part("xl/sharedStrings.xml").unwrap().document.root.as_ref().unwrap() else { panic!("shared strings root") };
    assert_eq!(name.as_ptr(), untouched);
    close_plan(&mut bank, &mut native, &mut owner);
    assert!(owner.terminal_is_empty());
}

#[test] fn central_owner_replaces_one_cell_with_original_receipt() { run(WorkbookEdit::StructuralReplacement); }
#[test] fn central_owner_deletes_one_cell_and_updates_implicit_successor() { run(WorkbookEdit::Compound); }

#[test] fn central_owner_restores_cell_and_unanchors_implicit_successor() { run(WorkbookEdit::CompoundRestore); }
#[test] fn central_owner_replaces_implicit_cell_whole() { run(WorkbookEdit::WholeCell("wholeCell")); }
#[test] fn central_owner_replaces_implicit_cell_with_boolean() { run(WorkbookEdit::WholeCell("wholeBoolean")); }
#[test] fn central_owner_clears_implicit_styled_cell() { run(WorkbookEdit::WholeCell("wholeStyledEmpty")); }
#[test] fn central_owner_moves_content_type_with_original_post() { run(WorkbookEdit::ContentTypeMove); }
#[test] fn central_owner_removes_content_type_with_original_post() { run(WorkbookEdit::ContentTypeRemove); }
#[test] fn central_owner_inserts_content_type_with_funded_growth() { run(WorkbookEdit::ContentTypeInsert); }
#[test] fn central_owner_modifies_content_type_with_original_post() { run(WorkbookEdit::ContentTypeModify); }
#[test] fn central_owner_moves_relationship_with_original_post() { run(WorkbookEdit::RelationshipMove); }
#[test] fn central_owner_removes_relationship_with_original_post() { run(WorkbookEdit::RelationshipRemove); }
#[test] fn central_owner_modifies_relationship_with_original_post() { run(WorkbookEdit::RelationshipModify); }
#[test] fn central_owner_inserts_relationship_with_funded_growth() { run(WorkbookEdit::RelationshipInsert); }
#[test] fn central_owner_removes_relationship_owner_with_original_post() { run(WorkbookEdit::RelationshipOwnerRemove); }
#[test] fn central_owner_inserts_relationship_owner_with_funded_growth() { run(WorkbookEdit::RelationshipOwnerInsert); }
#[test] fn root_dispatch_distinguishes_workbook_children_from_worksheet_edits() {
    use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::diff::retained_root::{root_shape, RootShape};
    for case in ["insert", "replace", "remove", "replace-prefixed"] {
        let (_, diff, _, _) = test_input(WorkbookEdit::Calculation(case));
        assert_eq!(root_shape(&diff), RootShape::WorkbookCandidate, "{case}");
    }
    for edit in [WorkbookEdit::Compound, WorkbookEdit::WholeCell("wholeCell")] {
        let (_, diff, _, _) = test_input(edit);
        assert_eq!(root_shape(&diff), RootShape::WorksheetCandidate, "{edit:?}");
    }
}

#[test] fn central_owner_commits_calculation_child_changes() {
    for case in ["insert", "replace", "remove", "replace-prefixed"] { run(WorkbookEdit::Calculation(case)); }
}
#[test] fn central_owner_cancels_admitted_calculation_child_changes() {
    for case in ["insert", "replace", "remove", "replace-prefixed"] { run_plan(WorkbookEdit::Calculation(case), PreflightEnd::CancelReady); }
}
#[test] fn workbook_physical_backing_releases_each_partial_seed() {
    use semio_framework_value::{RetainedAllocationEffect, RetainedWorkOutcome, ValueError};
    use semio_framework_value::retained_clone::{OriginalEffectReply, RetainedCursorRelease};
    use semio_s_artifact_stdio_xlsx_base_workbook_physical_commit::{workbook_physical_backing, WorkbookPhysicalCommit};

    fn funded_turn(
        bank: &mut Bank, native: &mut NativeDecodeControl<'_>, demand: RetirementDemand,
        mut action: impl FnMut(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>,
    ) -> RetainedCloneProgress {
        let mut frame = NativeReceivingEffect::<ValueError>::default();
        for _ in 0..TURNS {
            let poll = bank.run(native, |control| control.receive_effect(demand, 1, &mut frame, |_, effect| {
                let before = effect.performed_work();
                let result = action(effect);
                RetainedWorkOutcome { result, work: effect.performed_work() - before }
            })).unwrap();
            if let NativeReceivingEffectPoll::Complete(turn) = poll { return turn.result.unwrap().progress(); }
        }
        panic!("workbook backing effect did not settle");
    }

    let stock = serde_json::json!({"items": 1_000_000, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let stages = WorkbookPhysicalCommit::seed_template().part_count() + 2;
    let terminal = || unsafe { RetainedCursorRelease::native(WorkbookPhysicalCommit::terminal_is_empty) };
    let mut maximum_copy = 0;
    for cut in 0..=stages {
        let mut backing = workbook_physical_backing();
        let mut accounted = RetainedCloneProgress::default();
        for _ in 0..cut {
            let demand = backing.birth_demand().unwrap();
            maximum_copy = maximum_copy.max(demand.copy_bytes);
            assert!(demand.copy_bytes <= BODY, "workbook native vacancy exceeds caller body at cutoff {cut}: {demand:?}");
            let progress = funded_turn(&mut bank, &mut native, demand, |effect| {
                let mut answer = None;
                drop(backing.birth_into(effect, OriginalEffectReply::borrow(&mut answer)?)?);
                answer.ok_or_else(|| ValueError::invariant("workbook backing birth must report on its original turn"))?
            });
            accounted = accounted.checked_add(progress).unwrap();
        }
        assert_eq!(backing.initialized(), cut == stages);
        assert!(backing.get().is_none_or(WorkbookPhysicalCommit::terminal_is_empty));
        for _ in 0..4 {
            if backing.terminal_is_empty() { break; }
            let demand = backing.release_demand(Some(&terminal())).unwrap();
            let progress = funded_turn(&mut bank, &mut native, demand, |effect| {
                let mut answer = None;
                drop(backing.release_into(Some(terminal()), effect, OriginalEffectReply::borrow(&mut answer)?)?);
                answer.ok_or_else(|| ValueError::invariant("workbook backing release must report on its original turn"))?
            });
            accounted = accounted.checked_add(progress).unwrap();
        }
        assert!(backing.terminal_is_empty(), "workbook backing did not retire at cutoff {cut}");
        let bytes = if cut >= 2 { size_of::<WorkbookPhysicalCommit>() } else { 0 };
        assert_eq!((accounted.retained_capacity_bytes, accounted.released_bytes), (bytes, bytes), "cutoff {cut}");
    }
    eprintln!("workbook physical owner {} bytes, maximum native birth copy {} bytes across {stages} stages", size_of::<WorkbookPhysicalCommit>(), maximum_copy);
}

#[test] fn central_owner_refuses_workbook_post_with_changed_nested_extension() {
    run_plan(WorkbookEdit::Calculation("insert"), PreflightEnd::RefuseChangedPost);
}

#[test] fn central_owner_refuses_workbook_post_with_changed_part_path() {
    run_plan(WorkbookEdit::Calculation("insert"), PreflightEnd::RefuseChangedWorkbookPath);
}

#[test] fn workbook_candidate_vacant_seed_has_bounded_fields() {
    let template = WorksheetCandidateFrontier::seed_template();
    let mut vacant = std::mem::MaybeUninit::uninit();
    for index in 0..template.part_count() {
        let bytes = unsafe { template.part_size(&mut vacant, index) }.expect("candidate vacancy part");
        assert!(bytes < BODY, "candidate vacancy part {index} copies {bytes} bytes");
        assert!(unsafe { template.write_part(&mut vacant, index) });
    }
    assert!(unsafe { vacant.assume_init() }.terminal_is_empty());
}

#[test] fn central_owner_commits_empty_diff() { run(WorkbookEdit::Empty); }

#[test] fn central_owner_cancels_pending_native_preflight_without_publishing() { run_plan(WorkbookEdit::Compound, PreflightEnd::Cancel); }

#[test] fn central_owner_recovers_metadata_grant_refusal_without_publishing() { run_plan(WorkbookEdit::Compound, PreflightEnd::RefusePayoutGrant); }
#[test] fn central_owner_recovers_metadata_post_refusal_without_publishing() { run_plan(WorkbookEdit::Compound, PreflightEnd::RefusePayoutPost); }
#[test] fn central_owner_recovers_metadata_retry_grant_refusal_without_publishing() { run_plan(WorkbookEdit::Compound, PreflightEnd::RefuseRetryGrants(1)); }
#[test] fn central_owner_retires_repeated_metadata_retry_grant_refusals() { run_plan(WorkbookEdit::Compound, PreflightEnd::RefuseRetryGrants(3)); }
#[test] fn central_owner_recovers_receipt_refusal_after_releasing_metadata_payout_refusal() { run_plan(WorkbookEdit::Compound, PreflightEnd::RefuseRetirementReceipt); }

#[test] fn central_owner_recovers_metadata_payout_work_refusal_without_publishing() { run_plan(WorkbookEdit::Compound, PreflightEnd::RefusePayoutWork); }
