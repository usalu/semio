"""📐 Capture the actual guarded Draw Viewer scene lanes for renderer conformance."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch
import json
import os
import sqlite3
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
source = ticket / "run-mounted-editor-projection-native-dec13.py"
body = source.read_text()
read_text = Path.read_text

def insert_once(text, anchor, replacement):
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, replacement, 1)

def instrumented_read(path, *args, **kwargs):
    text = read_text(path, *args, **kwargs)
    if path == ticket / "mounted-peer-parent-native-dec13.rs":
        anchor = "!layers.lane.is_empty() && !sources.lane.is_empty()"
        instrument = """let directory = std::path::PathBuf::from(std::env::var("DRAW_CAPTURE_DIRECTORY").unwrap());
            for (file, lane) in [("layers.json", layers.lane), ("raster.json", sources.lane)] {
                let content = semio_plugin::ScenePageSource::page_text(lane, 0..lane.len()).unwrap();
                std::fs::write(directory.join(file), content.as_bytes()).unwrap();
            }
            """
        return insert_once(text, anchor, instrument + anchor)
    if path == ticket / "viewer-shared-raster-scale-native-dec12.rs":
        anchor = 'let layer_json:serde_json::Value=serde_json::from_str(&layers).unwrap();'
        instrument = """let directory = std::path::PathBuf::from(std::env::var("DRAW_CAPTURE_DIRECTORY").unwrap());
   std::fs::write(directory.join(format!("layers-{count}.json")), layers.as_bytes()).unwrap();
   std::fs::write(directory.join(format!("rasters-{count}.json")), sources.as_bytes()).unwrap();
   """
        return insert_once(text, anchor, instrument + anchor)
    if path == ticket / "run-mounted-in-place-vector-seam-native-dec12.py":
        anchor = '        subprocess.run([str(dest),"mounted_activation_hydration_"'
        test = '        subprocess.run([str(dest),"mounted_peer_parent_upgrades_completed_geometry_without_a_revision_change","--nocapture","--test-threads=1"], check=True, timeout=120, env={**os.environ,"RUST_MIN_STACK":"8388608","CARGO_MANIFEST_DIR":str(manifest.parent)})\n'
        scale = test.replace("mounted_peer_parent_upgrades_completed_geometry_without_a_revision_change", "mounted_viewer_scale_shared_raster_is_emitted_once")
        return insert_once(text, anchor, test + scale + anchor)
    return text

scene = Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene")
stage = generated / "draw-editor-mounted-peer-test-dec13.zip"
with TemporaryDirectory(prefix="dw-", dir=generated) as scratch:
    tmp = Path(scratch)
    os.environ["DRAW_CAPTURE_DIRECTORY"] = scratch
    os.environ["DRAW_VIEWER_SCALE_CASES"] = str(ticket / "viewer-shared-raster-scale-cases-dec12.json")
    sys.argv = [str(source), str(ticket), str(scene), str(stage), scratch]
    with patch.object(Path, "read_text", instrumented_read):
        exec(compile(body, str(source), "exec"), {"__name__": "__main__"})
    capture = generated / "draw-wire-capture-dec13"
    capture.mkdir(exist_ok=True)
    for name in ("layers.json", "raster.json", "layers-256.json", "rasters-256.json"):
        data = (tmp / name).read_bytes()
        value = json.loads(data)
        assert isinstance(value, list) and value
        with sqlite3.connect(":memory:") as oracle:
            assert oracle.execute("select json_array_length(?)", (data.decode(),)).fetchone() == (len(value),)
        (capture / name).write_bytes(data)
        print(name, len(data), len(value), sha256(data).hexdigest())
