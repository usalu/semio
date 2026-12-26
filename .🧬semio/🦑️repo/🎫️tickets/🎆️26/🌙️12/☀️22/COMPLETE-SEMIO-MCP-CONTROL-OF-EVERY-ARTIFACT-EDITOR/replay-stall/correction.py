#!/usr/bin/env python3
"""🩹️ A history replacement's receiver is born behind its own funded allocation, and a step no whole grant can fund is refused by name.

Usage: correction.py --root <tree> [--check]
"""
import argparse
import pathlib

STORE = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/"
BIN = STORE + "🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🧳️receiving/🔢️binary/🦀️.rs"
ENGINE = STORE + "⚙️engine/🔭️derived-replay/🔁️replacement/🦀️.rs"
PREVIEW = STORE + "⚙️engine/🔭️derived-replay/🔭️history-preview/🦀️.rs"
OUTER = STORE + "⚙️engine/📥️lifted/🏪️store/🦀️.rs"
TYPES = STORE + "🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs"
LAW = STORE + "🧪️tests/🧪️supersede-replay/↩️retraction-and-bounded-history-read-laws/🦀️.rs"
CORPUS = STORE + "🧪️tests/🧫️fixtures/🧫️supersede-replay/🔣️.json"

RELEASE = """
 /// ♻️ Returns the terminal cursor's own allocation without running the drop of an owner that already closed.
 fn release_cursor(&mut self){if let Some(cursor)=self.cursor.take(){let raw=Box::into_raw(cursor).cast::<ManuallyDrop<M::Receiving>>();drop(unsafe{Box::from_raw(raw)});}}
"""

