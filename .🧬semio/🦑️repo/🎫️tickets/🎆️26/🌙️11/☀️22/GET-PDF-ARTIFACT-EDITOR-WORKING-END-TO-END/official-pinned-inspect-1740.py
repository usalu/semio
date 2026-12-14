"""🔎 Inspect stored sealed cohorts without taking pins or changing receipts."""
import base64, hashlib, json, sqlite3
from pathlib import Path

root = Path.cwd()
store = root / ".🧬semio/🦑️repo/⚡️cache/implementation"
door = "109d768561aea58807f3c52c8c214fbbffed03b8d489c2f07d59e22ad2ae09c1"
manifest = store / "f4f42a1b35aea802" / (door + ".json")
data = json.loads(manifest.read_text())
paths = ["📜️script.ts", "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json"]
for path in paths:
    row = next((x for x in data["files"] if x["path"] == path), None)
    print(path, "captured", bool(row))
    if row:
        value = base64.b64decode(row["base64"])
        print("captured_sha", hashlib.sha256(value).hexdigest(), "record_sha", row["sha256"], "pdf_literal", b"stdio-pdf-1-7" in value)
    for label, base in (("live", root), ("held", Path("/Users/ueli/.lv/o/3f08/c/72450b1587eb"))):
        path_file = base / path
        if path_file.is_file():
            value = path_file.read_bytes()
            print(label, hashlib.sha256(value).hexdigest(), "pdf_literal", b"stdio-pdf-1-7" in value)
db = sqlite3.connect("file:" + str(store / "partition.sqlite") + "?mode=ro", uri=True)
for identifier, current, previous in db.execute("select id,current,previous from groups"):
    for rank, group in enumerate([json.loads(current), *json.loads(previous)]):
        if group.get("door", {}).get("digest") == door:
            print("cohort", identifier, "rank", rank, "door", door, "kernels", len(group.get("kernels", [])))
db.close()
