extern crate self as semio_framework_job_receiving;
pub type GrantQuote = (RetainedCloneGrant,u64);
pub struct Receiving;
impl Receiving {
    fn open(&mut self, _: ()) -> Result<(), ValueError> { Ok(()) }
}
pub enum OriginalReceivingOperation<'a,T> {
    ReceiveValue(&'a mut dyn FnMut(&mut native_decoding::NativeDecodeControl<'_>,RetainedCloneGrant)->Result<T,ValueError>),
}
pub struct OriginalNativeReceivingOutcome<T> {
    pub call: Result<T, ValueError>,
    pub source_refusal: Option<ValueError>,
}
impl StepContext<'_> {
    fn quote_floor(grant: RetainedCloneGrant) -> RetainedCloneGrant { grant }
    fn original_receiving_outcome_exact<T>(
        &mut self, out: &mut Option<OriginalNativeReceivingOutcome<T>>, quote: Option<GrantQuote>, floor: RetainedCloneGrant,
        operation: OriginalReceivingOperation<'_,T>, exact: bool, _: Option<()>, _: Option<()>,
    ) -> Result<bool,OriginalTurnFailure> {
        let (grant, work) = quote.unwrap();
        assert!(exact && floor == grant);
        if out.is_some() { return Err(ValueError); }
        if self.fuel_remaining() < work { return Ok(false); }
        let OriginalReceivingOperation::ReceiveValue(run) = operation;
        let mut native = native_decoding::NativeDecodeControl(std::marker::PhantomData);
        let call = run(&mut native, grant);
        *out = Some(OriginalNativeReceivingOutcome { call, source_refusal: Some(ValueError) });
        Ok(true)
    }
    include!("api.rs");
}
pub mod birth {
    use super::*;
    pub struct BirthContext<'a,A:ArtifactApp> { pub ingress: AdvanceContext<'a,A> }
}
pub mod bootstrap_owner {
    use super::*;
    use std::pin::Pin;
    pub struct BootstrapOwner<A:ArtifactApp> { pub polls: usize, pub marker: std::marker::PhantomData<A> }
    impl<A:ArtifactApp+Unpin> BootstrapOwner<A> {
        pub fn receiving_offer(
            self: Pin<&Self>, _: &birth::BirthContext<'_,A>, body:usize, maximum:u64,
        ) -> Result<(RetainedCloneGrant,usize,u64),ValueError> {
            Ok((RetainedCloneGrant { maximum_items:1, maximum_copy_bytes:16, maximum_capacity_bytes:0,
                maximum_release_bytes:0, maximum_depth:1 }, body, maximum))
        }
        pub fn poll(
            mut self: Pin<&mut Self>, _: &mut birth::BirthContext<'_,A>, _: &mut native_decoding::NativeDecodeControl<'_>,
            _: RetainedCloneGrant, _:usize, _:u64,
        )->RetainedWorkPoll<RetainedCloneStep,native_decoding::NativeReceivingFailure>{
            self.polls+=1;
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result:Err(ValueError.into()),work:1 })
        }
    }
}
#[path="decoder-scope.rs"] mod decoder_scope;

extern crate self as semio_framework_value_retained_clone;
pub mod retirement {
    pub trait RetireOwned {}
    impl RetireOwned for () {}
    impl RetireOwned for crate::native_decoding::NativeReceivingFailure {}
    impl<T: RetireOwned,E: RetireOwned> RetireOwned for Result<T,E> {}
}
