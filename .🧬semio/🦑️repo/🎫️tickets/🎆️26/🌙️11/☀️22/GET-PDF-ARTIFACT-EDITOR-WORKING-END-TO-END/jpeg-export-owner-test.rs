#![allow(dead_code)]
extern crate self as semio_framework_pixels;
extern crate self as semio_plugin;
#[derive(Default)] pub struct RasterImage { pub pixels: Vec<u8> }
pub mod __value {
    #[derive(Clone, Copy, Default)] pub struct RetirementDemand { pub copy_bytes: usize, pub capacity_bytes: usize, pub release_bytes: usize, pub depth: usize }
    #[derive(Clone, Debug)] pub struct ValueError;
    pub enum ValueRefusalKind { InvalidValue }
    impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self } }
    pub mod retained_clone {
        #[derive(Clone, Copy, Default)] pub struct RetainedCloneGrant { pub maximum_items: usize, pub maximum_copy_bytes: usize, pub maximum_capacity_bytes: usize, pub maximum_release_bytes: usize, pub maximum_depth: usize }
        #[derive(Clone, Copy, Default, Debug)] pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize, pub retained_capacity_bytes: usize, pub released_bytes: usize }
    }
    pub mod retirement { pub mod controlled {
        use crate::__value::{RetirementDemand, ValueError};
        pub struct ControlledRetirement<T> { value: Option<T>, empty: bool }
        impl<T> ControlledRetirement<T> {
            pub fn new(value: T) -> Result<Self, ValueError> { Ok(Self { value: Some(value), empty: false }) }
            pub fn original(&self) -> Option<&T> { self.value.as_ref() }
            pub fn original_mut(&mut self) -> Option<&mut T> { self.value.as_mut() }
            pub fn next_demand(&self, _: usize) -> Result<RetirementDemand, ValueError> { Ok(RetirementDemand { release_bytes: 1, depth: 1, ..Default::default() }) }
            pub fn step(&mut self, _: usize, _: &mut crate::__job::Effect) -> Poll { self.value.take(); self.empty = true; Poll }
            pub fn terminal_is_empty(&self) -> bool { self.empty }
        }
        pub struct Poll;
    }}
}
pub mod __job {
    use crate::__value::{ValueError, RetirementDemand, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};
    use std::marker::PhantomData;
    #[derive(Debug)] pub struct OriginalTurnFailure { pub effects: RetainedCloneProgress, pub primary: ValueError, pub receipt_refusal: Option<ValueError>, pub context_refusal: Option<ValueError>, pub work_refusal: Option<ValueError> }
    impl From<ValueError> for OriginalTurnFailure { fn from(primary: ValueError) -> Self { Self { effects: Default::default(), primary, receipt_refusal: None, context_refusal: None, work_refusal: None } } }
    pub enum InteractiveJobCloseStep { Complete { progress: RetainedCloneProgress }, Pending { progress: RetainedCloneProgress } }
    pub struct Effect { pub work: u128 }
    impl Effect { pub fn performed_work(&self) -> u128 { self.work } }
    pub struct StepContext<'a> { pub grant: RetainedCloneGrant, pub observed_grant: Option<RetainedCloneGrant>, pub fuel: u64, pub spent: u64, pub receipt: RetainedCloneProgress, pub cancelled: bool, pub yielded: bool, pub source: bool, pub fail_receipt: bool, pub fail_effect: bool, pub phantom: PhantomData<&'a ()> }
    impl StepContext<'_> {
        pub fn is_cancelled(&self) -> bool { self.cancelled }
        pub fn should_yield(&self) -> bool { self.yielded }
        pub fn fuel_remaining(&self) -> u64 { self.fuel }
        pub fn retained_grant(&self) -> RetainedCloneGrant { self.grant }
        pub fn consume_retained(&mut self, p: RetainedCloneProgress) -> Result<(), ValueError> { self.receipt.copied_items += p.copied_items; self.receipt.copied_bytes += p.copied_bytes; self.receipt.retained_capacity_bytes += p.retained_capacity_bytes; if self.fail_receipt { Err(ValueError) } else { Ok(()) } }
        pub fn consume_fuel(&mut self, n: u64) { self.spent += n; self.fuel -= n; }
        pub fn with_original_effect<R>(&mut self, grant: RetainedCloneGrant, f: impl FnOnce(&mut Self, &mut Effect) -> R) -> Result<Option<(R, u128)>, ValueError> { self.observed_grant = Some(grant); let mut e = Effect { work: 0 }; let r = f(self, &mut e); if self.fail_effect { Err(ValueError) } else { Ok(Some((r, e.work))) } }
    }
    pub fn close_original_effect_step(cx: &mut StepContext<'_>, _: RetirementDemand, f: impl FnOnce(&mut Effect) -> crate::__value::retirement::controlled::Poll) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> { if !cx.source { return Err(ValueError.into()); } f(&mut Effect { work: 0 }); Ok(InteractiveJobCloseStep::Pending { progress: Default::default() }) }
}
pub mod image_decoding {
    use crate::{RasterImage, __job::Effect, __value::retained_clone::RetainedCloneProgress};
    pub struct ImageDecodeInput<'a> { pub mime: &'a str, pub data: &'a str, pub max_source_bytes: usize, pub max_bytes: usize, pub max_pixels: usize, pub max_chunks: usize }
    pub struct Progress { pub done: bool }
    pub struct ImageDecodeJob { pointer: usize, done: bool, image: RasterImage, receipt: RetainedCloneProgress, fail: bool }
    impl ImageDecodeJob {
        pub fn new(i: ImageDecodeInput<'_>) -> Result<Self, ()> { Ok(Self { pointer: i.data.as_ptr() as usize, done: false, image: RasterImage { pixels: vec![1, 2, 3, 4] }, receipt: Default::default(), fail: i.data.ends_with("fail") }) }
        pub fn next_copy_byte_demand(&self) -> Result<usize, ()> { Ok(2) }
        pub fn next_capacity_byte_demand(&self) -> Result<usize, ()> { Ok(3) }
        pub fn next_depth_demand(&self) -> Result<usize, ()> { Ok(1) }
        pub fn next_work_unit_demand(&self) -> Result<u64, ()> { Ok(4) }
        pub fn advance(&mut self, source: &str, e: &mut Effect) -> Result<(Progress, RetainedCloneProgress), ()> { assert_eq!(self.pointer, source.as_ptr() as usize); e.work = 4; self.receipt = RetainedCloneProgress { copied_items: 1, copied_bytes: 2, retained_capacity_bytes: 3, ..Default::default() }; if self.fail { Err(()) } else { self.done = true; Ok((Progress { done: true }, self.receipt)) } }
        pub fn last_turn_progress(&self) -> RetainedCloneProgress { self.receipt }
        pub fn result(&self) -> Result<&RasterImage, ()> { if self.done { Ok(&self.image) } else { Err(()) } }
    }
}
#[path = "jpeg-export-owner.rs"] mod owner;
use owner::{JpegExportOwner, LayerIdentity};
use __value::retained_clone::RetainedCloneGrant;
fn context() -> __job::StepContext<'static> { __job::StepContext { grant: RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 4096, maximum_depth: 4 }, observed_grant: None, fuel: 100, spent: 0, receipt: Default::default(), cancelled: false, yielded: false, source: true, fail_receipt: false, fail_effect: false, phantom: Default::default() } }
fn id() -> LayerIdentity { LayerIdentity { revision: [4; 32], layer: 5 } }
#[test] fn stable_source_grants_result_and_retirement() {
    let source = String::from("data:image/jpeg;base64,abc"); let other = source.clone(); let mut cx = context(); let mut o = JpegExportOwner::empty(id());
    cx.grant.maximum_copy_bytes = JpegExportOwner::birth_demand().retained.copy_bytes - 1; assert!(!o.birth(id(), &source, &mut cx).unwrap());
    cx.grant.maximum_copy_bytes = 4096; assert!(o.birth(id(), &source, &mut cx).unwrap()); assert!(o.result(id(), &source).is_err());
    assert!(o.next_work_demand(id(), &other).is_err()); let mut wrong = id(); wrong.revision[0] = 9; assert!(o.next_work_demand(wrong, &source).is_err());
    cx.grant.maximum_capacity_bytes = 2; assert!(!o.advance(id(), &source, &mut cx).unwrap()); assert_eq!(cx.spent, 1);
    cx.grant.maximum_capacity_bytes = 3; assert!(o.advance(id(), &source, &mut cx).unwrap()); assert_eq!(cx.spent, 5); assert_eq!(o.result(id(), &source).unwrap().pixels, [1,2,3,4]);
    o.begin_retirement(); assert!(o.result(id(), &source).is_err()); cx.source = false; assert!(o.retire_step(&mut cx).is_err()); assert!(!o.terminal_is_empty()); cx.source = true; o.retire_step(&mut cx).unwrap(); assert!(o.terminal_is_empty());
}
#[test] fn refusal_keeps_partial_receipt_and_work() {
    let source = String::from("data:image/jpeg;base64,fail"); let mut cx = context(); let mut o = JpegExportOwner::empty(id()); o.birth(id(), &source, &mut cx).unwrap(); let before = cx.receipt.copied_bytes;
    let err = o.advance(id(), &source, &mut cx).unwrap_err(); assert_eq!(err.effects.copied_bytes, 2); assert_eq!(err.effects.retained_capacity_bytes, 3); assert_eq!(cx.receipt.copied_bytes, before + 2); assert_eq!(cx.spent, 5);
    o.begin_retirement(); o.retire_step(&mut cx).unwrap(); assert!(o.terminal_is_empty());
}
#[test] fn cancellation_refuses_advance_and_allows_retirement() {
    let source = String::from("data:image/jpeg;base64,abc"); let mut cx = context(); let mut o = JpegExportOwner::empty(id()); o.birth(id(), &source, &mut cx).unwrap(); cx.cancelled = true; assert!(o.advance(id(), &source, &mut cx).is_err()); o.begin_retirement(); o.retire_step(&mut cx).unwrap(); assert!(o.terminal_is_empty());
}

