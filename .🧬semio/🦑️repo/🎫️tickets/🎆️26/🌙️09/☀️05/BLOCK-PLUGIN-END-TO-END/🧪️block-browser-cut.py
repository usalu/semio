"""🧪️ Check candidate browser receipts independently of the managed build."""

from hashlib import sha256
import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent
fixture = json.loads((ticket / "🧪️block-browser-cut.json").read_bytes())
release = runpy.run_path(str(ticket / "🐍️verify-next-block-release.py"))
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)

def row(path, body):
    return {"path": path, "bytes": len(body), "sha256": sha256(body).hexdigest()}

for case in fixture["cases"]:
    with TemporaryDirectory(prefix="browser-cut-", dir=generated) as scratch:
        workspace = Path(scratch)
        candidate = workspace / "site"
        (candidate / "assets").mkdir(parents=True)
        sources = fixture["sources"]
        inputs = [row(name, text.encode()) for name, text in sources.items()]
        for name, text in sources.items():
            (workspace / name).write_bytes(text.encode())
        asset = fixture["asset"]["path"]
        body = fixture["asset"]["source"].encode()
        (candidate / asset).write_bytes(body)
        output = row(asset, body)
        change = case.get("change")
        witness = {
            "version": 2, "owner": "os-dev:block2d:react",
            "inputs": [] if change == "missing-input" else inputs,
            "outputs": [output], "startup": [asset],
        }
        name = ".semio-vite-sources.json"
        payload = json.dumps(witness).encode()
        if change != "absent":
            (candidate / name).write_bytes(payload + (b" " if change == "changed-witness" else b""))
        if change == "stale-source":
            (workspace / next(iter(sources))).write_bytes(b"edited")
        if change == "stale-output":
            (candidate / asset).write_bytes(b"edited")
        files = [output]
        if change != "unissued":
            files.append(row(name, payload))
        if change == "extra-output":
            files.append(row("assets/unobserved.js", b"unobserved"))
        if change == "duplicate":
            files.append(output)
        receipt = {"version": 1, "files": files}
        if change in {"managed", "foreign"}:
            generation = {**receipt, "owner": "os-dev:block2d:react" if change == "managed" else "os-dev:block2d:wgpu"}
        else:
            generation = None
            (candidate / ".semio-site.json").write_text(json.dumps(receipt))
        try:
            release["verify_block_browser_source_cut"](candidate, workspace, tuple(sources), generation=generation)
        except ValueError as error:
            assert case["expected"] and case["expected"] in str(error), (case["name"], str(error))
        else:
            assert case["expected"] is None, case["name"]
        print(case["name"])
