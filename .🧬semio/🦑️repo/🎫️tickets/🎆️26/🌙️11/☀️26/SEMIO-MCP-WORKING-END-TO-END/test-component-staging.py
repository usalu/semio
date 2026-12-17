import hashlib
import json
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
stage = runpy.run_path(str(ticket / "describe-component.py"))["stage_model"]

with TemporaryDirectory(dir=generated, prefix="s-") as directory:
    root = Path(directory)
    catalog = root / "c"
    catalog.mkdir()
    (catalog / "🦀️catalog.json").write_text(json.dumps({"plugins": [{"pluginId": "test", "cratePath": "test"}]}), encoding="utf-8")
    stage.__globals__.update(CATALOG=catalog, OUTPUT=root / "d")
    component, descriptor, actor = (root / name for name in ("w", "p", "a"))
    component.write_bytes(b"component")
    descriptor.write_bytes(b"descriptor")
    actor.write_bytes(b"abc")
    stage(component, descriptor, actor, "test", hashlib.sha256(component.read_bytes()).digest())
    manifest = json.loads(json.loads((root / "tested-model-test.json").read_text(encoding="utf-8"))["SEMIO_MCP_COMPONENT_MODELS"])
    model, = manifest["models"]
    assert model["preparedActor"] == {
        "imageSha256": "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        "imageBytes": 3,
    }
    assert (Path(model["root"]) / "📦️component.wasm").read_bytes() == component.read_bytes()

    descriptor.write_bytes(b"descriptor without image")
    stage(component, descriptor, None, "test", hashlib.sha256(component.read_bytes()).digest())
    manifest = json.loads(json.loads((root / "tested-model-test.json").read_text(encoding="utf-8"))["SEMIO_MCP_COMPONENT_MODELS"])
    model, = manifest["models"]
    assert "preparedActor" not in model
    assert not (Path(model["root"]) / "📦️actor.semio").exists()
    assert (Path(model["root"]) / "📦️component.wasm").read_bytes() == component.read_bytes()
