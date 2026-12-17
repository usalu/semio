from pathlib import Path, PurePosixPath
from hashlib import sha256
import collections
import json
import os
import stat
import tarfile

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
manifest=json.loads((generated/"clipboard-ingress-typechecked-inputs.json").read_text())
archive=generated/manifest["archive"]
digest=lambda value:sha256(value).hexdigest()
archive_bytes=archive.read_bytes()
assert digest(archive_bytes)==manifest["sha256"]
rows=manifest["paths"]
with tarfile.open(archive,mode="r:gz") as package:
    members=package.getmembers()
    names=[member.name for member in members]
    assert len(set(names))==len(names)
    assert all(member.isfile() for member in members)
    assert all(not PurePosixPath(name).is_absolute() and ".." not in PurePosixPath(name).parts for name in names)
    stage=json.load(package.extractfile("stage.json"))
    assert set(stage["bases"])==set(rows)
    assert all(stage["bases"][path]==entry["base"] for path,entry in rows.items())
    deleted={path for path,entry in rows.items() if entry["candidate"] is None}
    assert set(stage["deletes"])==deleted
    expected={"stage.json"}|{"tree/"+path for path,entry in rows.items() if entry["candidate"] is not None}
    assert set(names)==expected
    for path,entry in rows.items():
        if entry["candidate"] is not None:
            assert digest(package.extractfile("tree/"+path).read())==entry["candidate"],path

def sample(root,path):
    file=root/path
    try:
        before=file.lstat()
        if not stat.S_ISREG(before.st_mode):return {"kind":"non-regular"}
        value=digest(file.read_bytes())
        after=file.lstat()
        identity=lambda s:(s.st_dev,s.st_ino,s.st_mode,s.st_size,s.st_mtime_ns,s.st_ctime_ns)
        if identity(before)!=identity(after):return {"kind":"changed-during-read"}
        return {"kind":"file","sha256":value,"executable":bool(before.st_mode&0o111)}
    except FileNotFoundError:
        return {"kind":"absent"}
    except OSError as error:
        return {"kind":"unreadable","error":type(error).__name__}

def classify(entry,sample):
    if sample["kind"] not in ("file","absent"):return sample["kind"]
    value=sample.get("sha256")
    if value==entry["candidate"]:return "candidate"
    if value==entry["base"]:return "base"
    return "absent" if sample["kind"]=="absent" else "different"

root=Path.cwd()
receivers={"live":root,"fe":Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b"),"bcf":Path("/Users/ueli/.lv/o/3f08/st-agent-bcf783")}
result={}
for name,base in receivers.items():
    if not base.is_dir():
        result[name]={"available":False}
        continue
    first={path:sample(base,path) for path in rows}
    second={path:sample(base,path) for path in rows}
    facts={path:{"base":entry["base"],"candidate":entry["candidate"],"current":second[path],"classification":classify(entry,second[path]),"stable":first[path]==second[path]} for path,entry in rows.items()}
    result[name]={"available":True,"counts":dict(collections.Counter(fact["classification"] for fact in facts.values())),"unstable":sum(not fact["stable"] for fact in facts.values()),"paths":facts}

units=lambda text:len(text.encode("utf-16-le"))//2
candidate_stage=(generated/"s"/"tree").absolute()
longest=max(((units(str(candidate_stage/path)),path) for path in rows),key=lambda x:x[0])
proof={"version":1,"archive":manifest["archive"],"archiveSha256":manifest["sha256"],"archiveMembers":len(names),"writes":len(rows)-len(deleted),"deletes":sorted(deleted),"stageTreeRoot":str(candidate_stage),"maximumStagePathUtf16":longest[0],"maximumStagePath":longest[1],"receivers":result}
output=generated/"short-ingress-handoff-proof.json"
output.write_text(json.dumps(proof,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({"archiveVerified":True,"writes":proof["writes"],"deletes":len(deleted),"maximumStagePathUtf16":longest[0],"receivers":{k:{"available":v["available"],"counts":v.get("counts"),"unstable":v.get("unstable")} for k,v in result.items()}},ensure_ascii=False))
