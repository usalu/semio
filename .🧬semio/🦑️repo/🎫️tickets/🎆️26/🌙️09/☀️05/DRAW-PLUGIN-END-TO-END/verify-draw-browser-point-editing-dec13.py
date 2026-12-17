"""🔒 Compare selected browser candidate guards with a freshly captured coordinator cut."""
from hashlib import sha256
import json
from pathlib import Path
from zipfile import ZipFile

root=Path(__file__).parent/"🗑️generated"
source=root/"draw-browser-point-editing-selection-dec13.json"
capture=root/"draw-browser-point-editing-peer-dec13.zip"
manifest=json.loads(source.read_text())
with ZipFile(capture) as archive:
    evidence=json.loads(archive.read("manifest.json"))
    heads=dict(evidence["entries"])
    for row in sorted(evidence["matches"],key=lambda row:row["hlc"]):
        heads[row["path"]]=row
    paths={row["path"]:row["base"] for row in manifest["selected_stages"]}
    paths.update((row["path"],row["sha256"]) for row in manifest["captured_peer_prerequisites"])
    conflicts=[]
    for path, expected in paths.items():
        row=heads.get(path,{})
        actual=row.get("sha256") if row.get("operation")=="put" else None
        if actual!=expected:
            conflicts.append({"path":path,"expected":expected,"actual":actual})
        elif actual is not None:
            data=archive.read("peer/"+actual)
            assert sha256(data).hexdigest()==expected
    summary=dict(coverage=len(paths), events=evidence["eventCount"],
                 server_head=evidence["heads"].get("g1-server"),
                 capture=sha256(capture.read_bytes()).hexdigest(), conflicts=conflicts)
    print(json.dumps(summary,ensure_ascii=False))
    assert not conflicts
