import copy
import hashlib
import json
import struct
from pathlib import Path

base = Path("🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🧩️mixed-bundle")
bundle = json.loads((base / "🧪️tests/🔣️.json").read_text())["bundle"]

def generation(b):
    p = b["profiles"][0]
    out = bytearray(b"semio/hub/trusted-profile-generation/mixed-v1\0")
    def field(value):
        value = value.encode() if isinstance(value, str) else value
        out.extend(struct.pack(">Q", len(value))); out.extend(value)
    def canonical(value):
        return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
    field(p["id"]); field(bytes.fromhex(p["selectedClosureSha256"])); out.extend(struct.pack(">I", len(p["selectedClosure"])))
    for identity in p["selectedClosure"]:
        row = next(x for x in b["packages"] if all(x[k] == identity[k] for k in ("pluginId", "packageId", "version")))
        field("group" if "group" in row else "singleton"); field(canonical(row))
    out.extend(struct.pack(">I", len(p["openTargets"])))
    for target in p["openTargets"]: field(canonical(target))
    return hashlib.sha256(out).hexdigest()

rows = []
for name in ["none", "group-owner", "group-evidence", "group-module", "group-cut", "singleton-component", "singleton-actor", "protocol", "codec", "target", "unicode", "escape"]:
    b = copy.deepcopy(bundle); group, single = b["packages"]
    if name == "group-owner": group["groupOwnerSha256"] = "9" * 64
    if name == "group-evidence": group["groupEvidenceSha256"] = "9" * 64
    if name == "group-module": group["pluginModule"]["sha256"] = "9" * 64
    if name == "group-cut": group["group"]["sourceCutDigest"] = "9" * 64
    if name == "singleton-component": single["component"]["sha256"] = "9" * 64
    if name == "singleton-actor": single["browserActor"]["sha256"] = "9" * 64
    if name == "protocol": group["executionProtocol"]["appChannelVersion"] += 1
    if name == "codec": group["nativeCodecs"].append({"artifactKind":"example", "artifactSchema":"example@1", "packSchemaHash":"9" * 64})
    if name == "target": b["profiles"][0]["openTargets"][0]["target"]["appId"] += "-alternate"
    if name == "unicode": group["pluginModule"]["path"] = "packages/é📘/module.json"
    if name == "escape": group["pluginModule"]["path"] = "packages/quote\"slash\\line\n"
    rows.append({"mutation":name, "sha256":generation(b)})
(base / "🔏️generation/🧪️tests/🔣️.json").write_text(json.dumps({"cases":rows}, indent=2) + "\n")
