import hashlib
import json
import os
import shutil,subprocess,sys
from pathlib import Path

def checksum(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
target = generated / "wasm-target/wasm32-wasip2/debug"
compositions = "🌎️hub/🧩️compositions"
paths = {
    "note": "🗒️note/🧩️component",
    "gis": "🌍️gis/🧩️component",
    "wfc": "🀄️wfc/🧩️component",
    "stdio-text": "🗄️stdio/🧩️extensions/🔤️text/🧩️component",
}
models = []
for plugin, owner in paths.items():
    crate = f"{compositions}/{owner}/📦️packages/🦀️rust"
    source = target / f"semio_hub_{plugin.replace('-', '_')}_component.wasm"
    linked = generated / "ready" / source.name
    if linked.is_file() and (not source.exists() or linked.stat().st_mtime > source.stat().st_mtime):
        source = linked
    if not source.is_file():
        continue
    if source != linked and source.stat().st_size > 512 * 1024 * 1024:
        linked.parent.mkdir(exist_ok=True)
        subprocess.run([sys.executable,str(ticket / "strip-wasm.py"),str(source),str(linked)],check=True,stdout=sys.stderr)
        source = linked
    digest = hashlib.sha256((checksum(source) + checksum(Path(compositions) / owner / "🔣️.json")).encode()).hexdigest()
    root = generated / "browser/prototype/component-models" / hashlib.sha256(crate.encode()).hexdigest()[:24] / digest[:24]
    if len(str(root)) > 224 or any(len(str(root / name)) > 256 for name in ("📦️component.wasm", "🔣️.json")):
        raise ValueError(f"Model path exceeds its bound: {root}")
    root.mkdir(parents=True, exist_ok=True)
    for src, name in ((source, "📦️component.wasm"), (Path(compositions) / owner / "🔣️.json", "🔣️.json")):
        dest = root / name
        if dest.exists():
            if checksum(dest) != checksum(src):
                raise ValueError(f"Staged model changed: {dest}")
        else:
            shutil.copyfile(src, dest)
    models.append({"pluginId": plugin, "cratePath": crate, "root": str(root)})
if not models:
    raise SystemExit("No completed component binaries available")
manifest = {"version": 1, "mode": "prototype", "models": models}
pending = generated / f"wasm-models-{os.getpid()}.pending"
pending.write_text(json.dumps(manifest, ensure_ascii=False), encoding="utf-8")
pending.replace(generated / "wasm-models.json")
print(json.dumps(manifest, ensure_ascii=False))
