import hashlib
import json
import pathlib
import sys
import urllib.parse

root = pathlib.Path(sys.argv[1])
inventory = json.load(sys.stdin)
tag = inventory["componentSha256"][:32]
assets = {row["url"]: row for row in inventory["assets"]}
assert len(assets) == len(inventory["assets"])
assert list(assets) == sorted(assets)
assert len(inventory["coreRoutes"]) == 3
receipt, = (url for url in assets if urllib.parse.unquote(url).endswith("🧾️receipt.json"))
receipt_content = json.loads((root / urllib.parse.unquote(receipt[1:])).read_bytes())
assert receipt_content["wasmSha256"] == inventory["componentSha256"]
for path, row in assets.items():
    real = "index.html" if path == "/" else urllib.parse.unquote(path[1:])
    assert urllib.parse.quote("/" + real, safe="/!~*'()") == path or path == "/"
    file = root / real
    digest = hashlib.sha256()
    with file.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    assert digest.hexdigest() == row["sha256"]
    assert file.stat().st_size == row["length"]
for route in inventory["coreRoutes"]:
    parsed = urllib.parse.urlsplit(route["request"])
    assert parsed.path == route["asset"]
    assert parsed.query == "h=" + tag
    assert parsed.path.rsplit("/", 1)[0] == receipt.rsplit("/", 1)[0]
    assert len(assets[parsed.path]["sha256"]) == 64
    assert assets[parsed.path]["sha256"][:32] != tag
generation = inventory.pop("generation")
canonical = json.dumps(inventory, ensure_ascii=False, separators=(",", ":")).encode()
assert hashlib.sha256(canonical).hexdigest() == generation
print(len(assets), len(inventory["coreRoutes"]))
