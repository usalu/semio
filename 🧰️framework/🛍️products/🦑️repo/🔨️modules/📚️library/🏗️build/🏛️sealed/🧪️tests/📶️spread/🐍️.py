"""📶️ Second implementation of the spread of the start of a fleet."""
import hashlib, json, pathlib, sys

table = json.loads((pathlib.Path(sys.argv[1]) / "spread.json").read_text(encoding="utf-8"))
print(json.dumps([int(hashlib.sha256(host.encode("utf-8")).hexdigest()[:8], 16) % table["windowMilliseconds"] for host in table["hosts"]]))