EDITS = [
    (BIN, "cursor:ManuallyDrop<Option<M::Receiving>>,", "cursor:ManuallyDrop<Option<Box<M::Receiving>>>,", 1),
    (BIN, "Phase::Admit=>RetirementDemand{depth:1,..Default::default()},", "Phase::Admit=>RetirementDemand{copy_bytes:size_of::<M::Receiving>(),capacity_bytes:size_of::<M::Receiving>(),depth:1,..Default::default()},", 1),
    (BIN, "close_header::<Option<M::Receiving>>()", "RetirementDemand{release_bytes:size_of::<M::Receiving>(),depth:1,..Default::default()}", 2),
    (BIN, "match turn.result?{Some((cursor,p))=>{*self.cursor=Some(cursor);self.phase=Phase::Receive;p},", "match turn.result?{Some((cursor,mut p))=>{*self.cursor=Some(Box::new(cursor));p.copied_bytes+=d.copy_bytes;p.retained_capacity_bytes+=d.capacity_bytes;self.phase=Phase::Receive;p},", 1),
    (BIN, "if cursor.terminal_is_empty(){if let Some(cursor)=self.cursor.take(){std::mem::forget(cursor);}self.phase=Phase::Authority;unit()}", "if cursor.terminal_is_empty(){self.release_cursor();self.phase=Phase::Authority;RetainedCloneProgress{released_bytes:d.release_bytes,..unit()}}", 1),
    (BIN, "if cursor.terminal_is_empty(){if let Some(cursor)=self.cursor.take(){std::mem::forget(cursor);}return Ok(unit());}", "if cursor.terminal_is_empty(){self.release_cursor();return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,released_bytes:d.release_bytes,..Default::default()}));}", 1),
    (BIN, " pub fn ready(&self)->bool{!self.taking_owned&&", RELEASE.lstrip("\n") + " pub fn ready(&self)->bool{!self.taking_owned&&", 1),
    (ENGINE, "/// 🧹️ Closes one frontier of a replaced operation's owners", '''/// 🚧️ The code a history step refuses with when its next replacement step demands more than the whole grant.
pub const HISTORY_STEP_DEMAND_REFUSAL:&str="history.step-demand-above-grant";

/// 🚧️ Refuses by name a replacement step no whole grant can fund; a grant's spent rest is never judged here, only the grant a step is entered with.
pub(crate) fn refuse_above_grant<M>(receiving:&OriginalReplacementReceiving<M>,wire:Option<&ArtifactOperationWire<M>>,selected:bool,grant:RetainedCloneGrant)->Result<(),VcsError>where M:Sync+'static{
 let Some(wire)=wire else{return Ok(())};if !selected||receiving.ready(){return Ok(())}
 let demand=receiving.demands(wire,grant.maximum_copy_bytes.min(4096)).map_err(VcsError::InverseRefused)?;if retained_clone_grant_admits(grant,demand){return Ok(())}
 Err(VcsError::InverseRefused(ValueError::new(ValueRefusalKind::OwnershipLimit,format!("{HISTORY_STEP_DEMAND_REFUSAL}: demand {demand:?} above grant {grant:?}"))))
}

/// 🧹️ Closes one frontier of a replaced operation's owners''', 1),
    (ENGINE, " /// 🌱️ Binds operation `coordinate` to its selected replacement", ''' /// 🚧️ Judges a report's next replacement step against the whole grant its turn is entered with.
 pub fn refuse_unfundable_report(&self,owner:&ArtifactDerivedReplay<P,M>,grant:RetainedCloneGrant)->Result<(),VcsError>{
  refuse_above_grant(&owner.replacement,self.log.operation_wire.as_ref(),owner.replacement_operation.is_some()&&owner.replacement_phase==2,grant)
 }

 /// 🌱️ Binds operation `coordinate` to its selected replacement''', 1),
    (PREVIEW, "let turn=self.advance_replacement(&mut replaced!(preview),0,retirement_grant,control,maximum_work)?;", "refuse_above_grant(&preview.replacement.receiving,self.log.operation_wire.as_ref(),preview.replacement.operation.is_some()&&preview.replacement.phase==2,retirement_grant)?;\n                let turn=self.advance_replacement(&mut replaced!(preview),0,retirement_grant,control,maximum_work)?;", 1),
    (OUTER, "        const UNIT_WORK: u64 = 1024;\n", "        self.derived().refuse_unfundable_report(owner,grant)?;\n        const UNIT_WORK: u64 = 1024;\n", 1),
    (TYPES, "        drive_hydration_retirement(&mut self.active, cx, grant)\n", '''        let asked = self.active.as_ref().map(|owner| semio_os_store_read::artifact_retirement_box_demands(owner, grant.maximum_copy_bytes));
        let whole = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant };
        if let Some(Ok(demand)) = &asked {
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(whole, *demand) {
                *self.original_failure = Some(ValueError::new(ValueRefusalKind::OwnershipLimit, format!("hydration.retirement-demand-above-grant: demand {demand:?} above grant {whole:?}")).into());
                return Err(MemberOpenDiagnostic::Initialization);
            }
        }
        drive_hydration_retirement(&mut self.active, cx, grant).map_err(|diagnostic| {
            if self.original_failure.is_none() {
                *self.original_failure = Some(ValueError::new(ValueRefusalKind::InvariantViolated, format!("hydration.retirement-stalled: a step performed nothing, demand {asked:?}")).into());
            }
            diagnostic
        })
''', 1),
    (TYPES, "    semio_framework_os_store_member_open::record_member_step_performed(cx, progress, performed)?;\n    Ok(true)\n}", '''    semio_framework_os_store_member_open::record_member_step_performed(cx, progress, performed)?;
    let idle = |owner: &Box<dyn ErasedSnapshotRetirement>| !owner.terminal_is_empty() && owner.next_demand(grant.maximum_copy_bytes).is_ok_and(|demand| demand == Default::default());
    if progress == RetainedCloneProgress::default() && performed == 0 && active.as_ref().is_some_and(idle) {
        return Err(MemberOpenDiagnostic::Initialization);
    }
    Ok(true)
}''', 1),
    (LAW, "//#endregion 🧪️RetractionLaws\n", '''//#endregion 🧪️RetractionLaws

/// 🚧️ A replacement whose next step demands more than the whole grant is refused by name on every path of the fixture, never answered pending for ever.
#[semio_framework_async_macros::async_test]
async fn a_history_step_no_grant_can_fund_is_refused_by_name() {
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧫️supersede-replay/🔣️.json")).unwrap();
    let law = &corpus["boundedHistoryRead"];
    let mut store = demo_store("unfundable-history-read", Some(law["initial"]["n"].as_i64().unwrap() as i32)).await;
    for edit in law["edits"].as_array().unwrap() {
        apply(&mut store, edit.as_array().unwrap().iter().map(|op| DemoMutation::from_value(op.clone().into()).unwrap()).collect()).await;
    }
    let ids = store.mutation_ops().unwrap();
    let id_of = |position: &serde_json::Value| ids.iter().find(|op| op.position == position["edit"].as_u64().unwrap() as usize && op.op_index == position["op"].as_u64().unwrap() as u32).unwrap().mutation_id.clone();
    let accepted: protocol::HistoryInputDrafts = law["accepted"].as_array().unwrap().iter().map(|input| (id_of(input), draft(Some(DemoMutation::from_value(input["replacement"].clone().into()).unwrap())))).collect();
    let grant = RetainedCloneGrant { maximum_copy_bytes: law["unfundableCopyBytes"].as_u64().unwrap() as usize, ..fixture_planning_policy() };
    for path in law["unfundablePaths"].as_array().unwrap() {
        let path = path.as_str().unwrap();
        let mut preview = (path == "historyPreview").then(|| store.begin_derived_history_preview(id_of(&law["target"]), accepted.clone()).unwrap());
        let mut report = (path == "reportReplay").then(|| store.begin_derived_report_replay(accepted.clone(), None).unwrap());
        assert!(preview.is_some() != report.is_some(), "unknown path {path}");
        let mut receiving = semio_os_store_testing_prelude::FixtureStoreReceiving::new(semio_framework_value::testing::physical_test_close_grant());
        let mut refusal = None;
        for _ in 0..10_000 {
            let step = receiving.receive_with_work(|control| match (preview.as_mut(), report.as_mut()) {
                (Some(preview), _) => store.step_derived_history_preview(preview, grant, control, 64, &mut || false),
                (None, Some(report)) => store.step_derived_report_replay(report, grant, control, 64, &mut || false),
                (None, None) => unreachable!("one path is selected"),
            });
            match step {
                Err(error) => {
                    refusal = Some(format!("{error:?}"));
                    break;
                }
                Ok(step) => assert!(!matches!(step, ReplayStep::Finished(_)), "{path}: an unfundable replacement never finishes"),
            }
        }
        let refusal = refusal.unwrap_or_else(|| panic!("{path}: an unfundable step is refused, not answered pending for ever"));
        assert!(refusal.contains(law["unfundableRefusal"].as_str().unwrap()), "{path}: {refusal}");
        std::mem::forget(preview);
        std::mem::forget(report);
        std::mem::forget(receiving);
    }
    std::mem::forget(store);
}
''', 1),
    (CORPUS, '"boundedHistoryRead": {', '"boundedHistoryRead": {\n    "unfundableCopyBytes": 4096,\n    "unfundablePaths": ["historyPreview", "reportReplay"],\n    "unfundableRefusal": "history.step-demand-above-grant",', 1),
    (PREVIEW, '''    pub fn step_derived_report_replay_in_order(&mut self, owner: &mut ArtifactDerivedReplay<P, Mutation>, order:Option<&semio_os_vcs::HistoryPageStack<semio_os_vcs::ArtifactHistoryKey>>,retirement_grant:RetainedCloneGrant, control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, maximum_work:u64, deadline: &mut dyn FnMut() -> bool) -> Result<ReplayStep, VcsError> {
''', '''    pub fn step_derived_report_replay_in_order(&mut self, owner: &mut ArtifactDerivedReplay<P, Mutation>, order:Option<&semio_os_vcs::HistoryPageStack<semio_os_vcs::ArtifactHistoryKey>>,retirement_grant:RetainedCloneGrant, control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, maximum_work:u64, deadline: &mut dyn FnMut() -> bool) -> Result<ReplayStep, VcsError> {
        self.refuse_unfundable_report(owner,retirement_grant)?;
        self.report_replay_step(owner,order,retirement_grant,control,maximum_work,deadline)
    }

    /// ⏭️ Spends the rest of a grant whose whole was judged when the turn was entered.
    pub fn continue_derived_report_replay(&mut self, owner: &mut ArtifactDerivedReplay<P, Mutation>, rest:RetainedCloneGrant, control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, maximum_work:u64, deadline: &mut dyn FnMut() -> bool) -> Result<ReplayStep, VcsError> {
        self.report_replay_step(owner,None,rest,control,maximum_work,deadline)
    }

    fn report_replay_step(&mut self, owner: &mut ArtifactDerivedReplay<P, Mutation>, order:Option<&semio_os_vcs::HistoryPageStack<semio_os_vcs::ArtifactHistoryKey>>,retirement_grant:RetainedCloneGrant, control:&mut semio_framework_value_native_owned::native_decoding::NativeDecodeControl<'_>, maximum_work:u64, deadline: &mut dyn FnMut() -> bool) -> Result<ReplayStep, VcsError> {
''', 1),
    (OUTER, "let step=self.step_derived_report_replay(owner,remaining,control,work_left,deadline);", "let step=self.derived_mut().continue_derived_report_replay(owner,remaining,control,work_left,deadline);", 1),
]

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
parser.add_argument("--check", action="store_true")
arguments = parser.parse_args()
texts = {}
for name, old, new, count in EDITS:
    path = pathlib.Path(arguments.root) / name
    text = texts.get(path) or path.read_text()
    if new not in text:
        assert text.count(old) == count, (name[-90:], old[:70], text.count(old))
        text = text.replace(old, new)
    texts[path] = text
if not arguments.check:
    for path, text in texts.items():
        path.write_text(text)
print("checked" if arguments.check else "applied")
