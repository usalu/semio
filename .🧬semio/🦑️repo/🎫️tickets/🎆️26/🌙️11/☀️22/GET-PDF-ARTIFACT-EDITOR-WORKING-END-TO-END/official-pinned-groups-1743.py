"""🔎 Inventory the historical implementation group without writing the ledger."""
import hashlib, json, sqlite3
from pathlib import Path
root = Path.cwd()
store = root / ".🧬semio/🦑️repo/⚡️cache/implementation"
db = sqlite3.connect("file:" + str(store / "partition.sqlite") + "?mode=ro", uri=True)
door = "109d768561aea58807f3c52c8c214fbbffed03b8d489c2f07d59e22ad2ae09c1"
groups = [("current", json.loads(c)) for c, in db.execute("select current from groups")]
groups += [("previous", g) for p, in db.execute("select previous from groups") for g in json.loads(p)]
groups += [("pin", json.loads(v)) for v, in db.execute("select value from pins")]
for origin, group in groups:
    if group["door"]["digest"] != door: continue
    refs = [{k: row[k] for k in ("entry", "digest", "loader")} for row in [group["door"], *group["kernels"]]]
    digest = hashlib.sha256(json.dumps(refs, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    print(origin, digest, "kernels", len(group["kernels"]))
db.close()
