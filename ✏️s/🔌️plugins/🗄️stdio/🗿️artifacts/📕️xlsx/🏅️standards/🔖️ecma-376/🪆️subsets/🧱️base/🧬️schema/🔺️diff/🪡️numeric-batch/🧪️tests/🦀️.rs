//! 🧪️ Original Source denial, retry and private-post rollback law.

#[path = "../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🛬️decode/🏭️construction/🧪️tests/source-bank.rs"]
pub(crate) mod source_bank;

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError, native_decoding::{NativeDecodeControl, NativeDecodeRetirementRecipient, NativeReceivingEffect, NativeReceivingEffectPoll}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_s_artifact_stdio_xml_snapshot_document::snapshot::XmlNode;
use semio_s_artifact_stdio_xlsx_base_numeric_batch::{NumericJournal, NumericTextLocation, NumericTextSwap};
use semio_s_artifact_stdio_xlsx_base_worksheet_root::WorksheetChildrenStorage;
use source_bank::Bank;

#[derive(Clone, semio_framework_value::RetireOwned)]
pub(crate) struct Sheet { pub(crate) root: XmlNode }

impl WorksheetChildrenStorage for Sheet {
    fn worksheet_root(&self, part: usize) -> Option<&XmlNode> { (part == 0).then_some(&self.root) }
    fn worksheet_root_mut(&mut self, part: usize) -> Option<&mut XmlNode> { (part == 0).then_some(&mut self.root) }
}

pub(crate) fn element(name: &str, children: Vec<XmlNode>) -> XmlNode { XmlNode::Element { name: name.into(), attrs: Vec::new(), children } }
pub(crate) fn leaf(root: &XmlNode, path: [usize; 5]) -> &XmlNode {
    let mut at = root;
    for index in path { let XmlNode::Element { children, .. } = at else { panic!("expected element") }; at = &children[index]; }
    at
}
fn value(sheet: &Sheet, index: usize) -> &str {
    let XmlNode::Text { text } = leaf(&sheet.root, [0, 0, index, 0, 0]) else { panic!("expected text") };
    text
}
fn assert_post(sheet: &Sheet, expected: &serde_json::Value) {
    for i in 0..3 { assert_eq!(value(sheet, i), expected[i].as_str().unwrap()); }
}

pub(crate) fn turn(bank: &mut Bank, native: &mut NativeDecodeControl<'_>, demand: RetirementDemand, work: u64, mut action: impl FnMut(&mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError>) -> RetainedCloneProgress {
    let mut frame = NativeReceivingEffect::<ValueError>::default();
    for _ in 0..10_000 {
        let poll = bank.run(native, |control| control.receive_effect(demand, work, &mut frame, |_, effect| {
            let before = effect.performed_work();
            let result = action(effect).map(RetainedCloneStep::Complete);
            RetainedWorkOutcome { result, work: effect.performed_work() - before }
        })).unwrap();
        if let NativeReceivingEffectPoll::Complete(done) = poll { return done.result.unwrap().progress(); }
    }
    panic!("numeric journal native turn did not settle")
}

