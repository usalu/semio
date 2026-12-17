from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED
import json
import sys

def checked(path):
    before=path.lstat()
    assert path.is_file() and not path.is_symlink() and before.st_size < 1048576
    value=path.read_bytes()
    after=path.lstat()
    assert (before.st_dev,before.st_ino,before.st_mtime_ns,before.st_ctime_ns,before.st_size)==(after.st_dev,after.st_ino,after.st_mtime_ns,after.st_ctime_ns,after.st_size)
    assert len(value)==after.st_size
    return value

destination=Path(sys.argv[1])
stages=[Path(x) for x in sys.argv[2:]]
rows=[]
content={}
for stage in stages:
    manifest=checked(stage/"stage.json")
    m=json.loads(manifest)
    record={"stage":str(stage),"manifest":m,"manifestSha256":sha256(manifest).hexdigest(),"files":[]}
    content.setdefault(record["manifestSha256"],manifest)
    for name,guard in m["bases"].items():
        if name in m.get("deletes", []):continue
        proposed=checked(stage/"tree"/name)
        sha=sha256(proposed).hexdigest()
        content.setdefault(sha,proposed)
        record["files"].append({"path":name,"guard":guard,"stagedSha256":sha})
    rows.append(record)
with ZipFile(destination,"x",ZIP_DEFLATED) as z:
    for sha,data in content.items():z.writestr(sha,data)
    z.writestr("manifest.json",json.dumps(rows,ensure_ascii=False,indent=2))
with ZipFile(destination) as z:
    assert z.testzip() is None
    assert all(sha256(z.read(sha)).hexdigest()==sha for sha in content)
print(json.dumps({"stages":len(rows),"blobs":len(content),"sha256":sha256(destination.read_bytes()).hexdigest()}))
