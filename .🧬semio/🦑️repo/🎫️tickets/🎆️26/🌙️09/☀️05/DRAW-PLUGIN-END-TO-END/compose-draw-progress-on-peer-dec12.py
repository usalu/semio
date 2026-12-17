from difflib import SequenceMatcher, unified_diff
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import json

ticket=Path(__file__).parent
archive_path=ticket/"🗑️generated/performance-dec10/draw-native-progress-coordinator-0703.zip"
with ZipFile(archive_path) as archive:
    manifest=json.loads(archive.read("manifest.json"))
    sources={name:archive.read(name+".rs") for name in ("live","staged","peer")}
assert all(sha256(data).hexdigest()==manifest["sha256"][name] for name,data in sources.items())
local=sources["live"].decode().splitlines(True)
old=sources["peer"].decode()
peer=old
staged=sources["staged"].decode().splitlines(True)
insertions=[]
for action,i,j,a,b in SequenceMatcher(None,local,staged,autojunk=False).get_opcodes():
    if action=="equal":continue
    assert action=="insert" and i==j
    prefix="".join(local[max(0,i-2):i])
    suffix="".join(local[i:i+2])
    if peer.count(prefix+suffix)!=1:
        prefix=local[i-1]
        suffix=local[i] if i<len(local) else ""
    assert peer.count(prefix+suffix)==1
    addition="".join(staged[a:b])
    peer=peer.replace(prefix+suffix,prefix+addition+suffix,1)
    insertions.append((prefix,addition,suffix))
assert len(insertions)==3
roundtrip=peer
for prefix,addition,suffix in reversed(insertions):
    assert roundtrip.count(prefix+addition+suffix)==1
    roundtrip=roundtrip.replace(prefix+addition+suffix,prefix+suffix,1)
assert roundtrip.encode()==sources["peer"]
path=manifest["path"]
patch="".join(unified_diff(old.splitlines(True),peer.splitlines(True),f"a/{path}",f"b/{path}"))
with (ticket/"drawing-operation-progress-coordinator-base.DRAFT.patch").open("x") as stream:stream.write(patch)
result={"path":path,"baseSha256":manifest["sha256"]["peer"],"resultSha256":sha256(peer.encode()).hexdigest(),"insertions":len(insertions)}
print(json.dumps(result,ensure_ascii=False))
