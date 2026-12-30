from pathlib import Path
import json
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
live = Path("🧰️framework/🔨️modules/🌱️value/📋️list/🦀️.rs").read_text()
def extract(anchor):
    a = live.index(anchor)
    assert live.find(anchor,a+1) == -1, anchor
    start, depth = live.index("{",a), 0
    for i, char in enumerate(live[start:],start):
        if char == "{":
            depth += 1
        if char == "}":
            depth -= 1
            if depth==0:
                return live[a:i+1]
    raise ValueError(anchor)

candidate = (ticket / "paged-leaf-borrowed-append.rs").read_text()
methods = "\n".join(map(extract, ["fn page_items(&self)", "fn height(&self)", "fn slot(index: usize, height: usize)", "pub fn has_reserved_slot(&self)", "pub fn next_push_depth_demand(&self)", "pub fn push_reserved_source_work_demand(&self)", "pub fn push_reserved_source_demand(&self)", "pub fn push_reserved_effect(&mut self,"]))
parts = [extract("enum Page<T>"), extract("pub struct PagedList<T, const N: usize>"), "impl<T,const N:usize> PagedList<T,N>{", methods,candidate,"}"]
template = (ticket / "paged-rgba-append-stubs.rs").read_text()
unit = template.split("// @EXTRACT@")[0] + "\n".join(parts)
unit += "\n" + template.split("fn full()",1)[1].split("fn prebuilt(",1)[0].join(["fn full()",""])
unit += "\nfn effect(" + template.split("fn effect(",1)[1].split("#[test]",1)[0]
db = sqlite3.connect(":memory:")
checked = []
for page, offset, length in json.loads((ticket/"paged-leaf-borrowed-vectors.json").read_text()):
    (count,) = db.execute("select max(0, min(4096-?, ?))",(offset,length)).fetchone()
    checked.append(f"exercise({page},{offset},{length},{count});")
unit += (ticket/"paged-leaf-borrowed-driver.rs").read_text().replace("TESTS", "\n".join(checked))
with tempfile.TemporaryDirectory(prefix="paged-leaf-borrowed-",dir=ticket/"🗑️generated") as d:
    work = Path(d)
    source = work / "leaf.rs"
    source.write_text(unit)
    out = work / ("leaf.exe" if sys.platform=="win32" else "leaf")
    rustc = ["rustup","run","nightly-2026-07-20","rustc","--edition=2021",str(source)]
    subprocess.run(rustc+["-O","--test","-o",str(out)],check=True)
    subprocess.run([str(out),"--nocapture"],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"leaf.rmeta")],check=True)
print(f"{len(checked)} SQLite page frontier and refusal cases passed")
