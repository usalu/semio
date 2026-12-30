import gzip
import hashlib
import json
import runpy
import tempfile
from pathlib import Path

ticket = Path(__file__).resolve().parent
inspect = runpy.run_path(str(ticket / "verify-pages-inventory-dec28.py"))["inspect"]


def row(path, value):
    return {"path": path, "bytes": len(value), "sha256": hashlib.sha256(value).hexdigest()}


def expect_refusal(root, core, phrase):
    try:
        inspect(root, core, require_release=True)
    except ValueError as error:
        assert phrase in str(error), error
    else:
        raise AssertionError(f"Expected refusal mentioning {phrase}")


with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated") as directory:
    fixture = Path(directory)
    root = fixture / "site"
    root.mkdir()
    core = fixture / "draw.core.wasm"
    core.write_bytes(b"\x00asm\x01\x00\x00\x00")
    starter = {
        "index.html": b"<html></html>",
        "404.html": b"<html></html>",
        "semio-boot-test.js": b"",
        "🧾️packed.json": b'{"schema":"semio.web.packed-files/v1","files":[]}',
    }
    asset = {core.name + ".gz.bin": gzip.compress(core.read_bytes(), mtime=0)}
    files = [{**row(name, value), "start": True} for name, value in starter.items()]
    files.extend(row(name, value) for name, value in asset.items())
    version_payload = json.dumps(["release", files], ensure_ascii=False, separators=(",", ":")).encode()
    manifest = json.dumps({
        "schema": "semio.release/v1",
        "kind": "release",
        "version": hashlib.sha256(version_payload).hexdigest(),
        "entry": "index.html",
        "files": files,
    }, ensure_ascii=False).encode()
    content = {
        **starter, **asset,
        ".nojekyll": b"",
        "semio-release.json": manifest,
        "semio-offline.js": b"const RELEASE = " + manifest + b";\n",
    }
    for name, value in content.items():
        (root / name).write_bytes(value)
    receipt = root / ".semio-site.json"
    expect_refusal(root, core, "managed site receipt")
    receipt.write_text(json.dumps({"version": 1, "files": [row(name, value) for name, value in content.items()]}))
    expect_refusal(root, None, "issued Draw core")
    report = inspect(root, core, require_release=True)
    assert report["kind"] == "release"
    assert report["files"] == 5
    assert report["drawCore"]["bytes"] == len(core.read_bytes())
    print("Release admission accepted issued core and managed receipt after refusing both missing dependencies.")
