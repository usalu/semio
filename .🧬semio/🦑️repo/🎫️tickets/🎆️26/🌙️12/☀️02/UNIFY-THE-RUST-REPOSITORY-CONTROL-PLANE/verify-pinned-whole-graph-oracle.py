"""🌐️ Reproduces the whole pinned Graph fixture with Python gzip, JSON and SHA-256."""
from pathlib import Path
from hashlib import sha256
import gzip
import json
import sys

root=Path(sys.argv[1])
raw=json.loads((root/"pinned-records.json").read_bytes())
cases=json.loads((root/"graph.json").read_bytes())
records={}
for row in raw["records"]:
    packed=bytes.fromhex(row["hex"])
    assert sha256(packed).hexdigest()==row["digest"]
    records[row["digest"]]=json.loads(gzip.decompress(packed))
for case in cases:
    source=case["manifest"].encode()
    assert sha256(source).hexdigest()==case["digest"]
    manifest=json.loads(source)
    assert manifest["graph"]["admission"]["selection"]=={"kind":"all"}
    project_keys=[name for name,_ in manifest["projects"]]
    external_keys=[key for digest in manifest.get("externalNodes",[]) for key in records[digest]]
    indices=[int(key) for key in project_keys if key.isascii() and key.isdecimal() and str(int(key))==key and int(key)<4294967295]
    canonical=project_keys[:len(indices)]==list(map(str,sorted(indices)))
    conflict={"projects","dependencies","externalNodes"} & manifest["graph"].keys()
    if not canonical or conflict or len(set(external_keys))!=len(external_keys):
        assert case["output"] is None,case["name"]
        continue
    graph=dict(manifest["graph"],projects={key:records[digest] for key,digest in manifest["projects"]},
               dependencies=[edge for digest in manifest["dependencies"] for edge in records[digest]])
    if "externalNodes" in manifest:
        graph["externalNodes"]={key:node for digest in manifest["externalNodes"] for key,node in records[digest].items()}
    assert json.dumps(graph,ensure_ascii=False,separators=(",",":"))==case["output"],case["name"]
print(json.dumps({"vectors":len(cases),"records":len(records),"accepted":sum(row["output"] is not None for row in cases)}))
