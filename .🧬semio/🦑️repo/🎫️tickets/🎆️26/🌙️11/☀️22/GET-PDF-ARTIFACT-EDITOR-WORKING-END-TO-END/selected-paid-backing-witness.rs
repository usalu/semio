#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

struct ObservedAllocator;
static BIRTH: AtomicUsize = AtomicUsize::new(0);
static RETIRED: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for ObservedAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BIRTH.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        RETIRED.fetch_add(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) }
    }
}
#[global_allocator]
static ALLOC: ObservedAllocator = ObservedAllocator;

mod semio_framework_value {
    #[derive(Debug)]
    pub enum ValueRefusalKind { OwnershipLimit, AllocationFailed }
    #[derive(Debug)]
    pub struct ValueError(pub &'static str);
    impl ValueError {
        pub fn invariant(message: &'static str) -> Self { Self(message) }
        pub fn literal(_: ValueRefusalKind,message: &'static str) -> Self { Self(message) }
    }
    #[derive(Clone,Copy,Default)]
    pub struct RetirementDemand { pub items: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
    #[derive(Clone,Copy,Default)]
    pub struct RetainedCloneProgress { pub copied_items: usize, pub retained_capacity_bytes: usize, pub released_bytes: usize }
    pub enum RetainedCloneStep { Progress(RetainedCloneProgress) }
    pub struct RetainedWorkOutcome<T,E> { pub result: Result<T,E>, pub work: u64 }
    pub mod retained_clone {
        use super::RetirementDemand;
        pub fn retained_clone_grant_admits(grant: RetirementDemand, demand: RetirementDemand) -> bool {
            grant.items >= demand.items && grant.capacity_bytes >= demand.capacity_bytes && grant.release_bytes >= demand.release_bytes && grant.depth >= demand.depth
        }
    }
}

mod semio_framework_value_control_contract {
    pub mod allocation { pub mod backing { /*EXACT_LAYOUT*/ } }
}

mod semio_framework_job {
    use crate::semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
    pub type OriginalTurnFailure = ValueError;
    pub struct Effect { pub work: u64, pub fuel: u64, pub actual: Option<usize> }
    impl Effect {
        pub fn performed(&mut self, work: u64) -> Result<bool,ValueError> {
            if work > self.fuel { return Ok(false); }
            self.fuel -= work;
            self.work += work;
            Ok(true)
        }
        pub fn actual(&mut self) -> &mut Option<usize> { &mut self.actual }
    }
    pub struct StepContext<'a> {
        pub grant: RetirementDemand,
        pub fuel: u64,
        pub cancelled: bool,
        pub yielding: bool,
        pub retirement: bool,
        pub refuse_post: bool,
        pub reported: &'a mut RetainedCloneProgress,
        pub attempted: Option<usize>,
    }
    impl StepContext<'_> {
        pub fn original_source_parent(&self) -> Result<(), ValueError> { Ok(()) }
        pub fn retained_grant(&self) -> RetirementDemand { self.grant }
        pub fn is_cancelled(&self) -> bool { self.cancelled }
        pub fn should_yield(&self) -> bool { self.yielding }
        pub fn with_original_retirement<T>(&mut self, run: impl FnOnce(&mut Self) -> Result<T, OriginalTurnFailure>) -> Result<T, OriginalTurnFailure> {
            let prior = std::mem::replace(&mut self.retirement, true);
            let result = run(self);
            self.retirement = prior;
            result
        }
        pub fn with_original_effect<R>(&mut self, _: RetirementDemand, run: impl FnOnce(&mut Self,&mut Effect)->R) -> Result<Option<(R,u128)>,ValueError> {
            if self.yielding && !self.retirement { return Ok(None); }
            let mut effect = Effect { work: 0, fuel: self.fuel, actual: None };
            let output = run(self,&mut effect);
            self.attempted = effect.actual;
            Ok(Some((output,effect.work.into())))
        }
    }
    pub fn receive_original_retained_work(cx:&mut StepContext<'_>,turn:RetainedWorkOutcome<RetainedCloneStep,ValueError>) -> Result<RetainedCloneStep,OriginalTurnFailure> {
        if cx.refuse_post { return Err(ValueError("refused")); }
        let result=turn.result?;
        let RetainedCloneStep::Progress(delta)=result;
        cx.reported.copied_items+=delta.copied_items;
        cx.reported.retained_capacity_bytes+=delta.retained_capacity_bytes;
        cx.reported.released_bytes+=delta.released_bytes;
        Ok(result)
    }
}

/*IMPLEMENTATION*/

struct Case {
    count: usize, items: usize, capacity: usize, release: usize, depth: usize, fuel: u64, cancelled: bool, yielding: bool,
    refuse_birth: bool, refuse_close: bool, born: bool, retired: bool,
}

fn observed() -> (usize,usize) { (BIRTH.load(Ordering::Relaxed), RETIRED.load(Ordering::Relaxed)) }

struct PublicationCase { admitted: usize, source: usize, posted: bool, accepted: bool }

fn check_publication(case: PublicationCase) {
    let source = (0..case.source).map(|id| Box::new(id)).collect::<Vec<_>>();
    let source_ptr = source.as_ptr();
    let pointers = source.iter().map(|value| &**value as *const usize).collect::<Vec<_>>();
    let mut backing = SelectedEffectBacking::<Box<usize>>::new(case.admitted);
    let extent = std::mem::size_of::<Box<usize>>() * case.admitted;
    let mut reported = RetainedCloneProgress::default();
    let mut cx = StepContext {
        grant: RetirementDemand { items: 1, capacity_bytes: extent, release_bytes: extent, depth: 1 },
        fuel: 1, cancelled: false, yielding: false, retirement: false, refuse_post: !case.posted,
        reported: &mut reported, attempted: None,
    };
    assert_eq!(backing.admit(&mut cx).is_ok(),case.posted);
    let backing_ptr = backing.owner.as_ref().unwrap().as_ptr();
    let before = observed();
    let result = backing.commit_exact(source, |value| value);
    let after = observed();
    assert_eq!(before.0,after.0);
    assert_eq!(result.is_ok(),case.accepted);
    match result {
        Ok(output) => {
            assert_eq!(output.as_ptr(),backing_ptr);
            assert_eq!(output.len(),pointers.len());
            assert!(output.iter().zip(pointers).all(|(value,pointer)| std::ptr::eq(&**value,pointer)));
        }
        Err((mut backing, source)) => {
            assert_eq!(before.1,after.1);
            assert_eq!(source.as_ptr(),source_ptr);
            assert_eq!(backing.owner.as_ref().unwrap().as_ptr(),backing_ptr);
            assert!(backing.owner.as_ref().unwrap().is_empty());
            cx.refuse_post = false;
            assert!(backing.retire_empty(&mut cx).unwrap());
        }
    }
}

fn main() {
    let publications = [/*PUBLICATIONS*/];
    for case in publications { check_publication(case); }
    let cases = [/*FIXTURES*/];
    for case in &cases {
        let mut owner=SelectedEffectBacking::<[u8;32]>::new(case.count);
        let mut reported=RetainedCloneProgress::default();
        let mut cx=StepContext{
            grant:RetirementDemand {items:case.items,capacity_bytes:case.capacity,release_bytes:case.release,depth:case.depth},
            fuel:case.fuel,cancelled:case.cancelled,yielding:case.yielding,retirement:false,refuse_post:case.refuse_birth,reported:&mut reported,attempted:None,
        };
        let physical=observed();
        let birth=owner.admit(&mut cx);
        let after=observed();
        let size=32*case.count;
        assert_eq!(after.0-physical.0, if case.born {size}else{0});
        assert_eq!(after.1-physical.1,0);
        assert_eq!(owner.owner.is_some(),case.born);
        assert_eq!(birth.is_err(),case.refuse_birth);
        assert_eq!(cx.reported.retained_capacity_bytes,if case.born&&!case.refuse_birth{size}else{0});
        if case.refuse_birth {
            let ptr=owner.owner.as_ref().unwrap().as_ptr();
            cx.refuse_post=false;
            assert!(owner.admit(&mut cx).is_err());
            assert_eq!(owner.owner.as_ref().unwrap().as_ptr(),ptr);
        }
        cx.refuse_post=case.refuse_close;
        cx.yielding = case.born && case.retired;
        let before_close=observed();
        let closed=owner.retire_empty(&mut cx);
        let after_close=observed();
        assert_eq!(after_close.0-before_close.0,0);
        assert_eq!(after_close.1-before_close.1,if case.born&&case.retired{size}else{0});
        assert_eq!(cx.reported.released_bytes,if case.born&&case.retired&&!case.refuse_close{size}else{0});
        assert_eq!(closed.is_err(),case.refuse_close);
        if case.refuse_close {
            cx.refuse_post=false;
            assert!(owner.retire_empty(&mut cx).is_err());
        } else if !case.retired {
            cx.grant.release_bytes=size;
            assert!(owner.retire_empty(&mut cx).unwrap());
        }
    }
    println!("{} exact effect backing controls and five ownership transfers passed",cases.len());
}
