"""🧬 Reproduce Jco lifting ownership for a canonical nested byte list."""
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess,json
T=Path(__file__).resolve().parent
wat=r"""(component
 (core module $m
  (memory (export "memory") 1)
  (data (i32.const 0) "\10\00\00\00\02\00\00\00")
  (data (i32.const 16) "\20\00\00\00\03\00\00\00\30\00\00\00\02\00\00\00")
  (data (i32.const 32) "abc")
  (data (i32.const 48) "de")
  (func (export "read") (result i32) i32.const 0))
 (core instance $i (instantiate $m))
 (type $bytes (list u8))
 (type $pages (list $bytes))
 (type $read (func (result $pages)))
 (func (export "read") (type $read) (canon lift (core func $i "read") (memory (core memory $i "memory")))))"""
with TemporaryDirectory(prefix="jco-nested-",dir=T/"🗑️generated") as d:
 out=Path(d);(out/"nested.wat").write_text(wat)
 def run(args):subprocess.run(["repo","tools","exec","--light","jco","--",*args],check=True,cwd=out)
 run(["parse","nested.wat","-o","nested.wasm"])
 run(["transpile","nested.wasm","-o","bundle","--base64-cutoff","100000","--no-typescript"])
 files=list((out/"bundle").glob("*.js"));assert len(files)==1,files
 generated=files[0].read_text();print("lift snippets",*[l.strip() for l in generated.splitlines() if ".buffer.slice(" in l],flush=True)
 (out/"test.mjs").write_text("""import { read } from './bundle/nested.js';\nconst pages=read();if(pages.length!==2||pages[0].join()!=\"97,98,99\"||pages[1].join()!=\"100,101\"||pages[0].buffer===pages[1].buffer||pages.some(p=>p.byteOffset!==0||p.byteLength!==p.buffer.byteLength))throw Error(\"nonexclusive lift\");console.log(JSON.stringify({pages:pages.length,lengths:pages.map(p=>p.length),distinct:pages[0].buffer!==pages[1].buffer,fullSpan:pages.every(p=>p.byteOffset===0&&p.byteLength===p.buffer.byteLength)}));\n""")
 subprocess.run(["repo","tools","exec","--light","bun","--","run","./test.mjs"],check=True,cwd=out)
