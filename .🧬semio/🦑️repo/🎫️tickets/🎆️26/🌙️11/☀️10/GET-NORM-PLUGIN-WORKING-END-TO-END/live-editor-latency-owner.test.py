import json, re, sqlite3
from pathlib import Path
law=json.loads(Path(__file__).with_name("live-editor-latency-owner.json").read_text())
root=Path(law["owner"])
live=(root/"🎛️live-editor/🦀️.rs").read_text()
facade=(root/"🦀️.rs").read_text()
bench=(root/law["relative"]).read_text()
db=sqlite3.connect(":memory:")
assert db.execute("select instr(?,?)",(live,"mod latency_bench;")).fetchone()[0]==0
assert re.search(r'#\[cfg\(any\(test, feature = "compliance-testing"\)\)\]\s*#\[path = "'+re.escape(law["relative"])+r'"\]\s*pub mod latency_bench;',facade)
assert db.execute("select instr(?,?),instr(?,?)",(bench,"macro_rules! "+law["macro"],bench,"$crate::latency_bench::gate")).fetchone()[0]>0
assert "$crate::latency_bench::gate" in bench
print("latency macro and function remain under the public facade")
