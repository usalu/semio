import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { createPatch } from "diff";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const file = "🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🏟️arena/🦀️.rs";
const tests = "🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🏟️arena/🧪️tests/🔬️unit/🦀️.rs";
const original = readFileSync(file, "utf8"), oldTests = readFileSync(tests, "utf8");
const anchor = "    /// 🧊️ Explicitly drains the same original reserve and transfer frontier for cold construction.";
if (original.split(anchor).length !== 2) throw new Error("arena anchor changed");
const addition = `    /// 📏️ Quotes the next fresh-arena reservation or original donor placement and its Work.
    pub fn fresh_insert_demand(&self)->Result<(semio_framework_value::RetirementDemand,u64),semio_framework_value::ValueError>{
        use semio_framework_value::{RetirementDemand,ValueError};
        if self.free_head.is_some(){return Err(ValueError::invariant("fresh arena contains reusable slots"))}
        let capacity=self.slots.next_allocation_bytes().map_err(ValueError::from)?;
        if capacity!=0 {
            let copy=self.slots.next_capacity_copy_byte_demand(usize::MAX).map_err(ValueError::from)?;
            let depth=self.slots.next_reserve_depth_demand().map_err(ValueError::from)?;
            return Ok((RetirementDemand{copy_bytes:copy,capacity_bytes:capacity,depth,..Default::default()},self.slots.reserve_one_work_demand().map_err(ValueError::from)?));
        }
        let mut demand=self.slots.push_reserved_source_demand().map_err(ValueError::from)?;
        demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Slot<T>>()).ok_or_else(||ValueError::invariant("fresh arena copy quote overflow"))?;
        let work=self.slots.push_reserved_source_work_demand().map_err(ValueError::from)?.checked_add(1).ok_or_else(||ValueError::invariant("fresh arena work quote overflow"))?;
        Ok((demand,work))
    }

    /// 🫴️ Reserves one original page or consumes the exact donor under one admitted effect.
    pub fn fresh_insert_effect(&mut self,donor:&mut Option<T>,effect:&mut semio_framework_value::RetainedAllocationEffect<'_>)->Result<(Option<Id>,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{
        use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,ValueError,retained_clone::retained_clone_grant_admits};
        use semio_framework_value_persistent::list::{PagedListReservationFailure,PagedListReservationOutcome};
        let (demand,work)=self.fresh_insert_demand()?;let grant=effect.grant();
        if !retained_clone_grant_admits(grant,demand)||effect.remaining_work_units()?<work{return Ok((None,Default::default()))}
        if demand.capacity_bytes!=0 {
            let turn=self.slots.reserve_one(effect);
            return match turn.result {
                Ok(PagedListReservationOutcome::Denied)=>Ok((None,Default::default())),
                Ok(PagedListReservationOutcome::Ready(progress))=>Ok((None,RetainedCloneProgress{copied_items:usize::from(progress.progressed),copied_bytes:progress.placed_bytes,retained_capacity_bytes:progress.allocated_bytes,released_bytes:progress.released_allocation_bytes})),
                Err(PagedListReservationFailure::Work(error))=>Err(error),
                Err(PagedListReservationFailure::Allocation{error,copied_bytes})=>{let receipt=RetainedCloneProgress{copied_items:usize::from(error.allocated_bytes!=0),copied_bytes,retained_capacity_bytes:error.allocated_bytes,..Default::default()};Err(ValueError::from(error.refusal()).with_retained_progress(receipt))},
            };
        }
        if donor.is_none(){return Ok((None,Default::default()))}
        let index=u32::try_from(self.slots.len()).map_err(|_|ValueError::invariant("fresh arena index exhausted"))?;
        if !effect.performed(1)?{return Ok((None,Default::default()))}
        let mut slot=Some(Slot{generation:0,value:donor.take(),next_free:None});
        let turn=self.slots.push_reserved_effect(&mut slot,effect);
        if let Some(mut slot)=slot{*donor=slot.value.take();}
        match turn.result {
            Ok(step)=>{let mut receipt=step.progress();receipt.copied_bytes=receipt.copied_bytes.saturating_add(std::mem::size_of::<Slot<T>>());if matches!(step,RetainedCloneStep::Complete(_)){Ok((Some(Id::from_raw(index,0)),receipt))}else{Ok((None,receipt))}},
            Err(error)=>Err(error.with_retained_progress(RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<Slot<T>>(),..Default::default()})),
        }
    }

`;
const next = original.replace(anchor, addition + anchor);
const out = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated", "arena-fresh-insert.patch");
mkdirSync(dirname(out), { recursive: true });
writeFileSync(out, createPatch(file, original, next, "live", "proposed"));
console.log(`staged ${out}`);
