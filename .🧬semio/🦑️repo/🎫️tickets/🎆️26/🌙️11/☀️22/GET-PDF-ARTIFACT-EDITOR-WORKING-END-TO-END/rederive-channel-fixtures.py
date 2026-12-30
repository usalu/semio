import json, hashlib, re, sys, pathlib

OLD, NEW = 25, 26
ROOT = pathlib.Path(__file__).resolve().parents[7] / "🧰️framework/🛍️products/💻️os"
LEASE = ROOT / "🔨️modules/📇️directory/🧪️tests/🧫️fixtures/🔏️document-execution-target-lease-v1/🔣️.json"
PLAN = ROOT / "🧪️tests/🧫️fixtures/📇️directory/🧭️document-open-plan-v1.json"
BROWSER = ROOT / "🧪️tests/🧫️fixtures/📇️directory/🌐️browser-document-open-v1.json"
DOMAIN = b"semio/hub/openable-document-catalog/v1\0"

def framed(value):
    return len(value).to_bytes(8, "big") + value

def row_bytes(row, version):
    package, artifact, dialect, surface, grant = (row[key] for key in ("package", "artifact", "parentDialect", "surface", "grant"))
    fields = [package["pluginId"].encode(), package["packageId"].encode(), package["version"].encode(), bytes.fromhex(package["componentSha256"]), bytes.fromhex(package["componentBlake3"]), bytes.fromhex(package["descriptorByteSha256"]), version.to_bytes(4, "big"), artifact["kind"].encode(), artifact["schema"].encode(), bytes.fromhex(artifact["packSchemaHash"]), dialect["artifactKind"].encode(), dialect["standard"].encode(), dialect["subset"].encode(), surface["surfaceId"].encode(), surface["appId"].encode(), surface["windowKindId"].encode(), surface["role"].encode(), surface["rendererTarget"].encode(), bytes([grant["read"], grant["write"], grant["observe"]])]
    return b"".join(map(framed, fields))

def catalog(rows, version):
    return DOMAIN + len(rows).to_bytes(4, "big") + b"".join(row_bytes(row, version) for row in rows)

def rewrite(path, replacements):
    text = path.read_text()
    text = re.sub(r'("appChannelVersion":\s*)%d\b' % OLD, r"\g<1>%d" % NEW, text)
    for before, after in replacements:
        text = text.replace(before, after)
    path.write_text(text)

lease = json.loads(LEASE.read_text())
assert hashlib.sha256(catalog([lease["manifest"]], OLD)).hexdigest() == lease["manifest"]["catalog"]["generationId"]
descriptor = lease["descriptorHex"]
marker = b"appChannelVersion".hex()
head, tail = descriptor.split(marker)
encode = lambda value: "05" + __import__("struct").pack("<d", value).hex()
assert tail.startswith(encode(OLD))
next_descriptor = head + marker + encode(NEW) + tail[len(encode(OLD)):]
old_descriptor_sha = hashlib.sha256(bytes.fromhex(descriptor)).hexdigest()
new_descriptor_sha = hashlib.sha256(bytes.fromhex(next_descriptor)).hexdigest()
assert old_descriptor_sha == lease["manifest"]["package"]["descriptorByteSha256"]
manifest = json.loads(json.dumps(lease["manifest"]))
manifest["package"]["descriptorByteSha256"] = new_descriptor_sha
rewrite(LEASE, [(descriptor, next_descriptor), (old_descriptor_sha, new_descriptor_sha), (lease["manifest"]["catalog"]["generationId"], hashlib.sha256(catalog([manifest], NEW)).hexdigest())])

plan = json.loads(PLAN.read_text())
encoding = plan["catalogEncoding"]
assert catalog(plan["catalogRows"], OLD).hex() == encoding["expectedHex"]
next_encoding = catalog(plan["catalogRows"], NEW)
generation = [(encoding["expectedHex"], next_encoding.hex()), (encoding["expectedGenerationId"], hashlib.sha256(next_encoding).hexdigest())]
rewrite(PLAN, generation)
rewrite(BROWSER, generation[1:])
