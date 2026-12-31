//! 🧪️ Forwarded identity work rejects unsupported and nested work lenders.
use semio_plugin_retained_command_operation::typed_operation::{with_forwarded_identity_work, MountedIdentityWork};
use semio_framework_value::{ValueRefusalKind as Kind, retained_clone::{RetainedCloneGrant, RetainedCloneProgress}};

fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<24,maximum_capacity_bytes:1<<24,maximum_release_bytes:1<<24,maximum_depth:4096}}
fn identity_work_context<'a>(sequence:&'a mut u64,progress:&'a mut RetainedCloneProgress,fuel:u64)->semio_framework_job::StepContext<'a>{
    semio_framework_job::StepContext::new(semio_framework_job::OperationId(44804),semio_framework_job::Generation(1),semio_framework_job::StepBudget::new(fuel,u64::MAX,stock()),semio_framework_job::root_cancel_token(),||Some(0),sequence,progress)
}
fn block_on<F:std::future::Future>(future:F)->F::Output{
    let mut future=std::pin::pin!(future);let mut context=std::task::Context::from_waker(std::task::Waker::noop());
    loop{if let std::task::Poll::Ready(result)=future.as_mut().poll(&mut context){return result}}
}
#[test]
fn forwarded_identity_work_refuses_a_native_receipt_and_spends_no_fuel(){
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority,Observer};
    let(mut sequence,mut progress)=(0,RetainedCloneProgress::default());let mut cx=identity_work_context(&mut sequence,&mut progress,1000);
    let mut observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|true;
    let mut identity=EntityIdentityAuthority::new(4096,&mut observer as &mut Observer<'_>).unwrap();
    let refusal=block_on(with_forwarded_identity_work(&mut identity,&mut cx,async|_|())).unwrap_err();
    assert_eq!(refusal.kind,Kind::UnsupportedOwner);
    assert_eq!(cx.fuel_remaining(),1000);
}
#[test]
fn forwarded_identity_work_refuses_a_second_lender(){
    use semio_os_kernel::os_vcs::io::binary::entity_identity::control::{EntityIdentityAuthority,Observer};
    let(mut sequence,mut progress)=(0,RetainedCloneProgress::default());let mut cx=identity_work_context(&mut sequence,&mut progress,1000);
    let mut lent=cx.native_encoder_work();
    let mut observer=|_:semio_framework_value::native_encoding::NativeEncodeProgress|true;
    let mut identity=EntityIdentityAuthority::new(4096,&mut observer as &mut Observer<'_>).unwrap().with_work_lender(Box::new(MountedIdentityWork(&mut lent)));
    let refusal=block_on(with_forwarded_identity_work(&mut identity,&mut cx,async|_|())).unwrap_err();
    assert_eq!(refusal.kind,Kind::InvariantViolated);
    assert_eq!(cx.fuel_remaining(),1000);
}
