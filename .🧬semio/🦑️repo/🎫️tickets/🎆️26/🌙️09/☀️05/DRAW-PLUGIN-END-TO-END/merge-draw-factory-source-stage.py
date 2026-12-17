"""📦 Preserve the factory source overlay with its guarded coordinator inputs."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

peer_path, archive_path=map(Path,sys.argv[1:])
with zipfile.ZipFile(peer_path) as peer:
    report=json.loads(peer.read("manifest.json"))
cut=dict(report["entries"])
for event in sorted(report["matches"],key=lambda row:row["hlc"]):
    name=event["path"]
    if name not in cut or event["hlc"] > cut[name]["hlc"]:
        cut[name]=event
output=Path(".cache/drfx")
sources,bases={},{}
for key in ("drhfs","drfa"):
    root=Path(".cache")/key
    for name,digest in json.loads((root/"stage.json").read_bytes())["bases"].items():
        assert name in report["live"],name
        entry=cut.get(name,{})
        assert (entry["sha256"] if entry.get("operation")=="put" else None)==digest,name
        assert name not in bases or bases[name]==digest,name
        names=("🕹️ephemeral-interaction/🦀️.rs","⌨️typed-command/🦀️.rs","🖥️play-app/🦀️.rs")
        assert name not in sources or key=="drfa" and name.endswith(names),name
        sources[name]=(root/"tree"/name).read_bytes()
        bases[name]=digest
for name,data in sources.items():
    where=output/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    with where.open("xb") as file:
        file.write(data)
(output/"stage.json").write_text(json.dumps(dict(version=1,id="draw-revision-bound-factory-stack",lane="agent",title="Draw Revision Bound Factory Stack",bases=bases,deletes=[]),ensure_ascii=False,indent=2))
records={}
with zipfile.ZipFile(archive_path,"x",zipfile.ZIP_DEFLATED) as archive:
    for root in (output,Path(".cache/drfa"),Path(".cache/drrw"),Path(".cache/ra2")):
        for local in sorted(root.rglob("*")):
            if not local.is_file():
                continue
            relative=str(local.relative_to(".cache"))
            content=local.read_bytes()
            records[relative]=hashlib.sha256(content).hexdigest()
            archive.writestr(relative,content)
    archive.writestr("digests.json",json.dumps(records,ensure_ascii=False,indent=2))
with zipfile.ZipFile(archive_path) as archive:
    assert archive.testzip() is None
    assert all(hashlib.sha256(archive.read(k)).hexdigest()==v for k,v in records.items())
print(len(bases),len(records),hashlib.sha256(archive_path.read_bytes()).hexdigest())
