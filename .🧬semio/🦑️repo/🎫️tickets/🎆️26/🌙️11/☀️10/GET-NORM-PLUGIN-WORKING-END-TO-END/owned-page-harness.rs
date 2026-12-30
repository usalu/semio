extern crate self as semio_framework_value;
use std::{collections::VecDeque, mem::size_of};
#[derive(Clone, Copy, Default)] pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
#[derive(Clone, Copy, Default)] pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize, pub retained_capacity_bytes: usize, pub released_bytes: usize }
pub enum RetainedCloneStep { Progress(RetainedCloneProgress), Complete(RetainedCloneProgress) }
pub struct RetainedWorkOutcome<T> { pub result: Result<T, ValueError>, pub work: u64 }
pub enum ValueRefusalKind { InvariantViolated, OwnershipLimit, InvalidValue }
#[derive(Debug)] pub struct ValueError;
impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self } }
#[derive(Clone, Copy)] pub struct Grant { pub copy: usize, pub work: u64 }
pub struct RetainedAllocationEffect<'a> { grant: Grant, work: u64, _life: std::marker::PhantomData<&'a ()> }
impl RetainedAllocationEffect<'_> {
    pub fn grant(&self) -> Grant { self.grant }
    pub fn performed_boundary(&self) -> u64 { self.work }
    pub fn performed_since(&self, before: u64) -> Option<u64> { self.work.checked_sub(before) }
    pub fn remaining_work_units(&self) -> Result<u64, ValueError> { Ok(self.grant.work - self.work) }
    pub fn performed(&mut self, work: u64) -> Result<bool, ValueError> { if self.remaining_work_units()? < work { return Ok(false); } self.work += work; Ok(true) }
}
pub mod retained_clone { use super::*; pub fn retained_clone_grant_admits(grant: Grant, demand: RetirementDemand) -> bool { grant.copy >= demand.copy_bytes } }

mod parent {
    use super::*;
    const COMMAND_MAXIMUM_PAGES: usize = 2;
    struct FixedCommandPage(Vec<u8>);
    impl FixedCommandPage { fn as_slice(&self) -> &[u8] { &self.0 } }
    struct CommandPageSet { pages: VecDeque<FixedCommandPage>, byte_len: usize, generic_shape_valid: bool }
    impl CommandPageSet {
        fn source_push_byte_len(&self, page: &FixedCommandPage) -> Option<usize> { (self.pages.len() < 2).then_some(self.byte_len + page.0.len()) }
        fn push_validated(&mut self, page: FixedCommandPage, bytes: usize) { self.byte_len = bytes; self.generic_shape_valid &= !page.0.is_empty(); self.pages.push_back(page); }
        fn is_empty(&self) -> bool { self.pages.is_empty() }
        fn len(&self) -> usize { self.pages.len() }
    }
    struct PagedCommand { pages: VecDeque<FixedCommandPage> }
    impl PagedCommand { fn try_from_pages(pages: CommandPageSet) -> Result<Self, ((), CommandPageSet)> { if pages.is_empty() || !pages.generic_shape_valid { Err(((), pages)) } else { Ok(Self { pages: pages.pages }) } } }
    #[path = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🗃️page-set-and-reader-behavior/📥️owned-page/🦀️.rs"]
    mod owned_page;
    pub fn check() {
        let mut pages = CommandPageSet { pages: VecDeque::with_capacity(2), byte_len: 0, generic_shape_valid: true };
        let mut page = Some(FixedCommandPage(vec![1, 2, 3]));
        let pointer = page.as_ref().unwrap().0.as_ptr();
        let demand = CommandPageSet::source_page_capture_demand();
        let mut denied = RetainedAllocationEffect { grant: Grant { copy: demand.copy_bytes - 1, work: 1 }, work: 0, _life: std::marker::PhantomData };
        assert!(matches!(pages.capture_page_source_step(&mut page, &mut denied).result, Ok(RetainedCloneStep::Progress(_))));
        assert!(page.is_some());
        let mut effect = RetainedAllocationEffect { grant: Grant { copy: demand.copy_bytes, work: 1 }, work: 0, _life: std::marker::PhantomData };
        assert!(matches!(pages.capture_page_source_step(&mut page, &mut effect).result, Ok(RetainedCloneStep::Complete(_))));
        assert!(page.is_none()); assert_eq!(pages.pages[0].0.as_ptr(), pointer);
        let mut pages = Some(pages); let mut command = None;
        let demand = PagedCommand::source_page_seal_demand();
        let mut effect = RetainedAllocationEffect { grant: Grant { copy: demand.copy_bytes, work: 0 }, work: 0, _life: std::marker::PhantomData };
        assert!(matches!(PagedCommand::seal_page_source_step(&mut pages, &mut command, &mut effect).result, Ok(RetainedCloneStep::Progress(_))));
        assert!(pages.is_some() && command.is_none());
        effect.grant.work = 1;
        assert!(matches!(PagedCommand::seal_page_source_step(&mut pages, &mut command, &mut effect).result, Ok(RetainedCloneStep::Complete(_))));
        assert!(pages.is_none()); assert_eq!(command.unwrap().pages[0].0.as_ptr(), pointer);
    }
}
fn main() { parent::check(); println!("owned-page direct harness passed"); }
