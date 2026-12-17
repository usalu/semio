use semio_framework_value::{DslValue,RetainedCloneGrant,RetainedCloneStep,RetainedWorkPoll,native_decoding::owned::OriginalSourceTurnWitness};
use semio_framework_value::native_decoding::{NativeDecodeControl,NativeReceive,NativeReceivingFailure};
use semio_framework_value_native_receiving_original::NativeReceivingOriginal;
pub type JsonTypedAdvance<M> = for<'a,'b,'c,'d> fn(&'a mut NativeReceivingOriginal<DslValue,M>, &'b mut NativeDecodeControl<'c>, OriginalSourceTurnWitness<'d>, usize, u64, RetainedCloneGrant) -> RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>;
pub fn default_callback<M:NativeReceive<DslValue>+Sync>() -> JsonTypedAdvance<M> { NativeReceivingOriginal::<DslValue,M>::advance }
pub fn invoke<M:NativeReceive<DslValue>+Sync>(receiver:&mut NativeReceivingOriginal<DslValue,M>,control:&mut NativeDecodeControl<'_>,witness:OriginalSourceTurnWitness<'_>,body:usize,work:u64,grant:RetainedCloneGrant,typed:JsonTypedAdvance<M>)->RetainedWorkPoll<RetainedCloneStep,NativeReceivingFailure>{typed(receiver,control,witness,body,work,grant)}
