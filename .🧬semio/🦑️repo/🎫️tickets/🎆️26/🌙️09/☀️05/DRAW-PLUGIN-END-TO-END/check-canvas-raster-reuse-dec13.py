"""🧪 Exercise the actual staged raster collector on the captured repeated-layout fixture."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import json
import os
import sqlite3
import subprocess

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
capture = generated / "draw-wire-capture-dec13"
raw = (capture / "layers-256.json").read_text()
assert sha256(raw.encode()).hexdigest() == "452ff7621a995614b04d4756e5b1ce25707da6027776085b60f24ebe60fde0e8"
(key, url), = json.loads((capture / "rasters-256.json").read_text())
references = sum(layer.get("image", {}).get("assetId") == key for layer in json.loads(raw))
with sqlite3.connect(":memory:") as oracle:
    assert oracle.execute("select count(*) from json_each(?) where json_extract(value,'$.image.assetId')=?", (raw, key)).fetchone() == (references,)
archive = generated / "wgpu-canvas-raster-reuse-dec13.zip"
assert sha256(archive.read_bytes()).hexdigest() == "1979bfd1d172e0da9b89a64db60d30902656b2a5e0f98f09705a8586adaadf73"
with ZipFile(archive) as staged:
    name, = (n for n in staged.namelist() if n.endswith("🪣️packet-image-and-blend/🦀️.rs"))
    packet = staged.read(name).decode()
    start = packet.index("/// 🧺 Owns bounded raster requests")
    end = packet.index("    pub fn publish_next(", start)
    collector = packet[start:end]
    assert "pub(super) fn collect_asset" in collector
    assert "pub struct CanvasRasterRequest" in collector
tests = (ticket / "check-canvas-raster-reuse-dec13.rs").read_text()
source = "mod collector {\nconst RASTER_UPLOAD_BYTE_CAPACITY:usize=1024*1024;\nconst RASTER_UPLOAD_KEY_BYTE_CAPACITY:usize=4096;\n" + collector + "}\n" + tests + "}\n"
response = generated / "canvas-parked-frame-dispatch-test.rsp"
with TemporaryDirectory(prefix="rr-", dir=generated) as scratch:
    binary = Path(scratch) / "tests"
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "--test",
                    "--cap-lints=allow", "@" + str(response), "-", "-o", str(binary)], input=source, text=True, check=True)
    subprocess.run([str(binary)], env={**os.environ, "DRAW_REUSE_RASTER_KEY": key, "DRAW_REUSE_RASTER_URL": url,
                                      "DRAW_REUSE_REFERENCE_COUNT": str(references)}, check=True)
