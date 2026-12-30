from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
BASE=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔁️transfer")
SOURCE=BASE/"import-cursor.rs"
TEST=BASE/"🧪️tests/🔬️unit/🦀️.rs"
anchor="    /// 🔢️ Borrows the curated count predecessor as ordinal zero of the same original authority.\n"
addition=r'''    /// 🪙️ Moves a uniquely returned original pair only while its exact input owners still match.
    pub fn handoff_returned(
        pair: &mut Option<Self>, output: &mut Option<(semio_s_artifact_sourcing_curation_operations::mutations::SourcingMutation, semio_s_artifact_sourcing_curation_operations::mutations::SourcingMutation)>,
        owner: &StockAvailabilityIntentOwner, rows: &StockCsvRows, identity: &StockIdentityHandoff, lookup: &StockIdentityLookup,
        csv: semio_framework_value::retained_clone::RetainedCloneRef<'_, String>,
        snapshot: semio_framework_value::retained_clone::RetainedCloneRef<'_, semio_s_artifact_sourcing_curation_domain::CurationSnapshot>,
        stock: semio_framework_value::retained_clone::RetainedCloneRef<'_, Vec<semio_s_artifact_sourcing_curation_domain::ObjectKindExtra>>,
        effect: &mut semio_framework_value::RetainedAllocationEffect<'_>,
    ) -> Result<Option<semio_framework_value::RetainedCloneProgress>, semio_framework_value::ValueError> {
        use semio_framework_value::{RetainedCloneProgress, RetirementDemand, ValueError};
        let source = pair.as_ref().ok_or_else(|| ValueError::invariant("stock returned pair is absent"))?;
        if output.is_some() || owner.origin != Some(source.origin) || owner.get_for_snapshot(rows, identity, lookup, csv, snapshot, stock) != Some(source.intent) {
            return Err(ValueError::invariant("stock returned pair changed its original input owners"));
        }
        let bytes = std::mem::size_of::<Option<Self>>() + std::mem::size_of_val(output);
        let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
        let work = demand.step_work();
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(None); }
        let original = pair.take().expect("verified returned pair");
        *output = Some((original.reduction, original.availability));
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))
    }

'''
old="            assert!(pair_source.terminal_is_empty()); original_effect_driver::retire(returned.take().unwrap(), &mut bank); original_effect_driver::close_source(foreign_pair, &mut bank);"
new=r'''            assert!(pair_source.terminal_is_empty());
            let mut leaves = None;
            let denied_handoff = bank.run_outcome(denied, 16384, |effect| { let before=effect.performed_work(); let result=StockOrderedMutationPair::handoff_returned(&mut returned,&mut leaves,&intent,&rows,&handoff,&lookup,csv.borrow(),stock.borrow(),stock.borrow().project(0,|snapshot| &snapshot.stock_extra),effect); RetainedWorkOutcome { result, work:effect.performed_work()-before } });
            assert!(denied_handoff.result.unwrap().is_none()); let _=bank.take_admitted(); bank.post(RetainedCloneProgress::default(),denied,(0,0)); assert!(returned.is_some() && leaves.is_none());
            let foreign_handoff = bank.run_outcome(grant, 16384, |effect| { let before=effect.performed_work(); let result=StockOrderedMutationPair::handoff_returned(&mut returned,&mut leaves,&intent,&rows,&handoff,&lookup,csv.borrow(),foreign_snapshot.borrow(),stock.borrow().project(0,|snapshot| &snapshot.stock_extra),effect); RetainedWorkOutcome { result, work:effect.performed_work()-before } });
            assert!(foreign_handoff.result.is_err()); let _=bank.take_admitted(); bank.post(RetainedCloneProgress::default(),grant,(0,0)); assert!(returned.is_some() && leaves.is_none());
            let (handoff_turn,heap)=observe_retirement_allocations(|| bank.run_outcome(grant,16384,|effect| { let before=effect.performed_work(); let result=StockOrderedMutationPair::handoff_returned(&mut returned,&mut leaves,&intent,&rows,&handoff,&lookup,csv.borrow(),stock.borrow(),stock.borrow().project(0,|snapshot| &snapshot.stock_extra),effect); RetainedWorkOutcome { result,work:effect.performed_work()-before } }));
            let progress=handoff_turn.result.unwrap().unwrap();let _=bank.take_admitted();bank.post(progress,grant,heap);assert!(returned.is_none());
            let (first,second)=leaves.take().unwrap();
            assert_eq!(first,semio_s_artifact_sourcing_curation_operations::mutations::change_curated_item_count("beam".into(),4));
            assert_eq!(second,semio_s_artifact_sourcing_curation_operations::mutations::change_object_availability("beam".into(),4));
            original_effect_driver::retire(first,&mut bank);original_effect_driver::retire(second,&mut bank);original_effect_driver::close_source(foreign_pair,&mut bank);'''
source=(ROOT/SOURCE).read_text();test=(ROOT/TEST).read_text()
if source.count(anchor)!=1 or test.count(old)!=1: raise SystemExit("live anchor changed; no files written")
source=source.replace(anchor,addition+anchor,1);test=test.replace(old,new,1)
import sys
if "--apply" in sys.argv: raise SystemExit("apply disabled until pinned export and complete actor/page join")
print("Dry run: pair handoff and original-pair ownership law anchors match; no live writes")
