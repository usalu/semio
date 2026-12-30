"""🔎 Independently verify the deployed projection manifest and the observed receipt/core hashes."""
import hashlib
import json
from pathlib import Path
from urllib.parse import unquote

root = Path("/Users/ueli/Documents/pdf.semio-tech.com")
generated = Path(__file__).parent / "🗑️generated"
report = json.loads((generated / "deployed-projection-offline-diagnostic-v2.json").read_text())
observation = json.loads((generated / "pages-current-https-rechecked.json").read_text())
assert report["schema"] == "semio.pdf.deployed-projection-offline-diagnostic/v1"
assert report["site"] == str(root) and report["origin"] == observation["source"] and observation["pass"] is True
rows = {row["asset"]: (row["bytes"], row["actualSha256"]) for row in observation["results"] if row["pass"]}
def digest(url):
    name = "index.html" if url == "/" else unquote(url[1:])
    file = root / name
    assert file.is_file() and not file.is_symlink()
    h = hashlib.sha256()
    size = 0
    with file.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
            size += len(chunk)
    assert (size, h.hexdigest()) == rows[name]
    return size, h.hexdigest()
manifest = report["manifest"]
for asset in manifest["assets"]:
    assert digest(asset["url"]) == (asset["length"], asset["sha256"])
receipt = report["receipt"]
assert digest(receipt["url"]) == (receipt["length"], receipt["sha256"])
for core in report["cores"]:
    assert digest(core["url"]) == (core["length"], core["sha256"])
payload = json.dumps({"version": 1, "assets": manifest["assets"]}, ensure_ascii=False, separators=(",", ":")).encode()
assert hashlib.sha256(payload).hexdigest() == manifest["generation"]
print(f"{len(manifest['assets'])} manifest routes and {len(report['cores'])} cores verified independently")
