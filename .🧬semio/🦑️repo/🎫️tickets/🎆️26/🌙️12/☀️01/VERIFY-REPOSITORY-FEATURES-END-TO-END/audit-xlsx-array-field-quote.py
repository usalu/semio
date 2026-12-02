"""🧪 Run staged borrowed-field quotes with actual framework grant accounting."""

import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
reader = Path("🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🎟️source-reader")
physical_path = Path("🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📏️physical/🦀️.rs")
physical = physical_path.read_text().split("/// ⏳️ Pending retains")[0]
physical = "\n".join(line.replace(", serde::Serialize, serde::Deserialize", "")
                     for line in physical.splitlines()
                     if not line.startswith(("pub use", "#[serde", "pub const RETAINED_CLONE_")))
aliases = """
use std::mem::size_of;
use RetainedCloneGrant as Grant;
use RetainedCloneProgress as Progress;
use RetainedCloneStep as Step;
use RetainedWorkOutcome as Turn;
use RetirementDemand as Demand;
"""
shared = (reader / "🦀️.rs").read_text()
allocation = shared[shared.index("fn refused("):shared.index("impl PagedCommandReader {") if "impl PagedCommandReader {" in shared else shared.index("impl PagedCommandReader{")]
demand = re.findall(r"^ pub fn source_field_demand[^\n]+", shared, flags=re.MULTILINE)
assert len(demand) == 1
allocation += "struct PagedCommandReader;\nimpl PagedCommandReader {\n" + demand[0] + "\n}"
borrowed = (reader / "📖️borrowed/🦀️.rs").read_text()
borrowed = borrowed[borrowed.index("pub trait OriginalBinaryReadSource"):borrowed.index("impl OriginalBinaryReadSource for PagedCommandReader")] + borrowed[borrowed.index("pub struct OriginalBinarySlice"):]

atoms = (reader / "🔤️.rs").read_text()
atoms = "\n".join(line.replace(",semio_framework_value::RetireOwned", "")
                  for line in atoms.splitlines() if not line.startswith(("//!", "use super", "#[value")))
patch = (ticket / "xlsx-array-field-quote.patch").read_text()
for name, next_name in (("OriginalCommandVarint", "OriginalCommandField"), ("OriginalCommandField", None)):
    start = patch.index(" impl " + name + "{")
    end = patch.index(" impl " + next_name + "{", start) if next_name else len(patch)
    added = "\n".join(line[1:] for line in patch[start:end].splitlines() if line.startswith("+"))
    anchor = "impl " + name + "{"
    assert atoms.count(anchor) == 1 and "borrowed_next_demand(&self)" in added
    atoms = atoms.replace(anchor, anchor + "\n" + added)

fixture = json.loads((ticket / "xlsx-array-original-payload.json").read_bytes())
cases = [(list(bytes.fromhex(case["wire"])[3:]), case["fields"]) for case in fixture["valid"]]
long = "é" * 70
cases.append(([0x8c, 1, *long.encode(), 0, 0], [long, "", ""]))
rust_cases = ",\n".join(f"(&{wire}, {json.dumps(fields, ensure_ascii=False)})" for wire, fields in cases)

law = r"""
#[test]
fn each_borrowed_field_turn_meets_its_quote() {
    let cases: &[(&[u8], [&str; 3])] = &[__CASES__];
    for &(wire, fields) in cases {
        let mut reader_offset = 0;
        let mut field = OriginalCommandField::default();
        for expected in fields {
            let mut observed = None;
            while observed.is_none() {
                let (d, work) = field.borrowed_next_demand();
                let grant = Grant {
                    maximum_items: 1, maximum_copy_bytes: d.copy_bytes,
                    maximum_capacity_bytes: d.capacity_bytes,
                    maximum_release_bytes: d.release_bytes, maximum_depth: d.depth,
                };
                let transfer = field.bytes().is_some();
                let mut advance = |grant, work| if transfer {
                    field.transfer_text_source_step(&mut observed, grant, work)
                } else {
                    field.step(&mut OriginalBinarySlice::new(wire, &mut reader_offset).unwrap(), wire.len(), true, grant, work)
                };
                let low_fuel = advance(grant, work - 1);
                assert_eq!(low_fuel.work, 0);
                assert_eq!(low_fuel.result.unwrap().progress(), Progress::default());
                let low_copy = advance(Grant { maximum_copy_bytes: d.copy_bytes - 1, ..grant }, work);
                assert_eq!(low_copy.work, 0);
                assert_eq!(low_copy.result.unwrap().progress(), Progress::default());
                if d.capacity_bytes > 0 {
                    assert_eq!(d.capacity_bytes, expected.len());
                    let low_capacity = advance(Grant { maximum_capacity_bytes: d.capacity_bytes - 1, ..grant }, work);
                    assert_eq!(low_capacity.work, 0);
                    assert_eq!(low_capacity.result.unwrap().progress(), Progress::default());
                }
                let actual = advance(grant, work);
                assert_eq!(actual.work, u128::from(work));
                let progress = actual.result.unwrap().progress();
                assert!(progress.fits(grant));
                assert_eq!(progress.copied_bytes, d.copy_bytes);
                assert_eq!(progress.retained_capacity_bytes, d.capacity_bytes);
            }
            assert_eq!(observed.as_deref(), Some(expected));
        }
        assert_eq!(reader_offset, wire.len());
    }
}
""".replace("__CASES__", rust_cases)

rustc = shutil.which("rustc")
assert rustc is not None
with tempfile.TemporaryDirectory(prefix="field-quote-", dir=ticket / "🗑️generated") as work:
    source = Path(work) / "law.rs"
    source.write_text("\n\n".join([physical, aliases, allocation, borrowed, atoms, law]), encoding="utf-8")
    executable = Path(work) / ("law.exe" if sys.platform == "win32" else "law")
    subprocess.run([rustc, "--edition=2021", "--test", str(source), "-o", str(executable)], check=True, timeout=30)
    subprocess.run([str(executable), "--nocapture"], check=True, timeout=10)
