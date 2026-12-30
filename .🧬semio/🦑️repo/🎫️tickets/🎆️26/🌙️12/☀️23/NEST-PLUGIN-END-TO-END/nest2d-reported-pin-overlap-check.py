from pathlib import Path
import json
import sqlite3
import subprocess
import tempfile

artifact = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*2d/*standards/*1/*subsets/*any"))
ops = next(artifact.glob("*editor/*operations"))
fixture = json.loads(next(ops.glob("*tests/*fixtures/reported-pin-overlap.json")).read_text())
source = (ops / "🦀️.rs").read_text()
function = source[source.index("pub fn adopts_reported_overlap"):source.index("/// 🛡️ Freezes the combined state")]
command = next(artifact.glob("*editor/*command-enum/🦀️.rs")).read_text().split("let mut outcome = dispatch(if handled_release", 1)[1]
assert command.index("operations::adopts_reported_overlap") < command.index("drive_turn(input")

stub = r"""
#![allow(dead_code, private_interfaces)]
use std::collections::BTreeSet;
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)] struct Nest2dInstanceKey(u32);
struct Nest2dPlacement { stock_id: &'static str, stock_copy: u32, pose: u32, pinned: bool }
enum CopyState2d { Waiting, Reserved, Placed { placement: Nest2dPlacement } }
struct CopyStateChange { key: Nest2dInstanceKey, expected: CopyState2d, replacement: CopyState2d }
struct ChangeCopyStates { changes: Vec<CopyStateChange> }
enum Nest2dMutation { ChangeCopyStates(ChangeCopyStates), Carry }
FUNCTION
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let state = |name: &str, pose, stock_id| match name {
        "waiting" => CopyState2d::Waiting,
        "reserved" => CopyState2d::Reserved,
        _ => CopyState2d::Placed { placement: Nest2dPlacement { stock_id, stock_copy: 0, pose, pinned: name == "pinned" } },
    };
    let change = CopyStateChange { key: Nest2dInstanceKey(0), expected: state(&args[0], 0, "sheet"), replacement: state(&args[1], args[2].parse().unwrap(), "sheet") };
    let mutation = Nest2dMutation::ChangeCopyStates(ChangeCopyStates { changes: vec![change] });
    let overlapping = [Nest2dInstanceKey(1), Nest2dInstanceKey(0), Nest2dInstanceKey(0)];
    let reported = if args[3] == "true" { &overlapping[..] } else { &overlapping[..1] };
    print!("{}", adopts_reported_overlap(&[Nest2dMutation::Carry, mutation], reported));
}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as work, sqlite3.connect(":memory:") as db:
    test = Path(work) / "check.rs"
    binary = test.with_suffix("")
    test.write_text(stub.replace("FUNCTION", function))
    subprocess.run(["rustup", "run", "stable", "rustc", "--edition", "2021", str(test), "-o", str(binary)], check=True)
    for case in fixture:
        args = (case["before"], case["after"], case["shift"], case["reported"])
        (expected,) = db.execute("select ?2='pinned' and ?4 and (?1!='placed' or ?3!=0)", args).fetchone()
        actual = subprocess.check_output([str(binary), *map(str, args[:3]), json.dumps(args[3])], text=True)
        assert actual == json.dumps(case["refused"]) == json.dumps(bool(expected)), case
print("Seven reported planar pin overlap cases match SQLite")
