"""🧠 Prepare the verified cancelled-worker memory learning change against coordinator bytes."""
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket=Path(__file__).parent
root=ticket/"🗑️generated"
capture=root/"worker-memory-current-peer-dec13.zip"
with ZipFile(capture) as archive:
    evidence=json.loads(archive.read("manifest.json"))
    heads=dict(evidence["entries"])
    heads.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
    guards={}
    modules={}
    for path,live in evidence["live"].items():
        row=heads[path]
        assert row["operation"]=="put", path
        peer=row["sha256"]
        body=archive.read("peer/"+peer)
        assert sha256(body).hexdigest()==peer
        guards[path]=peer
        if peer!=live:
            modules[path]={"sha":peer,"body":body.decode(),"local":live}
    patch=(ticket/"cancelled-worker-tree-peak-dec12.DRAFT.patch").read_bytes().splitlines(keepends=True)
    path=patch[0].removeprefix(b"--- a/").rstrip().decode()
    base=guards[path]
    original=archive.read("peer/"+base)
assert base=="188a55075f2b363d91130827b0274eb276a16879ab78ece502c3e44e76461885"
preload=(ticket/"preload-cancelled-worker-tree-peak-dec12.mjs").read_text()
before,after=(json.loads(re.search(f'^const {key} = (.*);$',preload,re.M)[1]).encode() for key in ("before","after"))
rebook_guard=b'&&value?.code!=="plan-grant"'
assert before.count(rebook_guard)==after.count(rebook_guard)==1
before,after=(snippet.replace(rebook_guard,b"") for snippet in (before,after))
assert original.count(before)==1
candidate=original.replace(before,after)
assert len(modules)==3 and path in modules
candidate_digest=sha256(candidate).hexdigest()
(root/"worker-memory-peer-modules-dec13.json").write_text(json.dumps({
    "candidate":{"path":path,"base":base,"sha":candidate_digest,"body":candidate.decode()},
    "modules":modules,
},ensure_ascii=False))
stage={"id":"worker-memory-cancelled-tree-dec13","title":"Learn From Observed Cancelled Worker Tree Peaks","bases":{path:base},"deletes":[]}
out=root/(stage["id"]+".zip")
with ZipFile(out,"w",ZIP_DEFLATED) as archive:
    archive.writestr(ZipInfo("stage.json"),json.dumps(stage,ensure_ascii=False),compress_type=ZIP_DEFLATED)
    archive.writestr(ZipInfo("tree/"+path),candidate,compress_type=ZIP_DEFLATED)
(root/"worker-memory-current-guards-dec13.json").write_text(json.dumps(guards,ensure_ascii=False))
print(json.dumps({"paths":len(guards),"events":evidence["eventCount"],
    "archive":sha256(out.read_bytes()).hexdigest(),"candidate":sha256(candidate).hexdigest(),
    "capture":sha256(capture.read_bytes()).hexdigest()}))
