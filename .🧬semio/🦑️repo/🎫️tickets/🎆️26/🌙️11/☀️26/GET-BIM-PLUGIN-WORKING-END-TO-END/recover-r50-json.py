import base64
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).parent
record_name = os.environ.get("SEMIO_BIM_RECOVERY_LIST", "r50-missing-json-paths.json")
assert Path(record_name).name == record_name and record_name.endswith("-paths.json")
tag = record_name.replace("-missing-json-paths.json", "").replace("-paths.json", "")
json_suffix, importer_suffix = f"-{tag}-json.json", f"-{tag}-importers.json"
records = json.loads((ticket / record_name).read_text(encoding="utf-8"))
paths = {record["missing"] for record in records}
assert all(Path(name).parts[0] == "🧰️framework" and not Path(name).is_absolute() and ".." not in Path(name).parts and Path(name).suffix == ".json" for name in paths)
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
if sys.argv[1] in {"collect", "collect-importers"}:
    peer = sys.argv[2]
    selected = sorted(name for name in paths if not Path(name).exists())
    importers = sys.argv[1] == "collect-importers"
    if importers:
        selected = sorted({record["importer"] for record in records if record["missing"] in selected})
    result = subprocess.run(["repo", "fleet", "mesh", "call", peer, "read", "--input=" + json.dumps({"paths": selected}, ensure_ascii=False), "--json"], capture_output=True, text=True, timeout=70)
    envelope = next((json.loads(line) for line in result.stdout.splitlines() if line.startswith("{")), {})
    if not envelope.get("ok"):
        print(json.dumps({"peer": peer, "success": False, "exit": result.returncode}))
        sys.exit(1)
    rows = envelope["result"]["rows"]
    assert {row["path"] for row in rows} <= set(selected)
    suffix = importer_suffix if importers else json_suffix
    (generated / (peer + suffix)).write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")
    print(json.dumps({"peer": peer, "requested": len(selected), "found": [Path(row["path"]).name for row in rows if "base64" in row]}, ensure_ascii=False))
else:
    assert sys.argv[1] == "restore"
    donors = {}
    for p in sorted(generated.glob("g1-*" + json_suffix)):
        peer = p.name.removesuffix(json_suffix)
        companion = generated / (peer + importer_suffix)
        importers = {row["path"]: row.get("sha256") for row in json.loads(companion.read_text(encoding="utf-8"))} if companion.exists() else {}
        donors[peer] = (json.loads(p.read_text(encoding="utf-8")), importers)
    for name in sorted(paths):
        path = Path(name)
        if path.exists():
            continue
        matching = [(peer, row) for peer, (rows, _) in donors.items() for row in rows if row["path"] == name and "base64" in row]
        digests = {row["sha256"] for _, row in matching}
        if len(digests) > 1:
            parents = {record["importer"]: hashlib.sha256(Path(record["importer"]).read_bytes()).hexdigest() for record in records if record["missing"] == name}
            matching = [(peer, row) for peer, row in matching if all(donors[peer][1].get(p) == digest for p, digest in parents.items())]
        if len({row["sha256"] for _, row in matching}) > 1 and len(sys.argv) > 2:
            matching = [(peer, row) for peer, row in matching if peer == sys.argv[2]]
        if len({row["sha256"] for _, row in matching}) != 1:
            print("missing" if not digests else "conflict", name)
            continue
        peer, row = matching[0]
        payload = base64.b64decode(row["base64"], validate=True)
        assert len(payload) == row["bytes"] and hashlib.sha256(payload).hexdigest() == row["sha256"]
        json.loads(payload)
        path.parent.mkdir(parents=True, exist_ok=True)
        try:
            with path.open("xb") as file:
                file.write(payload)
        except FileExistsError:
            continue
        print("restored", peer, row["sha256"], name)
