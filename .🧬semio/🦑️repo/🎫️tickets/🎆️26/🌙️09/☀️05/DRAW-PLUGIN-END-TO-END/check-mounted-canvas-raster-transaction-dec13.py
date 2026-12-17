
"""🧪 Exercise actual frame ingress orchestration under a genuine original job caller."""
from hashlib import sha256
import json
from pathlib import Path
import subprocess as sp
import sys
from zipfile import ZipFile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-mounted-canvas-raster-transaction-dec13"
with ZipFile(generated/(name+".zip")) as z:
    manifest=json.loads(z.read("stage.json"))
    sources={p:z.read("tree/"+p).decode() for p in manifest["bases"]}
for p,guard in manifest["bases"].items():
    path=Path(p)
    assert (sha256(path.read_bytes()).hexdigest() if path.exists() else None)==guard,p
frame,=[src for path,src in sources.items() if "/🧺️mounted-canvas-rasters/" in path]
transaction,=[src for path,src in sources.items() if "/🧺️mounted-canvas-rasters/" not in path]
begin=transaction.index("AppFrameTransactionPhase::RasterUploads => {")
assert begin<transaction.index("self.mounted_canvas_rasters.step(partial, context)",begin)<transaction.index("take_ui_image_upload()",begin)
close=transaction.index("    pub fn close_step(")
assert transaction.index("self.mounted_canvas_rasters.close_step(cx)",close)<transaction.index("self.after_chrome.as_mut()",close)
context=frame.index("if let Some(active) = self.active.as_mut()")
assert context<frame.index("active.conversion.terminal_is_empty()",context)<frame.index("acknowledge_mounted_canvas_rasters(&mut frame.frame_effects",context)
rust=["repo","tools","exec","--light","rustc","--","--edition=2024"]
parsed="\n".join(f"mod source_{k} {{\n{text}\n}}" for k,text in enumerate(sources.values()))
sp.run(rust+["-Zparse-crate-root-only","-"],input=parsed,text=True,check=True)
print("Two guarded transaction paths parsed; frame ownership ordering checked",flush=True)

source=("mod frame {\n"+frame+"\n}\n"+(ticket/"check-mounted-canvas-raster-transaction-dec13.rs").read_text())
cache=Path(".cache/b/r/m/u/l/p43afb/debug/build").resolve()
paths=[]
for d in sorted(cache.glob("*/*/out")):
    if d.is_dir(): paths.extend(["-L", "dependency="+str(d)])
choices={}
for short in ("job","value"):
    pkg=cache/("semio-framework-"+short)
    choices[short]=sorted(pkg.glob("*/out/*.rlib"),reverse=True)
    assert choices[short],pkg
binary=generated/("mount-raster-turn.exe" if sys.platform=="win32" else "mount-raster-turn")
meta=generated/"mount-raster-turn.rmeta"
response=generated/"mount-raster-turn.rsp"
args=["--test","-A","dead_code","@" + str(response),"-"]
compiled=None
try:
    failures=[]
    for job in choices["job"]:
        for value in choices["value"]:
            rsp=paths+["--extern","semio_framework_job="+str(job.with_suffix(".rmeta")),"--extern","semio_framework_job="+str(job),"--extern","semio_framework_value="+str(value.with_suffix(".rmeta")),"--extern","semio_framework_value="+str(value)]
            response.write_text("\n".join(rsp)+"\n")
            attempt=sp.run(rust+args+["--emit=metadata","-o",str(meta)],input=source,text=True,stdout=sp.PIPE,stderr=sp.STDOUT)
            if attempt.returncode==0:
                compiled=(job,value)
                break
            failures.append((job.name,value.name,attempt.stdout[-5200:]))
        if compiled:break
    if not compiled:
        for fail in failures: print(fail)
        raise RuntimeError("no coherent cached job and value dependency pair")
    print("Selected",*(p.name for p in compiled),flush=True)
    sp.run(rust+args+["-o",str(binary)],input=source,text=True,check=True)
    sp.run([str(binary.resolve()),"--nocapture"],check=True)
finally:
    binary.unlink(missing_ok=True)
    meta.unlink(missing_ok=True)
    response.unlink(missing_ok=True)
print("Native harness SHA-256",sha256(source.encode()).hexdigest())
