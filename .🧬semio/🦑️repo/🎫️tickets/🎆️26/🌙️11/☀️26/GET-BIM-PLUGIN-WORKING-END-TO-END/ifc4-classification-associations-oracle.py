import ifcopenshell, json, sys, hashlib
from pathlib import Path
assert len(sys.argv) == 4
snapshot_path = Path(sys.argv[1])
snapshot = json.loads(snapshot_path.read_text())
paths = [Path(p) for p in sys.argv[2:]]
expected = [(6041,48,[762]),(6042,51,[1231,1354]),(6043,54,[776]),(6044,59,[1930]),(6045,61,[1979]),(6046,72,[2070]),(6047,76,[762]),(6048,77,[272])]
out = []
for p in paths:
    graph = ifcopenshell.open(str(p))
    rows = []
    for rid, ref_id, holder_ids in expected:
        rel = graph.by_id(rid)
        assert rel.is_a("IfcRelAssociatesClassification")
        ref = rel.RelatingClassification
        holders = list(rel.RelatedObjects)
        assert ref.id() == ref_id and [x.id() for x in holders] == holder_ids
        if rid == 6042:
            assert [x.is_a() for x in holders] == ["IfcDoor", "IfcWindow"]
        keys = []
        for holder in holders:
            tag = getattr(holder, "Tag", None)
            assert tag in snapshot["classifications"], (rid, tag)
            matches = [(system, code) for system, code in snapshot["classifications"][tag].items() if code == ref.Identification]
            assert len(matches) == 1, (rid, tag, matches)
            system, code = matches[0]
            assert system in snapshot["classification_systems"]
            keys.append({"holder": tag, "system": system, "code": code})
        rows.append({"row": rid, "reference": ref_id, "holders": holder_ids, "holder_classes": [x.is_a() for x in holders], "keys": keys})
    out.append({"path": str(p), "sha256": hashlib.sha256(p.read_bytes()).hexdigest(), "rows": rows})
assert out[0]["rows"] == out[1]["rows"], "captured association rows differ"
print(json.dumps({"snapshot_sha256": hashlib.sha256(snapshot_path.read_bytes()).hexdigest(), "captures": out}, indent=2))
