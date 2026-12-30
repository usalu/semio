//! 🧪 Ticket-only ownership and accounting model; not connected to the reactor.
use std::mem::size_of;

#[derive(Debug, PartialEq, Eq)]
enum Effect { Selected { port: String, document: String, id: String, revision: [u8; 32] }, Other(String) }
#[derive(Debug, PartialEq, Eq)]
enum Wire { Selected { port: String, document: String, id: String, lanes: [u64; 4] }, Other(String) }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Progress { capacity: usize, release: usize }
#[derive(Debug)]
struct Wallet { capacity: usize, release: usize, spent: Progress }
impl Wallet {
    fn can_pay(&self, capacity: usize, release: usize) -> bool { capacity <= self.capacity && release <= self.release && self.spent.capacity.checked_add(capacity).is_some() && self.spent.release.checked_add(release).is_some() }
    fn pay(&mut self, capacity: usize, release: usize) {
        assert!(self.can_pay(capacity, release));
        self.capacity -= capacity; self.release -= release;
        self.spent.capacity += capacity; self.spent.release += release;
    }
}
/// 📐 Allocates exactly the layout later owned and freed by Vec; null preserves the source.
fn exact_vector<T>(length: usize) -> Option<Vec<T>> {
    if length == 0 { return Some(Vec::new()) }
    let layout = std::alloc::Layout::array::<T>(length).ok()?;
    if layout.size() == 0 { return None }
    let pointer = unsafe { std::alloc::alloc(layout) }.cast::<T>();
    if pointer.is_null() { return None }
    Some(unsafe { Vec::from_raw_parts(pointer, 0, length) })
}
#[must_use]
#[derive(Debug)]
struct Pending { source: Vec<Effect>, destination: Vec<Wire> }
#[derive(Debug)]
enum Preparation { Refused(Vec<Effect>), Pending(Pending) }
impl Pending {
    fn prepare(source: Vec<Effect>, wallet: &mut Wallet) -> Preparation {
        let Some(capacity) = source.len().checked_mul(size_of::<Wire>()) else { return Preparation::Refused(source) };
        let Some(source_release) = source.capacity().checked_mul(size_of::<Effect>()) else { return Preparation::Refused(source) };
        if !wallet.can_pay(capacity, source_release.max(capacity)) { return Preparation::Refused(source) }
        let Some(destination) = exact_vector::<Wire>(source.len()) else { return Preparation::Refused(source) };
        wallet.pay(capacity, 0);
        Preparation::Pending(Self { source, destination })
    }
    fn cancel(self, wallet: &mut Wallet) -> Result<Vec<Effect>, Self> {
        let bytes = self.destination.capacity() * size_of::<Wire>();
        if !wallet.can_pay(0, bytes) { return Err(self) }
        let Self { source, destination } = self;
        drop(destination); wallet.pay(0, bytes); Ok(source)
    }
    fn commit(self, wallet: &mut Wallet) -> Result<Vec<Wire>, Self> {
        let bytes = self.source.capacity() * size_of::<Effect>();
        if !wallet.can_pay(0, bytes) { return Err(self) }
        let Self { source, mut destination } = self;
        for effect in source {
            destination.push(match effect {
                Effect::Other(value) => Wire::Other(value),
                Effect::Selected { port, document, id, revision } => {
                    let mut lanes = [0; 4];
                    for (lane, chunk) in lanes.iter_mut().zip(revision.chunks_exact(8)) { *lane = u64::from_be_bytes(chunk.try_into().unwrap()); }
                    Wire::Selected { port, document, id, lanes }
                }
            });
        }
        wallet.pay(0, bytes); Ok(destination)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Vec<Effect> { vec![Effect::Other("before".into()), Effect::Selected { port: "pdf.attachment".into(), document: "doc-α".into(), id: "note-港".into(), revision: [0x80; 32] }, Effect::Other("after".into())] }
    fn wallet() -> Wallet { Wallet { capacity: usize::MAX / 2, release: usize::MAX / 2, spent: Progress::default() } }
    #[test]
    fn insufficient_quote_keeps_the_exact_original() {
        let source = sample(); let ptr = source.as_ptr(); let mut w = wallet(); w.capacity = 0;
        let Preparation::Refused(source) = Pending::prepare(source, &mut w) else { panic!() };
        assert_eq!(source.as_ptr(), ptr); assert_eq!(source, sample()); assert_eq!(w.spent, Progress::default());
        w.capacity = usize::MAX / 2; w.release = 0;
        let Preparation::Refused(source) = Pending::prepare(source, &mut w) else { panic!() };
        assert_eq!(source.as_ptr(), ptr); assert_eq!(source, sample()); assert_eq!(w.spent, Progress::default());
    }
    #[test]
    fn lifecycle_failure_returns_original_and_paid_destination() {
        let source = sample(); let ptr = source.as_ptr(); let mut w = wallet();
        let Preparation::Pending(pending) = Pending::prepare(source, &mut w) else { panic!() };
        assert_eq!(pending.source.as_ptr(), ptr); assert_eq!(pending.source, sample());
        let bytes = pending.destination.capacity() * size_of::<Wire>(); w.release = 0;
        let pending = pending.cancel(&mut w).unwrap_err(); assert_eq!(pending.source.as_ptr(), ptr);
        w.release = bytes; let source = pending.cancel(&mut w).unwrap();
        assert_eq!(source.as_ptr(), ptr); assert_eq!(source, sample()); assert_eq!(w.spent, Progress { capacity: bytes, release: bytes });
    }
    #[test]
    fn committed_mixed_order_moves_selected_strings_and_retires_source() {
        let source = sample(); let source_bytes = source.capacity() * size_of::<Effect>();
        let Effect::Selected { port, document, id, .. } = &source[1] else { panic!() };
        let addresses = (port.as_ptr(), document.as_ptr(), id.as_ptr()); let mut w = wallet();
        let Preparation::Pending(pending) = Pending::prepare(source, &mut w) else { panic!() };
        let capacity = pending.destination.capacity() * size_of::<Wire>(); w.release = 0;
        let pending = pending.commit(&mut w).unwrap_err(); assert_eq!(pending.source, sample());
        w.release = source_bytes; let result = pending.commit(&mut w).unwrap();
        assert!(matches!(&result[0], Wire::Other(s) if s == "before"));
        let Wire::Selected { port, document, id, lanes } = &result[1] else { panic!() };
        assert_eq!((port.as_ptr(), document.as_ptr(), id.as_ptr()), addresses); assert_eq!(*lanes, [0x8080808080808080; 4]);
        assert!(matches!(&result[2], Wire::Other(s) if s == "after"));
        assert_eq!(w.spent, Progress { capacity, release: source_bytes });
    }
}
