import hashlib
import json
import re
import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
plugin = Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin')
policy = plugin/'🪜️maintenance-ladder/📥️staging/🚦️archive-stall-policy/🦀️.rs'
media = plugin/'🗃️document/🗄️document-archive-load/🦀️.rs'
fixture = policy.with_name('📥️receiving-progress.json')
inputs = {p: p.read_bytes() for p in (policy, media, fixture)}
laws = json.loads(inputs[fixture])
media_source = inputs[media].decode()
phase = re.search(r'pub enum ActiveDocumentArchiveLoadPhase \{.*?\n\}', media_source, re.S).group()
wait = re.search(r'(?<=#\[doc\(hidden\)\]\n)#\[derive\(Clone, Copy, Debug\)\]\npub struct StallWait.*?(?=\n/// 📊️)', media_source, re.S).group()

cases = '\n'.join(
    f'    check_wall({row["before"]}, {row["after"]}, {str(row["reset"]).lower()});'
    for row in laws['cases']
)
program = f'''
#![allow(dead_code)]
extern crate self as semio_plugin_document_media;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
{phase}
{wait}
#[path = "{policy.resolve()}"]
mod policy;
use policy::ArchiveStallTracker;
const COMPLETED: u64 = {laws["completed"]};
const WALL: u64 = {laws["wallUs"]};
fn check_wall(before: usize, after: usize, reset: bool) {{
    let mut tracker = ArchiveStallTracker::default();
    tracker.observe(Some(0));
    tracker.observe_poll(Some(0), COMPLETED, true);
    tracker.observe_receiving_advance(Some(before), Some(after));
    assert_eq!(!tracker.observe(Some(WALL)).expired, reset, "ladder {{before}} → {{after}}");
    assert_eq!(!tracker.observe_poll(Some(WALL), COMPLETED, true).expired, reset, "poll {{before}} → {{after}}");
}}
fn main() {{
{cases}
    let mut tracker = ArchiveStallTracker::default();
    let mut cursor = {laws["firstOffset"]};
    for tick in 0..{laws["movingPolls"]} {{
        tracker.observe_receiving_advance(Some(cursor), Some(cursor + 1));
        cursor += 1;
        assert!(!tracker.observe_poll(Some(tick), COMPLETED, true).expired);
    }}
    let poll_ceiling = {laws["pollCeiling"]};
    for count in 1..=poll_ceiling {{
        tracker.observe_receiving_advance(Some(cursor), Some(cursor));
        assert_eq!(tracker.observe_poll(Some(100), COMPLETED, true).expired, count == poll_ceiling);
    }}
    println!("ARCHIVE_WATCHDOG_PRODUCTION_POLICY_PASS wall_vectors={len(laws['cases'])} moving_polls={laws['movingPolls']} frozen_polls={laws['pollCeiling']}");
}}
'''
generated = ticket/'🗑️generated'
generated.mkdir(exist_ok=True)
source = generated/'raster-watchdog-probe.rs'
binary = generated/'raster-watchdog-probe'
source.write_text(program)
subprocess.run(
    ['repo','tools','exec','--light','rustup','--','run','nightly-2026-07-20',
     'rustc','--edition=2024','--crate-name','raster_watchdog_probe','-C','debuginfo=0',
     '-o',str(binary),str(source)],
    check=True,
)
subprocess.run([str(binary)], check=True)
for path, original in inputs.items():
    if path.read_bytes() != original:
        raise SystemExit(f'Source changed during watchdog probe: {path}')
    print(f'{hashlib.sha256(original).hexdigest()} {path}')
