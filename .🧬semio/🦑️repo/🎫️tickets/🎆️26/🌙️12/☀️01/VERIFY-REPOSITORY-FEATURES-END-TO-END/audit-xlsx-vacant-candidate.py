"""🪴 Compile the actual worksheet/capture vacancy plans with shaped native collaborators."""
import shutil
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
root = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base") / "🧬️schema" / "🔺️diff" / "🪡️worksheet-edit"
macro = (root / "vacant-seed.rs").read_text()
sources = []
for name in ("capture-receiver.rs", "candidate-frontier.rs"):
    source = (root / name).read_text()
    start = source.index("super::vacant_seed::vacant_seed!")
    end = source.index("\nimpl ", start)
    sources.append(source[start:end])
law = r"""
extern crate self as semio_framework_value_native_storage;
use std::mem::{ManuallyDrop, MaybeUninit};
pub struct NativeSeedTemplate<T> {
    count: usize,
    size: unsafe fn(*mut MaybeUninit<T>, usize) -> Option<usize>,
    write: unsafe fn(*mut MaybeUninit<T>, usize) -> bool,
}
impl<T> NativeSeedTemplate<T> {
    pub unsafe fn fields(count: usize, size: unsafe fn(*mut MaybeUninit<T>, usize) -> Option<usize>,
        write: unsafe fn(*mut MaybeUninit<T>, usize) -> bool) -> Self { Self {count,size,write} }
    pub fn part_count(&self) -> usize { self.count }
    pub unsafe fn part_size(&self, slot: *mut MaybeUninit<T>, index: usize) -> Option<usize> {
        unsafe { (self.size)(slot, index) }
    }
    pub unsafe fn write_part(&self, slot: *mut MaybeUninit<T>, index: usize) -> bool {
        unsafe { (self.write)(slot, index) }
    }
}
mod vacant_seed { MACRO }
pub struct ValueError;
pub struct NativeResidentSuccessAck<E> {
    chunks: [[u8; 1024]; 12],
    marker: std::marker::PhantomData<E>,
}
impl<E> NativeResidentSuccessAck<E> {
    const fn vacant_field_count() -> usize { 12 }
    unsafe fn vacant_field_size(_: *mut MaybeUninit<Self>, index: usize) -> Option<usize> {
        (index < 12).then_some(1024)
    }
    unsafe fn write_vacant_field(slot: *mut MaybeUninit<Self>, index: usize) -> bool {
        if index >= 12 { return false; }
        let target = slot.cast::<Self>();
        unsafe { std::ptr::addr_of_mut!((*target).chunks).cast::<[u8; 1024]>().add(index).write([0; 1024]); }
        if index == 11 {
            unsafe { std::ptr::addr_of_mut!((*target).marker).write(std::marker::PhantomData); }
        }
        true
    }
    fn vacant() -> Self { Self { chunks: [[0; 1024]; 12], marker: std::marker::PhantomData } }
}
pub struct WorksheetCaptureReceiver {
 authority: Option<Vec<u8>>, producer: Option<Vec<u8>>, ack: NativeResidentSuccessAck<ValueError>,
 source: Option<usize>, request: Option<(usize,u64)>, accepted: bool, checkpoint_unresolved: bool,
}
pub struct WorksheetCandidateSlot(bool);
impl WorksheetCandidateSlot { fn new() -> Self { Self(false) } }
pub struct RetainedCloneClose(bool);
impl RetainedCloneClose { fn vacant() -> Self { Self(false) } }
pub struct WorksheetCandidateFrontier {
 source: Option<Vec<u8>>, alias: Option<Vec<u8>>, capture: Option<Vec<u8>>, receiver: WorksheetCaptureReceiver,
 capture_failure: ManuallyDrop<Option<Vec<u8>>>, capture_accepted: bool, slot: WorksheetCandidateSlot,
 allocation: Option<Vec<u8>>, insertion: Option<Vec<u8>>, swap: Option<Vec<u8>>, held: ManuallyDrop<Option<Vec<u8>>>,
 returned: ManuallyDrop<Option<Box<Option<Vec<u8>>>>>, retirement: RetainedCloneClose, capture_flight: bool,
}
mod actual {
    use super::*;
    RECEIVER
    CANDIDATE
}
fn checked<T>(template: NativeSeedTemplate<T>) -> T {
    for cutoff in 0..=template.part_count() {
        let mut slot = MaybeUninit::uninit();
        for index in 0..cutoff {
            let bytes=unsafe { template.part_size(&mut slot,index) }.unwrap();
            assert!(bytes < 4096);
            assert!(unsafe { template.write_part(&mut slot,index) });
        }
        if cutoff==template.part_count() {
            assert!(unsafe { template.part_size(&mut slot,cutoff) }.is_none());
            assert!(!unsafe { template.write_part(&mut slot,cutoff) });
            return unsafe { slot.assume_init() };
        }
    }
    unreachable!()
}
fn main() {
    let candidate = checked(WorksheetCandidateFrontier::seed_template());
    let ordinary = WorksheetCandidateFrontier::default();
    for c in [candidate, ordinary] {
        assert!(c.source.is_none() && c.alias.is_none() && c.capture.is_none());
        assert!(c.allocation.is_none() && c.insertion.is_none() && c.swap.is_none());
        assert!(c.capture_failure.is_none() && c.held.is_none() && c.returned.is_none());
        assert!(!c.slot.0 && !c.retirement.0 && !c.capture_flight && !c.capture_accepted);
        let r = c.receiver;
        assert!(r.authority.is_none() && r.producer.is_none() && r.source.is_none() && r.request.is_none());
        assert!(!r.accepted && !r.checkpoint_unresolved);
        assert!(r.ack.chunks.iter().flatten().all(|byte| *byte == 0));
    }
}
""".replace("MACRO", macro).replace("RECEIVER", sources[0]).replace("CANDIDATE", sources[1])
rustc = next(iter(sorted((Path.home() / ".rustup/toolchains").glob("*/bin/rustc"))), None) or shutil.which("rustc")
with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    src = Path(directory) / "law.rs"
    src.write_text(law)
    binary = src.with_suffix("")
    subprocess.run([rustc, "--edition=2024", "-Awarnings", str(src), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual vacancy plans initialize a shaped 12 KiB receiver in funded subparts and match the typed default after every prefix.")