#[test]
fn original_source_denial_retry_and_reverse_cancel_restore_private_post() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("journal.json")).unwrap();
    let old = fixture["original"].as_array().unwrap();
    let new = fixture["replacement"].as_array().unwrap();
    let cells = old.iter().map(|value| element("c", vec![element("v", vec![XmlNode::Text { text: value.as_str().unwrap().into() }])])).collect();
    let sheet = Sheet { root: element("worksheet", vec![element("sheetData", vec![element("row", cells)])]) };
    let original = FixtureSource::from_owner(sheet.clone());
    let mut post = sheet;
    let stock = serde_json::json!({"items": 1000000, "copyBytes": 1 << 26, "capacityBytes": 1 << 26, "releaseBytes": 1 << 26, "depth": 128, "fuel": 1 << 24});
    let mut bank = Bank::from_stock(&stock, false);
    let mut foreign = Bank::from_stock(&stock, false);
    let mut observer = |_| true;
    let mut recipient = NativeDecodeRetirementRecipient::new();
    let mut native = NativeDecodeControl::new(1 << 24, &mut observer);
    native.install_retirement_recipient(&mut recipient).unwrap();
    let mut owners: [Option<NumericTextSwap>; 3] = [None, None, None];
    let mut staged: [Option<String>; 3] = std::array::from_fn(|i| Some(new[i].as_str().unwrap().into()));
    let turns = fixture["turns"].as_array().unwrap();
    let mut journal = NumericJournal::new(3).unwrap();
    let reserve = journal.reserve_demand().unwrap();
    let denied = turn(&mut bank, &mut native, reserve, 1, |effect| journal.reserve(effect).result.map(Option::unwrap_or_default));
    assert_eq!(denied, RetainedCloneProgress::default());
    assert_eq!(journal.capacity(), 0);
    turn(&mut bank, &mut native, reserve, 2, |effect| journal.reserve(effect).result.map(Option::unwrap_or_default));
    assert!(journal.capacity() >= 3);
    for i in 0..3 {
        let location = NumericTextLocation { part: 0, path: [0, 0, i, 0, 0] };
        let source = original.borrow().project(i, |sheet| leaf(&sheet.root, location.path));
        let demand = NumericTextSwap::receive_demand();
        let work = NumericTextSwap::receive_work_demand(source).unwrap();
        let short = turn(&mut bank, &mut native, demand, work - 1, |effect| NumericTextSwap::receive(original.borrow(), source, &mut post, location, &mut staged[i], &mut owners[i], effect).result.map(Option::unwrap_or_default));
        assert_eq!(short, RetainedCloneProgress::default());
        assert!(owners[i].is_none() && staged[i].is_some());
        assert_post(&post, &turns[0]["post"]);
        turn(&mut bank, &mut native, demand, work, |effect| NumericTextSwap::receive(original.borrow(), source, &mut post, location, &mut staged[i], &mut owners[i], effect).result.map(Option::unwrap_or_default));
        assert!(owners[i].is_some() && staged[i].is_none());
        turn(&mut bank, &mut native, NumericJournal::push_demand(), 1, |effect| journal.push(&mut owners[i], effect).result.map(Option::unwrap_or_default));
        assert!(owners[i].is_none());
    }
    let location = NumericTextLocation { part: 0, path: [0, 0, 0, 0, 0] };
    let source = original.borrow().project(0, |sheet| leaf(&sheet.root, location.path));
    let mut refused = false;
    turn(&mut foreign, &mut native, NumericTextSwap::swap_demand(), 15, |effect| {
        let result = journal.entry_mut(0).unwrap().set_applied(true, original.borrow(), source, &mut post, effect).result;
        refused = result.is_err();
        Ok(RetainedCloneProgress::default())
    });
    assert!(refused);
    assert_post(&post, &turns[1]["post"]);
    for i in 0..2 {
        let location = NumericTextLocation { part: 0, path: [0, 0, i, 0, 0] };
        let source = original.borrow().project(i, |sheet| leaf(&sheet.root, location.path));
        turn(&mut bank, &mut native, NumericTextSwap::swap_demand(), 15, |effect| journal.entry_mut(i).unwrap().set_applied(true, original.borrow(), source, &mut post, effect).result.map(Option::unwrap_or_default));
        assert_eq!(value(&post, i), new[i].as_str().unwrap());
        assert_post(&post, &turns[i + 2]["post"]);
    }
    for i in (0..2).rev() {
        let location = NumericTextLocation { part: 0, path: [0, 0, i, 0, 0] };
        let source = original.borrow().project(i, |sheet| leaf(&sheet.root, location.path));
        turn(&mut bank, &mut native, NumericTextSwap::swap_demand(), 15, |effect| journal.entry_mut(i).unwrap().set_applied(false, original.borrow(), source, &mut post, effect).result.map(Option::unwrap_or_default));
        assert_eq!(value(&post, i), old[i].as_str().unwrap());
        assert_post(&post, &turns[5 - i]["post"]);
    }
    for i in (0..3).rev() {
        let location = NumericTextLocation { part: 0, path: [0, 0, i, 0, 0] };
        let source = original.borrow().project(i, |sheet| leaf(&sheet.root, location.path));
        turn(&mut bank, &mut native, NumericJournal::pop_demand(), 1, |effect| journal.pop(&mut owners[i], effect).result.map(Option::unwrap_or_default));
        turn(&mut bank, &mut native, NumericTextSwap::receive_demand(), 15, |effect| NumericTextSwap::handback(&mut owners[i], original.borrow(), source, &mut post, &mut staged[i], effect).result.map(Option::unwrap_or_default));
        assert!(owners[i].is_none() && staged[i].is_some());
    }
    let close = journal.close_demand().unwrap();
    turn(&mut bank, &mut native, close, 1, |effect| journal.close(effect).result.map(Option::unwrap_or_default));
    assert_eq!(journal.capacity(), 0);
}
