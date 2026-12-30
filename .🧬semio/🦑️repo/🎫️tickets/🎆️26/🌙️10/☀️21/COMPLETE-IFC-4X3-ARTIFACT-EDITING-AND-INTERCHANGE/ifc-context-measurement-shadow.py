import difflib
import hashlib
import json
from pathlib import Path


def digest(body):
    return hashlib.sha256(body).hexdigest()


ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
changes = json.loads((ticket / "ifc-context-measurement-edits.json").read_bytes())
data = []
patch = []
for number, item in enumerate(changes):
    path = Path(item["file"])
    raw = path.read_bytes()
    if digest(raw) != item["from"]:
        raise ValueError(f"{path} preimage changed")
    original = raw.decode("utf-8")
    updated = original
    for before, after in item["pairs"]:
        if updated.count(before) != 1:
            raise ValueError(f"{path} does not match the declared hunk")
        updated = updated.replace(before, after, 1)
    body = updated.encode("utf-8")
    data.append({"file": str(path), "from": digest(raw), "to": digest(body), "bytes": len(body)})
    patch.append("===================================================================\n")
    patch.extend(difflib.unified_diff(original.splitlines(keepends=True), updated.splitlines(keepends=True), f"a/{path}", f"b/{path}"))
    (generated / f"ifc-context-retirement-{number}-before.ts").write_bytes(raw)
    (generated / f"ifc-context-retirement-{number}-after.ts").write_bytes(body)

tools = [{"file": name, "sha256": digest((ticket / name).read_bytes())} for name in ("ifc-context-measurement-shadow.py", "ifc-context-measurement-edits.json")]
raw_plan = (json.dumps({"version": 1, "tools": tools, "changes": data}, ensure_ascii=False, indent=2) + "\n").encode()
raw_patch = "".join(patch).encode()
(generated / "ifc-context-measurement-plan.json").write_bytes(raw_plan)
(generated / "ifc-context-measurement.patch").write_bytes(raw_patch)
print(json.dumps({"plan": digest(raw_plan), "patch": digest(raw_patch), "sources": data}, ensure_ascii=False))
