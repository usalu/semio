from hashlib import sha256
import json
from pathlib import Path
import tomllib
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
name="wgpu-canvas-compact-scope-original-turn-dec13"
parent=generated/"wgpu-sixteen-stage-composed-dec13.zip"
assert sha256(parent.read_bytes()).hexdigest()=="8e2d9d6d9068b50b87dd7623f918588e4e16b8218031208173e6970cf17672f9"
with ZipFile(parent) as z:
    chain=json.loads(z.read("stage.json"))
    lock=z.read("tree/Cargo.lock")

root=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎨️scene-canvas2d")
entry=root/"🦀️.rs"
package=root/"📦️packages/🦀️rust/Cargo.toml"
base_entry=entry.read_bytes()
assert sha256(base_entry).hexdigest()=="fcf459158cf7ac01bb4eacf6d5949045993bb3406c8f2bcefe2cad12bfef30b2"
base_package=package.read_bytes()
source={str(entry):base_entry.decode(),str(package):base_package.decode(),"Cargo.lock":lock.decode()}
bases={str(entry):sha256(base_entry).hexdigest(),str(package):sha256(base_package).hexdigest(),"Cargo.lock":chain["bases"]["Cargo.lock"]}
modules=[
    ("🧭️indexed-scope-planner","indexed_scope_planner","canvas-indexed-scope-planner-dec13.rs"),
    ("📦️compact-scope-buffer","compact_scope_buffer","canvas-compact-scope-buffer-dec13.rs"),
    ("🧰️compact-scope-build","compact_scope_build","canvas-compact-scope-build-dec13.rs"),
    ("📚️compact-scope-stack","compact_scope_stack","canvas-compact-scope-stack-dec13.rs")
]
def replace(text,old,new):
    assert text.count(old)==1,(old,text.count(old))
    return text.replace(old,new,1)
for folder,module,snippet in modules:
    relative=folder+"/🦀️.rs"
    p=root/relative
    assert not p.exists()
    text=(ticket/snippet).read_text()
    if module=="compact_scope_build":
        a=text.index("    /// 📥 Admits the original snapshot")
        b=text.index("    /// 📏 Quotes the next allocation",a)
        text=text[:a]+text[b:]
        for method in ("step","take_ready","cancel","close_step","take_cancelled"):
            text=replace(text,f"    pub fn {method}(",f"    fn {method}(")
        text+="\n"+(ticket/"canvas-compact-scope-original-turn-dec13.rs").read_text()
    source[str(p)]=text
    bases[str(p)]=None
    source[str(entry)]+=f'\n#[path = "{relative}"]\nmod {module};\n'
source[str(entry)]+="\npub use indexed_scope_planner::{CanvasCompactScopeOp, CanvasIndexedPlanError};\n"
source[str(entry)]+="pub use compact_scope_buffer::{CanvasCompactBufferError, CanvasCompactScopeBuffer};\n"
source[str(entry)]+="pub use compact_scope_build::{CanvasCompactScopeBuild, CanvasScopeBuildError, CanvasScopeBuildStep};\n"
anchor="semio-framework-job = { workspace = true }"
source[str(package)]=replace(source[str(package)],anchor,anchor+"\nsemio-framework-value = { workspace = true }")

head,tail=source["Cargo.lock"].split('[[package]]\nname = "semio-renderer-wgpu-scene-canvas2d"\n')
record,rest=tail.split("[[package]]",1)
anchor=' "semio-framework-job",\n'
assert '"semio-framework-value"' not in record
record=replace(record,anchor,anchor+' "semio-framework-value",\n')
source["Cargo.lock"]=head+'[[package]]\nname = "semio-renderer-wgpu-scene-canvas2d"\n'+record+"[[package]]"+rest
locked=tomllib.loads(source["Cargo.lock"])["package"]
assert "semio-framework-value" in next(p for p in locked if p["name"]=="semio-renderer-wgpu-scene-canvas2d")["dependencies"]

stage=dict(version=1,id=name,lane="agent",title="Admit Compact Canvas Scope Planning Under the Original Turn",bases=bases,
    dependencies={"Cargo.lock":dict(stage=parent.stem,sha256=sha256(lock).hexdigest())})
entries={"stage.json":json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
    **{"tree/"+p:text.encode() for p,text in source.items()}}
destination=generated/(name+".zip")
with ZipFile(destination,"w") as archive:
    for path,data in sorted(entries.items()):
        archive.writestr(ZipInfo(path),data,compress_type=ZIP_DEFLATED)
with ZipFile(destination) as archive:
    assert archive.testzip() is None
(generated/(name+"-scope.json")).write_text(json.dumps(dict(snapshot="1797043018788-000000-g1-server",paths=list(bases)),ensure_ascii=False))
print(sha256(destination.read_bytes()).hexdigest())
