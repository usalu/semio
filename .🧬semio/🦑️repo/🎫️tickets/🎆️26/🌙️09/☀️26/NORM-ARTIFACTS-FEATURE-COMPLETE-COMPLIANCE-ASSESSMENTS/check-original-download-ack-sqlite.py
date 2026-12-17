"""🧾 Check neutral download ACK lane gating with SQLite."""
import json
import sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️retained-command/🔄️full-operation/🧪️tests/🧫️fixtures/📬️ack/🔣️.json"
ack = json.loads(fixture.read_text())["downloadAck"]
cases = ack["cases"]
db = sqlite3.connect(":memory:")
for row in cases:
    ready = db.execute("select ? = 0 and ? = 0 and ? = 0 and ? = 0", (row["presence"], row["transient"], row["window"], row["backing"])).fetchone()[0]
    assert bool(ready) == row["accept"]
    print(row["presence"], row["transient"], row["window"], bool(ready))

assert db.execute("select json_extract(?, '$.ownerMissing')", (json.dumps(ack),)).fetchone()[0] == "preserve"
print("missing owner", ack["ownerMissing"])
