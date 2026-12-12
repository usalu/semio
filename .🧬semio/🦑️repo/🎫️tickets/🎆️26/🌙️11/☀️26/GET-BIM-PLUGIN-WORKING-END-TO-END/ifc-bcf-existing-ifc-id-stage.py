from pathlib import Path
import contextlib, difflib, hashlib, io, json, runpy
T=Path(__file__).parent
with contextlib.redirect_stdout(io.StringIO()): d=runpy.run_path(str(T/"ifc-bcf-artifact-bound-stage.py"))
changes=d["changes"]
root=Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io")
ifc=root/"📤️export/🏗️ifc"
def rep(path,old,new):
 s=changes[path]
 if s.count(old)!=1: raise ValueError(f"anchor {path}: {old[:80]} found {s.count(old)}")
 changes[path]=s.replace(old,new,1)
context=ifc/"🧾️context/🦀️.rs"
rep(context,"self.ifc.rooted_authored(entity, id,","self.ifc.rooted(entity, id,")
rep(context,"let guid = writer::authored_global_id(id);\n        let _ = (entity, key);","let guid = writer::global_id(&format!(\"{entity}:{key}\"));")
wall=ifc/"🧷️wall-sweeps/🦀️.rs"
rep(wall,"x.ifc.rooted_authored(\"IFCMEMBER\", id,","x.ifc.rooted(\"IFCMEMBER\", &key,")
for relative in ["🏠️spaces/🦀️.rs","🏘️zoning/🦀️.rs","🏛️spatial/🦀️.rs"]:
 p=ifc/relative
 if "rooted_authored" not in changes[p]:raise ValueError(p)
 changes[p]=changes[p].replace("rooted_authored","rooted")
writer=ifc/"🧰️writer/🦀️.rs"
if writer not in changes:raise ValueError("writer missing")
changes.pop(writer)
bcf=root/"💬️bcf/🦀️.rs";unit=bcf.parent/"🧪️tests/🔬️unit/🦀️.rs"
for p in [bcf,unit]:
 if "authored_global_id" not in changes[p]:raise ValueError(p)
 changes[p]=changes[p].replace("authored_global_id","global_id")
viewer=ifc/"🧪️tests/🔭️schema4/🦀️.rs"
old="""        use semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::{authored_global_id, global_id};
        assert_eq!(authored_global_id("sr-main"), "14GaSEjrNjQ9oO4CQ50FkD");
        assert_eq!(global_id("IFCSTAIRFLIGHT:sr-main:flight0"), "3TyxYvCBjsqOpPdyQlF7pY");
        assert_ne!(authored_global_id("sr-main:flight0"), global_id("IFCSTAIRFLIGHT:sr-main:flight0"));"""
rep(viewer,old,"        assert_ne!(storey, \"\");")
rep(viewer, '        assert_eq!(storey.as_str(), "2LH4_RD_Ixgw3TL2f_$1Kl");', '        assert_eq!(storey, &semio_s_artifact_bim_model_examples::standards::v1::subsets::any::io::export::ifc::writer::global_id("IFCBUILDINGSTOREY:st-ground"));')
sha=lambda b:hashlib.sha256(b).hexdigest()
patch=[];hashes={}
for p,after in changes.items():
 before=p.read_text();hashes[str(p)]={"pre":sha(before.encode()),"post":sha(after.encode())};patch.extend(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),fromfile="a/"+str(p),tofile="b/"+str(p)))
g=T/"🗑️generated";data="".join(patch).encode();(g/"ifc-bcf-existing-ifc-id.patch").write_bytes(data);(g/"ifc-bcf-existing-ifc-id-hashes.json").write_text(json.dumps(hashes,ensure_ascii=False,indent=2)+"\n");print(json.dumps({"files":len(changes),"patchSha256":sha(data),"binaryGoldenIncluded":False}))
