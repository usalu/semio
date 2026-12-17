
"""🧪 Verify real original-turn framing against independent JSON parsers."""
from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-layer-record-cursor-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
for p,guard in manifest["bases"].items():
    path=Path(p)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None)==guard,p
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,(p,text) in enumerate(sources.items()) if p.endswith(".rs"))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
cases=json.loads((ticket/"canvas-record-span-cases-dec13.json").read_text())
decoder=json.JSONDecoder()
checked=0
with sqlite3.connect(":memory:") as engine:
    for label,seq,depth,body,json_spans,outcome in cases:
        if outcome!="complete": continue
        if seq:
            value=[]
            position=0
            while position<len(body):
                while position<len(body) and body[position].isspace(): position+=1
                if position==len(body): break
                record,after=decoder.raw_decode(body,position)
                assert json_spans[len(value)]==body[position:after],label
                value.append(record)
                position=after
        else:
            value=json.loads(body)
        packed="["+(",".join(json_spans))+"]"
        assert value==[json.loads(part) for part in json_spans],label
        rows=engine.execute("SELECT value FROM json_each(?) ORDER BY key",(packed,)).fetchall()
        assert [json.loads(row[0]) for row in rows]==value,label
        checked+=1
print(f"{checked} valid source cases matched Python JSON and SQLite {sqlite3.sqlite_version}",flush=True)

def literal(value):
    return json.dumps(value,ensure_ascii=False)
rows=[]
for label,seq,depth,body,spans,outcome in cases:
    values=",".join(literal(x) for x in (label,seq,depth,body))
    rows.append("("+values+",&["+(",".join(literal(s) for s in spans))+"],"+literal(outcome)+")")
cursor,=[text for path,text in sources.items() if "/🧮️canvas-layer-records/" in path]
source="mod cursor {\n"+cursor+"\n}\nconst CASES:&[(&str,bool,u8,&str,&[&str],&str)]=&["+(",".join(rows))+"];\n"+(ticket/"check-canvas-record-span-dec13.rs").read_text()
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build").resolve()
paths=[]
for d in sorted(cache.glob("*/*/out")):
    if d.is_dir(): paths.extend(["-L", "dependency="+str(d)])
for crate,hash in [("job","f407eafd877c74fe"),("value","c2fd20ac28986b25")]:
    package="semio-framework-"+crate
    prefix="semio_framework_"+crate
    for suffix in (".rmeta",".rlib"):
        file=cache/package/hash/"out"/("lib"+prefix+"-"+hash+suffix)
        paths+=["--extern",prefix+"="+str(file)]
binary=generated/("layer-span.exe" if sys.platform=="win32" else "layer-span")
response=generated/"layer-span.rsp"
try:
    response.write_text("\n".join(paths)+"\n")
    sp.run(rust+["--test","-A","dead_code","@"+str(response),"-","-o",str(binary)],input=source,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
    response.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
