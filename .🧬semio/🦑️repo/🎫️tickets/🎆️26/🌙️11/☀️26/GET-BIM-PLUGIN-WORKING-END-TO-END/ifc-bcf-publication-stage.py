from pathlib import Path
import contextlib,difflib,hashlib,io,json,runpy
T=Path(__file__).parent;G=T/"🗑️generated"
with contextlib.redirect_stdout(io.StringIO()):base=runpy.run_path(str(T/"ifc-bcf-combined-frontier-stage.py"))
changes=dict(base["changes"]);new=dict(base["new"])
io=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs")
pair=io.parent/"🤝️paired/🦀️.rs"
anchor="                    serializer_entry::<ModelSnapshot, ModelIntoIfcBackedBcf>(BIM_MODEL_DIALECT),"
if changes[io].count(anchor)!=1:raise ValueError("paired serializer registration anchor changed")
changes[io]=changes[io].replace(anchor,anchor+"\n                    serializer_entry::<ModelSnapshot, ifc_bcf_pair::ModelIntoIfcBcfPair>(BIM_MODEL_DIALECT),",1)
marker="/// 🚪️ Registered decoder for the explicit paired artifact."
if new[pair].count(marker)!=1:raise ValueError("paired reader anchor changed")
new[pair]=new[pair].replace(marker,(T/"ifc-bcf-paired-producer.rs").read_text()+"\n"+marker,1)+"\n"+(T/"ifc-bcf-paired-producer-tests.rs").read_text()
new[io.parent/"🤝️paired/🧬️schema/📤️publication.json"]=(T/"ifc-bcf-publication-contract.json").read_text()
new[io.parent/"🤝️paired/🧪️tests/🔣️publication.json"]=(T/"ifc-bcf-publication-vectors.json").read_text()
for path in new:
    if path.exists():raise ValueError(f"new target exists: {path}")
patch=[];hashes={}
for path,after in {**changes,**new}.items():
    before=path.read_text() if path.exists() else ""
    hashes[str(path)]={"pre":hashlib.sha256(before.encode()).hexdigest() if path.exists() else None,"post":hashlib.sha256(after.encode()).hexdigest()}
    patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(path) if path.exists() else "/dev/null",tofile="b/"+str(path)))
release=(G/"ifc-bcf-ordinary-release.patch").read_bytes();at=release.rfind(b"diff --git a/")
if at<0 or b"GIT binary patch" not in release[at:]:raise ValueError("predicted binary delta missing")
output="".join(patch).encode()+release[at:]
(G/"ifc-bcf-publication-frontier.patch").write_bytes(output)
(G/"ifc-bcf-publication-frontier-hashes.json").write_text(json.dumps(hashes,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({"existing":len(changes),"new":len(new),"sha256":hashlib.sha256(output).hexdigest()},ensure_ascii=False))
