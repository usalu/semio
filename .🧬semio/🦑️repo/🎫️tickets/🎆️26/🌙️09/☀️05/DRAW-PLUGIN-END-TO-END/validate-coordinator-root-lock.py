"""🧪 Independently verify Cargo package semantics after repository text merging."""

from hashlib import sha256
from pathlib import Path
import json
import sys
import tomllib


def packages(path, digest):
    raw = (path / digest).read_bytes()
    assert sha256(raw).hexdigest() == digest
    data = tomllib.loads(raw.decode())
    assert data["version"] == 4
    result = {(row["name"], row["version"], row.get("source", "workspace")): row for row in data["package"]}
    assert len(result) == len(data["package"])
    return result


path, source, output = map(Path, sys.argv[1:])
report = json.loads((path / "head-result.json").read_text())
row = next(row for row in report["results"] if row["path"] == "Cargo.lock")
assert row["outcome"] == "clean"
base, draft, peer, merged = (
    packages(path, row[key]) for key in ("headSha256", "stageSha256", "peerSha256", "mergedSha256")
)
changed = {"peer": 0, "draw": 0, "both": 0}
for key in base.keys() | draft.keys() | peer.keys() | merged.keys():
    a, d, p, m = (packages.get(key) for packages in (base, draft, peer, merged))
    if d == a:
        assert m == p, key
        changed["peer"] += p != a
    elif p == a or p == d:
        assert m == d, key
        changed["draw"] += d != a
    else:
        assert all(value is not None for value in (a, d, p, m)), key
        for field in a.keys() | d.keys() | p.keys() | m.keys():
            old, local, remote, result = (value.get(field) for value in (a, d, p, m))
            if local == old:
                assert result == remote, (key, field)
            elif remote == old or remote == local:
                assert result == local, (key, field)
            else:
                assert field == "dependencies" and all(isinstance(value, list) for value in (old, local, remote, result))
                av, dv, pv, mv = map(set, (old, local, remote, result))
                assert mv == ((av & dv & pv) | (dv - av) | (pv - av)), (key, field)
        changed["both"] += 1
rows = json.loads(source.read_text())
assert len(rows) == 45
lock = str(Path.cwd().resolve() / "Cargo.lock")
assert sha256(rows[lock].encode()).hexdigest() == row["stageSha256"]
payload = (path / row["mergedSha256"]).read_bytes()
assert sha256(payload).hexdigest() == row["mergedSha256"]
rows[lock] = payload.decode()
with output.open("x", encoding="utf-8") as file:
    json.dump(rows, file, ensure_ascii=False)
print(json.dumps({"packages": len(merged), "changed": changed, "candidatePaths": len(rows)}))
