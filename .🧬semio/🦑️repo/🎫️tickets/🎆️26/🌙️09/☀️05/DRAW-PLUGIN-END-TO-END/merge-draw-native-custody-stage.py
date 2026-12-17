"""📦 Combine reviewed native custody overlays against the exact coordinator cut."""
from hashlib import sha256
import json
from pathlib import Path
import sys
import zipfile

peer_file,archive_file=map(Path,sys.argv[1:])
with zipfile.ZipFile(peer_file) as archive:
    report=json.loads(archive.read("manifest.json"))
cut=dict(report["entries"])
for event in sorted(report["matches"],key=lambda row:row["hlc"]):
    name=event["path"]
    if name not in cut or event["hlc"] > cut[name]["hlc"]:
        cut[name]=event
output=Path(".cache/drns")
keys=("drfx","drwa","drwg","drqj","drpc","drrc","drpt")
overwrite={
    "drwa":("🌳️visible-range/📥️command/🦀️.rs","🌳️visible-range/🎮️owned-command/🦀️.rs","🎛️artifact-app-trait/🦀️.rs","✏️artifact-editor-trait/🦀️.rs","🖊️editor-app/🦀️.rs","🖥️play-app/🦀️.rs","⌨️typed-command/🦀️.rs"),
    "drwg":("🌳️visible-range/📥️command/🦀️.rs",),
    "drpc":("🩺️typed-operation-faults-and-raw-input/🦀️.rs","🎯️completion-and-owned-context/🦀️.rs","🔄️full-operation/📃️mounted/🦀️.rs","📬️publication/📬️typed-operation-unit/🦀️.rs"),
    "drrc":("🌳️tree-range/🦀️.rs","🕹️ephemeral-interaction/🦀️.rs"),
    "drpt":("🩺️typed-operation-faults-and-raw-input/🦀️.rs","🎯️completion-and-owned-context/🦀️.rs","🕹️ephemeral-interaction/🦀️.rs"),
}
bases={}
sources={}
for key in keys:
    root=Path(".cache")/key
    for name,digest in json.loads((root/"stage.json").read_bytes())["bases"].items():
        assert name in report["live"],name
        entry=cut.get(name,{})
        assert (entry["sha256"] if entry.get("operation")=="put" else None)==digest,name
        if name in sources:
            assert digest==bases[name] and name.endswith(overwrite.get(key,())),(key,name)
        sources[name]=(root/"tree"/name).read_bytes()
        bases[name]=digest
for name,data in sources.items():
    where=output/"tree"/name
    where.parent.mkdir(parents=True,exist_ok=True)
    if where.exists():
        prior=where.read_bytes()
        assert data.startswith(prior), name
        if len(prior)<len(data):
            assert not (output/"stage.json").exists(), name
            with where.open("ab") as file:
                file.write(data[len(prior):])
    else:
        with where.open("xb") as file:
            file.write(data)
(output/"stage.json").write_text(json.dumps(dict(version=1,id="draw-native-custody-stack",lane="agent",title="Draw Native Custody Stack",bases=bases,deletes=[]),ensure_ascii=False,indent=2))
records={}
with zipfile.ZipFile(archive_file,"x",zipfile.ZIP_DEFLATED) as z:
    for root in (output,*[Path(".cache")/k for k in ("drwa","drwg","drqj","drpc","drrc","drpt","drat","gcs1")]):
        for file in sorted(root.rglob("*")):
            if not file.is_file():
                continue
            name=str(file.relative_to(".cache"))
            content=file.read_bytes()
            records[name]=sha256(content).hexdigest()
            z.writestr(name,content)
    z.writestr("digests.json",json.dumps(records,ensure_ascii=False,indent=2))
with zipfile.ZipFile(archive_file) as z:
    assert z.testzip() is None
    assert {name:sha256(z.read(name)).hexdigest() for name in records}==records
print(len(bases),len(records),sha256(archive_file.read_bytes()).hexdigest())
