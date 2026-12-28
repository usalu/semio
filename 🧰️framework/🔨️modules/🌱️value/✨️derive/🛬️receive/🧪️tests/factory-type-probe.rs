trait Receiver<T> {}
trait Factory<T> { type Receiver: Receiver<T>; }
struct Slot<T, F: Factory<T>> { output: Option<T>, receiver: Option<F::Receiver> }
fn main() {}
