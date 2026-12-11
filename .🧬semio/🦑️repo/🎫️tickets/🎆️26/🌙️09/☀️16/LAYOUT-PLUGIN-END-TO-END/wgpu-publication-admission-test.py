"""🧪 Exercise the WGPU proof reader without starting its browser."""
import ast
import hashlib
import json
from pathlib import Path
import tempfile

ticket = Path(__file__).resolve().parent
path = ticket / "wgpu-published-browser.py"
tree = ast.parse(path.read_text(encoding="utf-8"))
reader = next((node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "read_pinned_proof"), None)
assert reader is not None, "WGPU publisher does not pin proof bytes"
scope = {"Path": Path, "json": json, "hashlib": hashlib}
exec(compile(ast.Module(body=[reader], type_ignores=[]), str(path), "exec"), scope)
cases = json.loads((ticket / "wgpu-publication-admission-cases.json").read_text(encoding="utf-8"))
generated = ticket / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="wgpu-proof-", dir=generated) as scratch:
    for case in cases:
        name = "layout-wgpu-stamped-bundles.json" if case["bundles"] else "layout-wgpu-full-module-proof.json"
        publication = {"boot": "bundle"} if case["bundles"] else {"layout.wasm": "module"}
        current = json.dumps(publication, separators=(",", ":")).encode()
        candidate = Path(scratch) / name
        candidate.write_bytes(current if case["unchanged"] else current + b"\n")
        digest = hashlib.sha256(current).hexdigest()
        try:
            actual = scope["read_pinned_proof"](candidate, digest)
        except ValueError:
            assert not case["allowed"], case["name"]
        else:
            assert case["allowed"] and actual == json.loads(current), case["name"]
print(f"{len(cases)} WGPU publication proof cases passed")
