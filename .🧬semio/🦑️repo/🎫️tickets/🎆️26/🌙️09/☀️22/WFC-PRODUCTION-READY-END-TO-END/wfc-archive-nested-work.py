from pathlib import Path
import json
import os
import re
import sqlite3
import subprocess
import tomllib

root = Path(__file__).parent
rows = json.loads((root / "wfc-archive-nested-work.json").read_text())
with sqlite3.connect(":memory:") as db:
    answers = db.execute("""
        SELECT MAX(value ->> 1, 1), CASE WHEN value ->> 0 = 'nested' THEN value ->> 2 ELSE 1 END
        FROM json_each(?) ORDER BY CAST(key AS INTEGER)
    """, (json.dumps(rows),)).fetchall()
assert answers == [(row[3], row[4]) for row in rows]
dsl = Path("🧰️framework/🔨️modules/🗣️dsl")
contract = (dsl / "🧬️schema/🫴️receiving/📥️owned/🧬️contract/🦀️.rs").read_text()
enum = next(line for line in contract.splitlines() if line.startswith("pub enum OwnedAdvanceSelection"))
source = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/🫴️receiving/🦀️.rs").read_text()
start = source.index(" fn step_work_demand(")
end = source.index("\n fn step(", start)
step = source[start:end]
revision = os.environ.get("WFC_NESTED_WORK_REVISION", "unlabeled")
assert re.fullmatch(r"[a-z0-9-]+", revision)
if revision == "red-items":
    start_items = step.index(" fn step_item_demand(")
    step = step[:start_items] + " fn step_item_demand(&self,_source:&[u8],_body:usize)->Result<usize,ValueError>{Ok(1)}"
original = source[end:source.index(" fn step_in(", end)]
forwarded = re.search(r"binding\.advance_nested\(&mut self\.generic\.value,native,witness,body,([^,]+),grant_child\(grant\)\)", original)
assert forwarded, original
cases = ",".join(
    f'({selection},{work},{expected_work},{expected_items},{str(kind == "nested").lower()})'
    for kind, work, items, expected_work, expected_items in rows
    for selection in [f"OwnedAdvanceSelection::Local{{work:{work}}}" if kind == "local" else f"OwnedAdvanceSelection::Nested{{work:{work},items:{items}}}"]
)
rust = """#![allow(dead_code, unused_variables)]
#[derive(Clone, Copy, Debug)]
SELECTION
struct ValueError;
struct Owner(OwnedAdvanceSelection);
impl Owner {
    const STEP_WORK:u64 = 1;
    fn binding_selection(&self,_:usize)->Result<Option<OwnedAdvanceSelection>,ValueError> { Ok(Some(self.0)) }
SELECTED
    fn forwarded(&self, work:u64)->u64 { FORWARDED }
}
fn main() {
    for (selection, requested, expected, items, nested) in [CASES] {
        let owner = Owner(selection);
        assert_eq!(owner.step_work_demand(&[], 64).ok(), Some(expected), "{selection:?} needs {requested}");
        assert_eq!(owner.step_item_demand(&[], 64).ok(), Some(items), "{selection:?} needs {items} physical items");
        if nested { assert_eq!(owner.forwarded(requested), expected, "nested execution must receive its quote"); }
    }
}
""".replace("SELECTION", enum).replace("SELECTED", step).replace("FORWARDED", forwarded[1]).replace("CASES", cases)
out = root / "🗑️generated"
source_path = out / f"wfc-archive-nested-work-{revision}.rs"
executable = out / (f"wfc-archive-nested-work-{revision}.exe" if os.name == "nt" else f"wfc-archive-nested-work-{revision}")
source_path.write_text(rust)
repo = os.environ.get("SEMIO_REPO_BIN", "repo")
channel = tomllib.loads(Path("rust-toolchain.toml").read_text())["toolchain"]["channel"]
subprocess.run([repo, "capacity", "run", "--memory=128", "--", "rustup", "run", channel, "rustc", "--edition=2021", source_path, "-o", executable], check=True)
subprocess.run([executable], check=True)
print(f"{len(rows)} exact ordinal receiving Work and item quotes agree with SQLite")
