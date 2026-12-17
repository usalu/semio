from pathlib import Path
from hashlib import sha256
import json

stages=[Path(".cache/dp2"),Path(".cache/dh1")]
combined=Path(".cache/dhp")
pending={}
for stage in stages:
    manifest=json.loads((stage/"stage.json").read_text())
    assert not manifest["deletes"]
    for raw,base in manifest["bases"].items():
        path=Path(raw)
        live=path.read_bytes()
        assert sha256(live).hexdigest()==base
        candidate=(stage/"tree"/path).read_bytes()
        assert live==path.read_bytes() and live!=candidate and path not in pending
        pending[path]=(base,candidate)
combined.mkdir()
for path,(base,candidate) in pending.items():
    assert sha256(path.read_bytes()).hexdigest()==base
    target=combined/"tree"/path
    assert len(str(target.resolve()).encode("utf-16-le"))//2<=256
    target.parent.mkdir(parents=True,exist_ok=True)
    target.write_bytes(candidate)
manifest={"version":1,"id":"draw-history-and-native-paste","lane":"agent","title":"Draw History and Native Paste","bases":{str(path):base for path,(base,candidate) in pending.items()},"deletes":[]}
(combined/"stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
print(json.dumps({str(path):sha256(candidate).hexdigest() for path,(base,candidate) in pending.items()},ensure_ascii=False))
