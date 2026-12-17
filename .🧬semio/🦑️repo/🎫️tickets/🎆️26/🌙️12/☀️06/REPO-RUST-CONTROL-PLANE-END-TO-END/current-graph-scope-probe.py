"""🧾 Compare the native current graph output law with its neutral fixture."""
from pathlib import Path
import json
import subprocess
import sys
import tempfile

root=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents")
rows=json.loads((root/"🧪️tests/stale-current-assembly.json").read_bytes())
source=(root/"current_assembly.rs").read_text()
start=source.index("pub enum OutputScope<")
predicate=source.index("    fn accepts(",start)
end=source.index("    fn require_manifest(",predicate)
scope=source[start:end]+"}\n"
queries=(root.parent.parent.parent/"🗂️queries/🦀️.rs").read_text()
assert "native_graph::seal(" not in queries
witnesses={
    "whole-stdout":"OutputScope::WholeStdout", "whole-report":"OutputScope::WholeReport",
    "project-stdout":'OutputScope::Project {name:"a",report:false}',
    "project-report":'OutputScope::Project {name:"a",report:true}',
    "task-inputs":'OutputScope::TaskInputs {name:"a:build"}',
    "selected-frames":'OutputScope::Frames {names:&["a"],manifest:&manifest}',
}
bool_rs=lambda value:str(bool(value)).lower()
checks=[]
for i,row in enumerate(rows):
    report=row["output"].endswith("-report")
    assert row["accept"] == (not row["stale"] or not report or bool(row.get("heldPublication")))
    expression=witnesses[row["output"]]
    options=", ".join(bool_rs(value) for value in (row["stale"],row.get("heldPublication")))
    checks.append(f'assert_eq!(({expression}).accepts({options}),{bool_rs(row["accept"])},"fixture row {i}");')
program="use std::cell::OnceCell;\n"+scope+"fn main(){\nlet manifest=OnceCell::new();\n"+"\n".join(checks)+"\n}\n"
generated=Path(__file__).parent/"🗑️generated"
with tempfile.TemporaryDirectory(dir=generated,prefix="ga-") as directory:
    work=Path(directory)
    executable=work/"scope"
    subprocess.run([Path(sys.argv[1]),"--edition=2021","-","-o",executable],input=program,text=True,check=True)
    subprocess.run([executable],check=True)
print("Python and the actual Rust graph scope matched",len(rows),"fixture rows")
