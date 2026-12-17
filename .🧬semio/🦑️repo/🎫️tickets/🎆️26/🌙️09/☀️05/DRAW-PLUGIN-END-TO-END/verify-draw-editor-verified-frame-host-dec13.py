"""🔒 Verify the complete selected Editor frame source scope against captured peer bytes."""
from hashlib import sha256
import json
import sys
from pathlib import Path
from zipfile import ZipFile

root=Path(__file__).parent/"🗑️generated"
assert sys.argv[1:] in ([],["--backends"],["--sparse"])
suffix=sys.argv[1][2:] if len(sys.argv)>1 else "host"
expected=json.loads((root/f"draw-editor-verified-frame-{suffix}-guards-dec13.json").read_text())
capture=root/f"draw-editor-verified-frame-{suffix}-peer-dec13.zip"
with ZipFile(capture) as archive:
    evidence=json.loads(archive.read("manifest.json"))
    heads=dict(evidence["entries"])
    heads.update((row["path"],row) for row in sorted(evidence["matches"],key=lambda row:row["hlc"]))
    assert set(evidence["live"])==set(expected)
    conflicts=[]
    for path,sha in expected.items():
        state=heads.get(path,{})
        current=state.get("sha256") if state.get("operation")=="put" else None
        if current!=sha:
            conflicts.append({"path":path,"expected":sha,"current":current})
        elif current is not None:
            assert sha256(archive.read("peer/"+current)).hexdigest()==sha
    print(json.dumps({"paths":len(expected),"events":evidence["eventCount"],
                      "capture":sha256(capture.read_bytes()).hexdigest(),"conflicts":conflicts},ensure_ascii=False))
    assert not conflicts
