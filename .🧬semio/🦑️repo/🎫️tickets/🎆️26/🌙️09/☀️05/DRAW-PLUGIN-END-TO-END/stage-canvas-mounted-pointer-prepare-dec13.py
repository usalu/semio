"""🪪 Stage bounded pointer preparation for the original mounted Canvas frame."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-canvas-mounted-pointer-prepare-dec13"
parent = "wgpu-mounted-canvas-candidate-contract-dec13"
checksum = "839e012df6c129d239970ca3a512d4c6dae61c25f8b827d3923ad9dd1939b19a"
archive = generated / (parent + ".zip")
assert sha256(archive.read_bytes()).hexdigest() == checksum
with ZipFile(archive) as base:
    manifest = json.loads(base.read("stage.json"))
    path, = (p for p in manifest["bases"] if p.endswith("📥️source-acquire/🦀️.rs"))
    original = base.read("tree/" + path)
    assert sha256(original).hexdigest() == manifest["outputs"][path]
module = path.removesuffix("🦀️.rs") + "🪪️pointer/🦀️.rs"
assert module not in manifest["bases"] and len(module.encode("utf-16-le")) // 2 <= 256
pointer = (ticket / "canvas-mounted-pointer-prepare-dec13.rs").read_bytes()
parent_source = original + '\n#[path = "🪪️pointer/🦀️.rs"]\npub mod pointer;\n'.encode()
index = dict(version=1, id=name, lane="agent",
             parent=dict(name=parent + ".zip", sha256=checksum),
             bases={path: manifest["bases"][path], module: None},
             dependencies={path: sha256(original).hexdigest()},
             requires=["acquisition source claim and original mounted camera handoff"])
entries = {"stage.json": json.dumps(index, ensure_ascii=False, sort_keys=True).encode(),
           "tree/" + path: parent_source, "tree/" + module: pointer}
parse = "\n".join(f"mod source_{k} {{\n{text.decode()}\n}}" for k, text in enumerate((parent_source, pointer)))
subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "-Zparse-crate-root-only", "-"],
               input=parse, text=True, check=True)
result = generated / (name + ".zip")
with ZipFile(result, "w") as stage:
    for key, body in sorted(entries.items()):
        stage.writestr(ZipInfo(key), body, compress_type=ZIP_DEFLATED)
with ZipFile(result) as stage:
    assert stage.testzip() is None
print(name, sha256(result.read_bytes()).hexdigest())
