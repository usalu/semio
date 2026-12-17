from pathlib import Path
import re,subprocess,os
root=Path.cwd();stage=Path('/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/trace-joint');tree=Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene")
source=(stage/"tree"/tree/"📋️prepare/🦀️.rs").read_text();selection=(root/tree/"📋️prepare/🧭️selection/🦀️.rs").resolve()
source=source.replace('#[path="🧭️selection/🦀️.rs"]','#[path="'+str(selection)+'"]')
probe=stage/"prepare-probe.rs";probe.write_text(source)
lib=(root/tree/"🦀️.rs").read_text()
def repl(m):
 rel=m.group(1)
 candidate=stage/"tree"/tree/rel
 target=probe if rel=="📋️prepare/🦀️.rs" else candidate if rel=="🔀️booleans/🦀️.rs" and candidate.is_file() else root/tree/rel
 return '#[path = "'+str(target.resolve())+'"]'
lib=re.sub(r'#\[path = "([^"]+)"\]',repl,lib)
libs=root/".cache/b/r/m/u/l/p43afb/debug/build"
names=["semio-framework-job","semio-framework-2d","semio-framework-2d-text-font","semio-framework-2d-text-font-catalog","semio-framework-2d-text-font-run","semio-framework-2d-text-font-shape-unicode","semio-framework-dsl-record","semio-framework-dsl-record-derive","semio-os-kernel","semio-framework-pack-json","semio-framework-pixels","semio-framework-schema","semio-framework-value","semio-framework-value-persistent","semio-framework-value-derive","semio-s-artifact-draw-drawing-geometry","semio-s-artifact-draw-drawing-model","semio-s-artifact-draw-drawing-scene-support"]
t=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated"
rsp=(t/"draw-worker-real.rsp").read_text().splitlines();args=[];known={}
for i,row in enumerate(rsp):
 if row=="-L" and i+1<len(rsp):args+=["-L",rsp[i+1]]
 if "=" in row and row.startswith("semio_"):known[row.split("=",1)[0]]=row.split("=",1)[1]
for n in names:
 key=n.replace("-","_")
 if key in known:val=Path(known[key])
 else:
  xs=list((libs/n).glob("*/out/*.rmeta")) or list((libs/n).glob("*/out/*.dylib"))
  assert xs,(n,"missing");val=xs[0]
 args+=["--extern",key+"="+str(val)]
 if val.suffix==".rmeta" and val.with_suffix(".rlib").exists():args+=["--extern",key+"="+str(val.with_suffix(".rlib"))]
(stage/"probe.rsp").write_text("\n".join(args)+"\n")
rust=root/".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
run=subprocess.run([str(rust),"--edition=2024","--crate-type=rlib","--crate-name","semio_s_artifact_draw_drawing_scene","-C","debuginfo=0","-o","/Volumes/draw-trace-joint/libsemio_s_artifact_draw_drawing_scene.rlib","-","@"+str(stage/"probe.rsp")],input=lib,text=True,capture_output=True,env={**os.environ,"TMPDIR":"/Volumes/draw-trace-joint"})
print("typecheck",run.returncode);print(run.stderr[-12000:])
