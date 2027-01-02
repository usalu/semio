//! 🧪️ Exact native enum child planning credits.

use super::*;

struct Slot { empty: bool, closing: bool }
fn demand(copy: usize) -> RetirementDemand { RetirementDemand { copy_bytes: copy, capacity_bytes: copy + 1, release_bytes: copy + 2, depth: copy + 3 } }
impl NativeFieldPlanSlot for Slot {
    fn plan_ready(&self) -> bool { false }
    fn plan_demands(&self, _: Option<RetainedCloneRef<'_, dyn NativeValueSource>>, _: usize, _: u64) -> Result<RetirementDemand, ValueError> { Ok(demand(11)) }
    fn plan_take_demand(&self) -> Result<RetirementDemand, ValueError> { Ok(demand(21)) }
    fn plan_take_work_demand(&self) -> Result<u64, ValueError> { Ok(31) }
    fn plan_terminal_is_empty(&self) -> bool { self.empty }
    fn plan_is_closing(&self) -> bool { self.closing }
    fn plan_begin_close_demand(&self) -> Result<RetirementDemand, ValueError> { Ok(demand(41)) }
    fn plan_begin_close_work_demand(&self) -> Result<u64, ValueError> { Ok(51) }
    fn plan_close_demands(&self, _: usize) -> Result<RetirementDemand, ValueError> { Ok(demand(61)) }
    fn plan_close_work_demand(&self, _: usize) -> Result<u64, ValueError> { Ok(71) }
}

#[test]
fn plans_each_child_frontier_without_changing_credits() {
    let slot = Slot { empty: false, closing: false };
    let plan = |phase| plan_enum_child_stage(phase, &slot, 100, None, 4096, 1024).unwrap();
    let (d, work, action) = plan(2); assert_eq!((d, work, action), (demand(11), 1, 3));
    let (d, work, action) = plan(3); let mut take = demand(21); take.copy_bytes += 100; assert_eq!((d, work, action), (take, 33, 4));
    let (d, work, action) = plan(4); assert_eq!((d, work, action), (fixed(100), 3, 4));
    let (d, work, action) = plan(5); assert_eq!((d, work, action), (demand(41), 51, 9));
    let closed = Slot { empty: true, closing: false };
    assert_eq!(plan_enum_child_stage(5, &closed, 100, None, 4096, 1024).unwrap(), (fixed(1), 1, 4));
    let closing = Slot { empty: false, closing: true };
    assert_eq!(plan_enum_child_stage(5, &closing, 100, None, 4096, 1024).unwrap(), (demand(61), 71, 5));
    assert!(plan_enum_child_stage(9, &slot, 100, None, 4096, 1024).is_err());
    assert!(plan_enum_child_stage(3, &slot, usize::MAX, None, 4096, 1024).is_err());
}
