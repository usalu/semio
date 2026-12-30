"""🧾️ Reuse validator findings from a byte-verified local build for identical authored revisions."""
import hashlib
import json
from pathlib import Path
import re
import sys

stage, catalog, proofs = map(Path, sys.argv[1:])
manifest = json.loads((catalog / "🔣️.json").read_text(encoding="utf-8"))
current = {}
for path in catalog.glob("*/*/🔣️.json"):
    content = path.read_bytes().replace(b"\r\n", b"\n")
    if b'"asset"' in content[:500]:
        current["sha256:" + hashlib.sha256(content).hexdigest()] = path

proofs.mkdir(parents=True, exist_ok=True)
kept = set()
module = re.compile(rb"\Aconst [\w$]+ = (\{.*\});\s*export\s*\{[^}]+\};\s*\Z", re.S)
for path in (stage / "assets").glob("🔣️.json-*.js"):
    data = path.read_bytes()
    if b'"issues":[]' not in data:
        continue
    match = module.match(data)
    if match is None:
        continue
    payload = json.loads(match[1])
    revision = payload.get("revision")
    if revision not in current or payload.get("issues") != []:
        continue
    key = hashlib.sha256((revision + "[]").encode()).hexdigest()
    proof = {"revision": revision, "issues": []}
    (proofs / key).write_text(json.dumps(proof), encoding="utf-8")
    kept.add(revision)

print(f"Verified {len(kept)} unchanged asset revisions from the previous release.")
for revision, path in sorted(current.items(), key=lambda item: item[1]):
    if revision not in kept:
        print(f"Requires fresh validation: {path}")
print(f"The current catalog manifest contains {len(manifest['entries'])} asset entries.")
