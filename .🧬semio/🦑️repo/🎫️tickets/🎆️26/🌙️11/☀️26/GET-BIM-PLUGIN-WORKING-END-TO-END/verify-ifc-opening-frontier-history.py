"""🧭️ Independently compare authored opening order and dispatch to historical IFC."""
import collections
import hashlib
import json
from pathlib import Path
import ifcopenshell

root = Path(__file__).parent
asset = Path("✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🏡️house/📸️snapshot.json")
assert hashlib.sha256(asset.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
s = json.loads(asset.read_text())
ids = sorted(s["openings"])
hosts = sorted(s["walls"])
rows = []
for ordinal, key in enumerate(ids):
    o = s["openings"][key]
    host = o["host"]
    assert host in s["walls"]
    axis, = s["walls"][host]["axis"]
    kind, = o["kind"]
    rows.append((ordinal, hosts.index(host), axis, kind, key, host))
counts = collections.Counter((axis,kind) for _,_,axis,kind,_,_ in rows)
assert counts == {("Line","Door"):9, ("Line","Window"):19, ("Arc","Window"):6, ("Line","Void"):1}
captures = json.loads((root / "ground-bay-history.vectors.json").read_text())["captures"]
for capture in captures:
    path = root / capture["path"]
    assert hashlib.sha256(path.read_bytes()).hexdigest() == capture["sha256"]
    m = ifcopenshell.open(str(path))
    previous = 0
    for _,_,_,kind,key,host in rows:
        element, = [e for e in m.by_type("IfcOpeningElement") if e.Tag == key]
        assert element.id() > previous
        previous = element.id()
        relation, = element.VoidsElements
        assert relation.RelatingBuildingElement.Tag == host
        fills = element.HasFillings
        if kind == "Void":
            assert not fills
        else:
            assert len(fills)==1 and fills[0].RelatedBuildingElement.is_a("Ifc"+kind)
            assert fills[0].RelatedBuildingElement.Tag == key
    print(capture["path"],len(rows),"source rows, host links and occupancy passed",dict(counts))
