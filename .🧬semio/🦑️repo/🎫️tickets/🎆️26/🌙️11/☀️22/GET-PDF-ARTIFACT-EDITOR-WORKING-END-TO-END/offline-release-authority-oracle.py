"""🧮️ Independent publisher-tuple, canonical inventory and replay oracle."""
import copy
import hashlib
import json
import sqlite3
import sys
import urllib.parse

fixture = json.load(sys.stdin)
def encoded(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":")).encode()
def sha(value):
    return hashlib.sha256(value).hexdigest()
def validate(case):
    record = fixture["records"][case["record"]]
    head = copy.deepcopy(record["head"]); head.update(case.get("headPatch", {}))
    inventory = fixture["records"][case.get("inventoryFrom", case["record"])]["inventory"]
    raw = encoded(inventory) + case.get("suffix", "").encode()
    origin = case.get("origin", fixture["origin"])
    parsed = urllib.parse.urlsplit(origin)
    if parsed.scheme != "https" or parsed.path or parsed.query or parsed.fragment or head["origin"] != origin: return "reject"
    if sha(raw) != head["inventorySha256"]: return "reject"
    if any(head[key] != inventory[key] for key in ("generation", "siteSha256", "captureSha256", "componentSha256")): return "reject"
    content = {key:value for key,value in inventory.items() if key != "generation"}
    if sha(encoded(content)) != inventory["generation"]: return "reject"
    token = head["token"]
    if not token.isascii() or not token.isdigit() or token.startswith("0") or int(token) > 9007199254740991: return "reject"
    paths = sorted("/" + "/".join(urllib.parse.quote(part, safe="-_.!~*'()") for part in ("🔌️plugin-modules", "📘️stdio-pdf", name)) for name in ("🌉️bridge.js", "🧾️receipt.json", "🟨️.js", "semio_hub_stdio_pdf_1_7_editor_prototype_component.js"))
    assets = {row["url"]:row for row in inventory["assets"]}
    if any(path not in assets for path in paths): return "reject"
    routes = [{"asset":path, "request":path+"?v="+token, "length":assets[path]["length"], "sha256":assets[path]["sha256"]} for path in paths]
    version = {"schema":"semio.pdf.offline-version-routes/v1", "inventoryGeneration":inventory["generation"], "token":token, "routes":routes}
    return "accept" if sha(encoded(version)) == head["versionEnvelopeGeneration"] else "reject"

results = [validate(case) for case in fixture["cases"]]
for case, value in zip(fixture["cases"], results): assert value == case["expect"], (case["name"], value)
db = sqlite3.connect(":memory:")
db.execute("CREATE TABLE current_version(token INTEGER NOT NULL)")
transitions = []
for case in fixture["transitions"]:
    db.execute("DELETE FROM current_version")
    db.execute("INSERT INTO current_version VALUES (?)", (int(case["current"]),))
    allowed = bool(db.execute("SELECT ? > token FROM current_version", (int(case["candidate"]),)).fetchone()[0])
    assert allowed == case["accept"]
    transitions.append(allowed)
print(json.dumps({"preflight": results, "transitions": transitions}))