#[test] fn wrapper_and_birth_receipt_refusals_keep_effects() {
    let source = String::from("data:image/jpeg;base64,abc"); let mut cx = context(); let mut o = JpegExportOwner::empty(id()); o.birth(id(), &source, &mut cx).unwrap(); cx.fail_effect = true;
    let err = o.advance(id(), &source, &mut cx).unwrap_err(); assert_eq!(err.effects.copied_bytes, 2); assert_eq!(cx.spent, 5);
    o.begin_retirement(); o.retire_step(&mut cx).unwrap(); assert!(o.terminal_is_empty());
    let mut cx = context(); cx.fail_receipt = true; let mut o = JpegExportOwner::empty(id()); let err = o.birth(id(), &source, &mut cx).unwrap_err(); assert_eq!(err.effects.copied_bytes, JpegExportOwner::birth_demand().retained.copy_bytes); assert_eq!(cx.spent, 1); o.begin_retirement(); o.retire_step(&mut cx).unwrap(); assert!(o.terminal_is_empty());
}

#[test]
fn groups_work_with_one_capacity_quote() {
    let source = String::from("data:image/jpeg;base64,abc");
    let mut cx = context();
    let mut owner = JpegExportOwner::empty(id());
    assert!(owner.birth(id(), &source, &mut cx).unwrap());
    cx.grant.maximum_items = 2000;
    cx.fuel = 16;
    assert!(owner.advance(id(), &source, &mut cx).unwrap());
    let grant = cx.observed_grant.unwrap();
    assert_eq!(grant.maximum_items, 16);
    assert_eq!(grant.maximum_capacity_bytes, 3);
    assert_eq!(grant.maximum_copy_bytes, 4096);
    assert_eq!(cx.receipt.retained_capacity_bytes, 3);
    owner.begin_retirement();
    owner.retire_step(&mut cx).unwrap();
    assert!(owner.terminal_is_empty());
}
