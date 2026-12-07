"""📂 Generate independent synthetic ZIP files for the linked-asset oracle."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

fixture = json.loads(Path(__file__).with_suffix(".json").read_text(encoding="utf-8"))
directory = Path(sys.argv[1])
directory.mkdir(parents=True, exist_ok=True)
source = bytes.fromhex(fixture["source"]["hex"])
expected_hash = "sha256:" + hashlib.sha256(source).hexdigest()
assert expected_hash == fixture["source"]["digest"]
for case in fixture["cases"]:
    mode = case["id"]
    normal_member = fixture["source"]["member"]
    member = "assets/../tile.bin" if mode == "traversal" else normal_member
    links = []
    for identity in fixture["links"]:
        row = {"id": identity, "path": "pics/tile.bin", "hash": expected_hash, "missing": False}
        if mode != "metadata-only":
            row["member"] = member
        if mode == "wrong-manifest-hash":
            row["hash"] = "sha256:" + "0" * 64
        links.append(row)
    manifest = {
        "schema": fixture["schema"],
        "document": "document.json",
        "preflight": "preflight-report.json",
        "links": links,
    }
    with zipfile.ZipFile(directory / (mode + ".zip"), "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("document.json", json.dumps({"links": [{"id": identity} for identity in fixture["links"]]}))
        archive.writestr("preflight-report.json", "{}")
        archive.writestr("package-manifest.json", json.dumps(manifest))
        if mode not in ("metadata-only", "bytes-omitted"):
            archive.writestr(member, b"wrong bytes" if mode == "wrong-bytes" else source)
        if mode == "orphan-member":
            archive.writestr("assets/orphan.bin", b"unreferenced")
