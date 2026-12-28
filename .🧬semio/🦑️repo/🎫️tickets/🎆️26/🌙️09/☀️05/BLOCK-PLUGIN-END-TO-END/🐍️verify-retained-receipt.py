"""🧪 Verify the retained Original accept method against a minimal custody harness."""
from pathlib import Path
import shutil
import subprocess

root = Path.cwd()
ticket = Path(__file__).parent
source = (root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐host/📮️requests/📨️original-ingress/🦀️.rs").read_text()
method = source[source.index("    pub(super) fn accept("):source.index("    pub(super) fn release(")]
code = r'''
use std::sync::{Arc, Mutex};
type Waker = ();
#[derive(Clone, Copy, PartialEq, Eq)] struct RequestId(u64);
#[derive(Debug)] struct Fault;
struct FaultCode;
impl FaultCode { fn new(_: &str) -> Self { Self } }
enum FaultOrigin { Plugin }
impl Fault { fn new(_: FaultOrigin, _: FaultCode, _: &str) -> Self { Self } }
const ORIGINAL_RECEIPT_BYTES: usize = 83;
struct Sender(Arc<Mutex<Option<Result<Vec<u8>, Fault>>>>);
impl Sender {
    fn receive_deferred(&self, value: &mut Option<Result<Vec<u8>, Fault>>) -> Option<Option<Waker>> {
        let mut target = self.0.lock().unwrap();
        if target.is_some() || value.is_none() { return None; }
        *target = value.take(); Some(None)
    }
}
struct Slot { request: RequestId, sender: Option<Sender>, overflowed: bool, partial: Vec<u8> }
struct Inbox { slots: Vec<Slot> }
struct Lock(Mutex<Inbox>);
impl Lock { fn lock(&self) -> std::sync::MutexGuard<'_, Inbox> { self.0.lock().unwrap() } }
struct OriginalRegistry { inbox: Lock }
impl OriginalRegistry {
'''+method+r'''
}
#[test]
fn exact_cap_moves_and_oversize_keeps_donor() {
    for excess in [0, 1] {
        let received = Arc::new(Mutex::new(None));
        let registry = OriginalRegistry { inbox: Lock(Mutex::new(Inbox { slots: vec![Slot { request: RequestId(1), sender: Some(Sender(received.clone())), overflowed: false, partial: Vec::new() }] })) };
        let mut donor = Some(Ok(vec![7; ORIGINAL_RECEIPT_BYTES + excess]));
        let pointer = donor.as_ref().unwrap().as_ref().unwrap().as_ptr();
        assert!(registry.accept(RequestId(1), &mut donor).is_some());
        let result = received.lock().unwrap().take().unwrap();
        if excess == 0 { assert!(donor.is_none()); assert_eq!(result.as_ref().unwrap().as_ptr(), pointer); }
        else { assert_eq!(donor.as_ref().unwrap().as_ref().unwrap().as_ptr(), pointer); assert!(result.is_err()); }
    }
}
#[test]
fn partial_refuses_and_overflow_completes_fault() {
    let received = Arc::new(Mutex::new(None));
    let registry = OriginalRegistry { inbox: Lock(Mutex::new(Inbox { slots: vec![Slot { request: RequestId(1), sender: Some(Sender(received.clone())), overflowed: false, partial: vec![1] }] })) };
    let mut donor = Some(Ok(vec![2]));
    assert!(registry.accept(RequestId(1), &mut donor).is_none());
    assert!(donor.is_some());
    registry.inbox.lock().slots[0].overflowed = true;
    assert!(registry.accept(RequestId(1), &mut donor).is_some());
    assert!(donor.is_some());
    assert!(received.lock().unwrap().take().unwrap().is_err());
}
'''
output = ticket / "🗑️generated"
output.mkdir(exist_ok=True)
rust = output / "receipt-bound.rs"
rust.write_text("mod harness {\n" + code + "\n}")
rustc = shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
subprocess.run([rustc, "--edition=2021", "--test", str(rust), "-o", str(output / "receipt-bound")], check=True)
subprocess.run([str(output / "receipt-bound")], check=True)
