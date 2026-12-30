"""🧮️ Independent two-pass packaging digest and boundary oracle."""
import base64
import hashlib
import json
import sys
import urllib.parse

value = json.load(sys.stdin)
def canonical(row): return json.dumps(row, ensure_ascii=False, separators=(",", ":")).encode()
def sha(data): return hashlib.sha256(data).hexdigest()
def seal(files, capture):
    rows = sorted(([path, len(body), sha(body)] for path, body in files.items()), key=lambda row: row[0].encode())
    return {"schema":"semio.pdf.pages-static-site/v1", "captureSha256":capture, "sha256":sha(canonical(rows)), "files":len(rows), "bytes":sum(row[1] for row in rows)}
def decode(mapping): return {path:base64.b64decode(data, validate=True) for path,data in mapping.items()}
base, bootstrap = decode(value["base"]), decode(value["bootstrap"])
base_seal, inventory, version, head = value["baseSeal"], value["inventory"], value["version"], value["head"]
assert seal(base, base_seal["captureSha256"]) == base_seal
assert inventory["siteSha256"] == base_seal["sha256"] and inventory["captureSha256"] == base_seal["captureSha256"]
for asset in inventory["assets"]:
    path = "index.html" if asset["url"] == "/" else urllib.parse.unquote(asset["url"][1:])
    assert len(base[path]) == asset["length"] and sha(base[path]) == asset["sha256"]
assert sha(canonical({key:entry for key,entry in inventory.items() if key != "generation"})) == inventory["generation"]
assert sha(canonical({key:entry for key,entry in version.items() if key != "generation"})) == version["generation"]
assert head["generation"] == inventory["generation"] and head["inventorySha256"] == sha(canonical(inventory))
assert head["versionEnvelopeGeneration"] == version["generation"] and head["token"] == version["token"]
prefix = "__semio_release__/" + inventory["generation"] + "/"
assert set(bootstrap) == {"semio-origin-worker.js", prefix + "worker.js", prefix + "inventory.json", prefix + "version.json"}
assert bootstrap[prefix + "inventory.json"] == canonical(inventory)
assert bootstrap[prefix + "version.json"] == canonical(version)
root = 'import { start } from ' + json.dumps('./' + prefix + 'worker.js', ensure_ascii=False, separators=(',', ':')) + ';\nstart(Object.freeze(' + canonical(head).decode() + '));\n'
worker = 'export const witnessRevision = ' + json.dumps(value["workerRevision"], separators=(',', ':')) + ';\nexport function start(head) { return head; }\n'
assert bootstrap["semio-origin-worker.js"] == root.encode() and bootstrap[prefix + "worker.js"] == worker.encode()
assert not (set(base) & set(bootstrap))
final = seal({**base, **bootstrap}, base_seal["captureSha256"])
assert final == value["finalSeal"] and final["sha256"] != base_seal["sha256"]
print(json.dumps({"base":base_seal["sha256"], "generation":inventory["generation"], "final":final["sha256"]}))
