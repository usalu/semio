
"""🧪 Exercise allocation-free scope custody from staged painter source."""
from hashlib import sha256
import json,re,sqlite3
from pathlib import Path
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-painter-inline-scopes-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    path,=manifest["bases"].keys()
    source=z.read("tree/"+path).decode()
assert sha256(Path(path).read_bytes()).hexdigest()==manifest["bases"][path]
with ZipFile(generated/"wgpu-group-renderer-composed-dec13.zip") as z:
    group,=[key for key in z.namelist() if key.endswith("group-alpha/🦀️.rs")]
    limit=int(re.search(r"pub const GROUP_ALPHA_DEPTH: usize = (\d+);",z.read(group).decode())[1])
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
sp.run(rust+["-Zparse-crate-root-only","-"],input=source,text=True,check=True)
cases=json.loads((ticket/"canvas-painter-inline-scope-cases-dec13.json").read_text())
with sqlite3.connect(":memory:") as oracle:
    for label,opens,mismatch,failed,starts,ends,depth in cases:
        got=oracle.execute("""SELECT begin_count, end_count, begin_count-end_count FROM (
          SELECT min(:opens,:limit) AS begin_count,
          (:opens>0 AND :opens<=:limit AND NOT :mismatch AND NOT :failed) AS end_count)
          """,dict(opens=opens,limit=limit,mismatch=mismatch,failed=failed)).fetchone()
        assert got==(starts,ends,depth),label
print(f"{len(cases)} scope cases matched SQLite {sqlite3.sqlite_version}",flush=True)

start=source.index("pub struct CanvasGroupPainter {")
end=source.index("\n}",start)+2
painter=source[start:end]
start=source.index("    pub fn new(",end)
end=source.index("    /// 🧩 Paints one plan operation",start)
constructor=source[start:end]
start=source.index("            CanvasScopeOp::Begin(scope) => {",end)
end=source.index("            CanvasScopeOp::Paint(index) =>",start)
arms=source[start:end]
harness=(ticket/"check-canvas-painter-inline-scopes-dec13.rs").read_text()+"\n"+painter+"\n"
harness+="impl CanvasGroupPainter {\n"+constructor+"\n"
harness+="fn execute_scope(&mut self, ctx: &mut Context) -> Result<(), CanvasCandidatePaintError> {let inner=self.inner; match &self.ops[self.index] {\n"+arms+"\n} Ok(()) } }\n"
harness+=f"pub const GROUP_ALPHA_DEPTH:usize={limit};\n"
harness+="const CASES:&[(&str,usize,bool,bool,usize,usize,usize)]=&["+(",".join("("+",".join(json.dumps(x) for x in row)+")" for row in cases))+"];\n"
binary=generated/("scope-inline.exe" if sys.platform=="win32" else "scope-inline")
try:
    sp.run(rust+["--test","-A","dead_code","-","-o",str(binary)],input=harness,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(harness.encode()).hexdigest())
