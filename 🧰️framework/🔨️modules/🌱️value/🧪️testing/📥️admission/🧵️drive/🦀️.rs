//! 🧵️ Scoped driver that polls a future to completion on the calling thread while its lent loans stay installed.
use std::{future::Future,pin::pin,sync::Arc,task::{Context,Poll,Wake,Waker},thread::Thread};

struct Unpark(Thread);
impl Wake for Unpark{fn wake(self:Arc<Self>){self.0.unpark()}fn wake_by_ref(self:&Arc<Self>){self.0.unpark()}}

/// 🔁️ Drives `future` to completion and drops it before returning, so a loan lent around this call outlives every await point of the future.
/// @see <https://doc.rust-lang.org/std/task/trait.Wake.html>
pub fn drive<F:Future>(future:F)->F::Output{
    let mut future=pin!(future);
    let waker=Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut context=Context::from_waker(&waker);
    loop{if let Poll::Ready(output)=future.as_mut().poll(&mut context){return output}std::thread::park()}
}

/// 🔗️ Lends the original Work and construction loans of two Source turns to both native directions of one run, exposing them under the single lifetime `IoRunControl` pairs them with.
/// @see <https://doc.rust-lang.org/nomicon/subtyping.html>
pub fn lend_pair<'b,R>(decode:&mut super::NativeDecodeControl<'b>,encode:&mut semio_framework_value_native_encoding::native_encoding::NativeEncodeControl<'b>,grant:super::RetainedCloneGrant,operation:impl FnOnce(&mut super::NativeDecodeControl<'b>,&mut semio_framework_value_native_encoding::native_encoding::NativeEncodeControl<'b>)->Result<R,super::ValueError>)->Result<R,super::ValueError>{
    let mut operation=Some(operation);
    super::Authorities::new().lend(decode,grant,|lent_decode|{
        let decode_ptr=std::ptr::from_mut(lent_decode).cast::<super::NativeDecodeControl<'b>>();
        super::Authorities::new().lend_encode(encode,grant,|lent_encode|{
            let encode_ptr=std::ptr::from_mut(lent_encode).cast::<semio_framework_value_native_encoding::native_encoding::NativeEncodeControl<'b>>();
            (operation.take().expect("pair operation runs once"))(unsafe{&mut *decode_ptr},unsafe{&mut *encode_ptr})
        })
    })
}
