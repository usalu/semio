from pathlib import Path
import contextlib, difflib, hashlib, io, json, runpy
T=Path(__file__).parent
G=T/"🗑️generated"
with contextlib.redirect_stdout(io.StringIO()):
    candidate=runpy.run_path(str(T/"ifc-bcf-artifact-bound-stage.py"))
changes=dict(candidate["changes"])
io=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs")
cargo=io.parent/"📦️packages/🦀️rust/Cargo.toml"
lock=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock")
for path in [io,cargo,lock]:
    if path not in changes: changes[path]=path.read_text()
def replace(path,old,new):
    text=changes[path]
    if text.count(old)!=1: raise ValueError(f"{path}: expected one anchor: {old[:90]}")
    changes[path]=text.replace(old,new,1)
replace(io,"pub use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf;", "pub use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf;\n\n#[path = \"🤝️paired/🦀️.rs\"]\npub mod ifc_bcf_pair;")
replace(io,"deserializer_entry::<ModelSnapshot, bcf::BcfIntoModel>(BIM_MODEL_DIALECT),", "deserializer_entry::<ModelSnapshot, bcf::BcfIntoModel>(BIM_MODEL_DIALECT),\n                    deserializer_entry::<ModelSnapshot, ifc_bcf_pair::PairIntoModel>(BIM_MODEL_DIALECT),")
anchor='semio-framework-deflate = { path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🗜️deflate/📦️packages/🦀️rust" }'
extra='\nsemio-framework-hash = { path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🔏️hash/📦️packages/🦀️rust" }\nsemio-framework-value-derive = { path = "../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/✨️derive/📦️packages/🦀️rust" }'
replace(cargo,anchor,anchor+extra)
text=changes[lock];start=text.index('name = "semio-s-artifact-bim-model-io"\n');end=text.index("\n[[package]]",start);section=text[start:end]
for name,after in [("semio-framework-hash","semio-framework-geometry"),("semio-framework-value-derive","semio-framework-value")]:
    add=f' "{name}",\n';anchor=f' "{after}",\n'
    if add in section or section.count(anchor)!=1 or text.count(f'name = "{name}"\n')!=1: raise ValueError(f"unexpected lock entry {name}")
    section=section.replace(anchor,anchor+add,1)
changes[lock]=text[:start]+section+text[end:]
new={io.parent/"🤝️paired/🦀️.rs":(T/"ifc-bcf-paired-reader.rs").read_text(),io.parent/"🤝️paired/🧬️schema/🔣️.json":(T/"ifc-bcf-pair-receipt.schema.json").read_text(),io.parent/"🤝️paired/🧬️schema/🔣️dialect.json":(T/"ifc-bcf-pair-dialect.json").read_text()}
for path in new:
    if path.exists(): raise ValueError(f"new target exists: {path}")
patch=[];hashes={}
for path,after in {**changes,**new}.items():
    before=path.read_text() if path.exists() else ""
    hashes[str(path)]={"pre":hashlib.sha256(before.encode()).hexdigest() if path.exists() else None,"post":hashlib.sha256(after.encode()).hexdigest()}
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path) if path.exists() else "/dev/null",tofile="b/"+str(path)))
base=(G/"ifc-bcf-ordinary-release.patch").read_bytes();at=base.rfind(b"diff --git a/")
if at<0 or b"GIT binary patch" not in base[at:]:raise ValueError("predicted binary delta missing")
output="".join(patch).encode()+base[at:]
(G/"ifc-bcf-combined-frontier.patch").write_bytes(output)
(G/"ifc-bcf-combined-frontier-hashes.json").write_text(json.dumps(hashes,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({"existing":len(changes),"new":len(new),"sha256":hashlib.sha256(output).hexdigest()},ensure_ascii=False))
