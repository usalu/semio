"""🔤 Verify XLSX formula transport with current retained UTF-8 method bodies."""

from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source = Path("🧰️framework/🔨️modules/🌱️value/📝️text/🚶️utf8/🦀️.rs").read_text()
page = next(line for line in source.splitlines() if line.startswith("fn page("))
buffer = source[source.index("pub struct RetainedUtf8Buffer"):source.index(" pub fn close_demand")]
end = source[source.index(" pub fn terminal_is_empty"):].strip()
program = generated / "xlsx-formula-buffer.rs"
binary = generated / ("xlsx-formula-buffer.exe" if sys.platform == "win32" else "xlsx-formula-buffer")
shims = r'''
#![allow(dead_code, private_interfaces)]
use std::mem::{ManuallyDrop, size_of};
#[derive(Debug)]
struct ValueError;
enum ValueRefusalKind { AllocationFailed }
impl ValueError {
    fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self }
    fn with_retained_progress(self, _: RetainedCloneProgress) -> Self { self }
}
fn invalid(_: &'static str) -> ValueError { ValueError }
#[derive(Default)]
struct RetainedCloneClose;
impl RetainedCloneClose { fn is_empty(&self) -> bool { true } }
#[derive(Clone, Copy, Default)]
struct RetirementDemand { copy_bytes: usize, capacity_bytes: usize, release_bytes: usize, depth: usize }
#[derive(Clone, Copy)]
struct RetainedCloneGrant {
    maximum_items: usize, maximum_copy_bytes: usize, maximum_capacity_bytes: usize,
    maximum_release_bytes: usize, maximum_depth: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct RetainedCloneProgress { copied_items: usize, copied_bytes: usize, retained_capacity_bytes: usize, released_bytes: usize }
impl RetainedCloneProgress {
    fn fits(self, grant: RetainedCloneGrant) -> bool {
        self.copied_items <= grant.maximum_items && self.copied_bytes <= grant.maximum_copy_bytes
            && self.retained_capacity_bytes <= grant.maximum_capacity_bytes && self.released_bytes <= grant.maximum_release_bytes
    }
}
fn retained_clone_grant_admits(grant: RetainedCloneGrant, demand: RetirementDemand) -> bool {
    grant.maximum_items >= 1 && grant.maximum_copy_bytes >= demand.copy_bytes
        && grant.maximum_capacity_bytes >= demand.capacity_bytes && grant.maximum_release_bytes >= demand.release_bytes
        && grant.maximum_depth >= demand.depth
}
'''
check = r'''
fn grant(d: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes,
        maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes,
        maximum_depth: d.depth }
}
fn main() {
    let command = std::env::args().nth(1).unwrap();
    let max_turns: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let text = command.strip_prefix('=').unwrap();
    let mut buffer = RetainedUtf8Buffer::new(text.len());
    let reserve = buffer.reserve_demand();
    assert_eq!(buffer.reserve(RetainedCloneGrant { maximum_capacity_bytes: text.len()-1, ..grant(reserve) }).unwrap(), Default::default());
    assert_eq!(buffer.len(), 0);
    let birth = buffer.reserve(grant(reserve)).unwrap();
    assert_eq!(birth.retained_capacity_bytes, text.len());
    let mut offset = 0;
    let mut steps = 0;
    let mut visible = false;
    while offset < text.len() {
        let demand = buffer.append_demand(text, offset).unwrap();
        let refused = buffer.append(text, offset, RetainedCloneGrant { maximum_copy_bytes: demand.copy_bytes-1, ..grant(demand) }).unwrap();
        assert_eq!((refused.end_byte, refused.progress), (offset, Default::default()));
        let step = buffer.append(text, offset, grant(demand)).unwrap();
        assert!(step.progress.fits(grant(demand)));
        assert_eq!(text[offset..step.end_byte].chars().count(), 1);
        visible |= text[offset..step.end_byte].chars().any(|c| !c.is_whitespace());
        offset = step.end_byte;
        steps += 1;
        assert!(steps <= max_turns);
    }
    let take = buffer.take_demand().unwrap();
    assert!(buffer.take(RetainedCloneGrant { maximum_items: 0, ..grant(take) }).unwrap().is_none());
    let (owned, progress) = buffer.take(grant(take)).unwrap().unwrap();
    assert!(progress.fits(grant(take)));
    assert_eq!(owned, text);
    buffer.begin_close();
    assert!(buffer.terminal_is_empty());
    println!("{steps} {} {}", owned.len(), u8::from(visible));
}
'''
program.write_text("\n".join((shims, page, buffer, end, check)), encoding="utf-8")
subprocess.run(["rustup", "run", "nightly-2026-07-20", "rustc",
                "--edition=2021", str(program), "-o", str(binary)], check=True)
rows = [" \u3000\t", "   A1+1 ", 'SUM("🧱終")', ' ("🧱終"&A1) '.replace("A1", "A1+A2") * 500]
for text in rows:
    finished = subprocess.run([str(binary), f"={text}", str(len(text))], check=True, text=True, capture_output=True)
    assert finished.stdout.strip() == f"{len(text)} {len(text.encode('utf-8'))} {int(bool(text.strip()))}"
print(f"Verified {len(rows)} formula copy and ownership transfers against Python Unicode")
