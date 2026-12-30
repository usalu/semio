from pathlib import Path
import sqlite3,tomllib
r=Path("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface")
a=(r/"🫧️live-lanes/🎛️editor-wiring/🦀️.rs").read_text(); b=(r/"🏭️command-and-tool-job-macros/🦀️.rs").read_text();m=tomllib.loads((r/"🎛️live-editor/📦️packages/🦀️rust/Cargo.toml").read_text()); db=sqlite3.connect(":memory:")
for s,n in [(a,"LiveCommand::parse(\"evaluateUnits\", args)"),(b,"EvaluateUnitsArguments::from_action(args)")]:
 assert db.execute("select instr(?,?)",(s,n)).fetchone()[0]>0,n
assert "semio-framework-dsl-record-derive" in m["dependencies"]
assert "semio-framework-dsl-record" in m["dependencies"]
assert db.execute("select instr(?,?)",(b,"units_json: args.and_then")).fetchone()[0]==0
print("evaluation wiring: 5 checks passed")
