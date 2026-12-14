import copy
import hashlib
import json
import struct
from pathlib import Path

base = Path("🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️group-transport")
group = json.loads((base / "🧪️tests/🔣️.json").read_text())["transport"]

def frame(g):
    out = bytearray(b"semio/hub/trusted-group-durable-owner/v1\0")
    def field(value):
        value = value.encode() if isinstance(value, str) else value
        out.extend(struct.pack(">Q", len(value)))
        out.extend(value)
    field(g["pluginId"]); field(g["packageId"]); field(bytes.fromhex(g["descriptor"]["sha256"])); field(g["codecOwner"])
    out.extend(struct.pack(">I", len(g["factories"])))
    for row in g["factories"]:
        field(row["component"]); out.extend(struct.pack(">I", len(row["apps"])))
        for app in row["apps"]: field(app)
        field(bytes.fromhex(row["componentFile"]["sha256"])); out.extend(struct.pack(">Q", row["componentFile"]["byteLength"]))
    return hashlib.sha256(out).hexdigest()

rows = []
for name in ["none", "cut", "actor", "descriptor", "codec", "order", "app", "component", "size"]:
    g = copy.deepcopy(group)
    if name == "cut": g["sourceCutDigest"] = "9" * 64
    if name == "actor": g["factories"][0]["browserActor"]["sha256"] = "9" * 64
    if name == "descriptor": g["descriptor"]["sha256"] = "9" * 64
    if name == "codec": g["codecOwner"] = g["factories"][1]["component"]
    if name == "order": g["factories"].reverse()
    if name == "app": g["factories"][0]["apps"][0] += "2"
    if name == "component": g["factories"][0]["componentFile"]["sha256"] = "9" * 64
    if name == "size": g["factories"][0]["componentFile"]["byteLength"] += 1
    rows.append({"mutation": name, "sha256": frame(g)})
(base / "🔏️owner/🏠️durable/🧪️tests/🔣️.json").write_text(json.dumps({"cases": rows}, indent=2) + "\n")
