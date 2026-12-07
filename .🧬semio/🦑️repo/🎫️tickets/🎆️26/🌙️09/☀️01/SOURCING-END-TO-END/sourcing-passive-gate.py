"""🧭 Classify an exact held component attempt without starting any process."""
import hashlib
import json
from pathlib import Path
import sys

DIGEST = "92a2957bd7fedb7ed8a9aeece964b944c3bcbda955bc388878a1f2a58256461a"
IDS = ("sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows")

def classify(launch, exit_text, snapshot_digest, inventory_digest, observation):
    if launch != {"supervisor": 87229, "root": 87231, "plugin": "sourcing"}:
        return {"status": "refused", "reason": "launch identity"}
    if exit_text is None:
        return {"status": "waiting", "reason": "terminal receipt absent"}
    if exit_text.strip() != "0":
        return {"status": "refused", "reason": "terminal receipt not zero"}
    if snapshot_digest != DIGEST or inventory_digest != DIGEST:
        return {"status": "refused", "reason": "snapshot digest"}
    if observation is None:
        return {"status": "blocked", "reason": "fresh boot observation required"}
    rows = observation.get("verdicts")
    if not isinstance(rows, list) or len(rows) != len(IDS) or any(not isinstance(row, dict) for row in rows):
        return {"status": "refused", "reason": "boot roster"}
    by_id = {row.get("id"): row.get("kind") for row in rows}
    if set(by_id) != set(IDS) or len(by_id) != len(rows):
        return {"status": "refused", "reason": "boot roster"}
    if by_id["sourcing"] != "prepared" or observation.get("ingressManifestMatch") is not True:
        return {"status": "blocked", "reason": "main publication or ingress"}
    if any(by_id[id] not in {"prepared", "unstaged", "stale"} for id in IDS[1:]):
        return {"status": "blocked", "reason": "unclassified component verdict"}
    return {"status": "advisory", "build": [id for id in IDS[1:] if by_id[id] != "prepared"]}

def main(args):
    generated = Path(__file__).resolve().parent / "🗑️generated"
    prefix = generated / "sourcing-component-cut"
    snapshot = Path.home() / ".l/3f08/c/92a2957bd7fe"
    try:
        launch = json.loads(prefix.with_suffix(".launch.json").read_text())
        exit_path = prefix.with_suffix(".exit")
        exit_text = exit_path.read_text() if exit_path.is_file() else None
        metadata = json.loads((snapshot / ".snapshot.json").read_text())
        inventory = hashlib.sha256((snapshot / ".snapshot.rows").read_bytes()).hexdigest()
        observation = json.loads(Path(args[0]).read_text()) if len(args) == 1 else None
        if len(args) > 1:
            raise ValueError("at most one observer JSON path")
        result = classify(launch, exit_text, metadata.get("digest"), inventory, observation)
    except (OSError, ValueError, TypeError, json.JSONDecodeError):
        result = {"status": "refused", "reason": "evidence unreadable"}
    print(json.dumps(result, separators=(",", ":")))
    return 0 if result["status"] in {"waiting", "advisory"} else 1

if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
