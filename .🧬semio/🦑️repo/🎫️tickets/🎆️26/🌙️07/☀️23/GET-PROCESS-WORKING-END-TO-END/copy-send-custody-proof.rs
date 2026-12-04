//! 🧪️ Compiler-only witness that a typed Send-only pending owner can remain inside a controlled cursor.
use std::cell::Cell;
trait RetireOwned: Send + 'static {}
struct SendOnly(Cell<u8>);
impl RetireOwned for SendOnly {}
struct Controlled<T: RetireOwned> { original: Option<T> }
struct Work<T: RetireOwned> { pending: Option<T>, retirement: Option<Controlled<T>> }
fn assert_send<T: Send>() {}
fn main() {
    assert_send::<Work<SendOnly>>();
    let mut work = Work { pending: Some(SendOnly(Cell::new(1))), retirement: None };
    work.retirement = Some(Controlled { original: work.pending.take() });
    assert_eq!(work.retirement.take().unwrap().original.unwrap().0.get(), 1);
}
