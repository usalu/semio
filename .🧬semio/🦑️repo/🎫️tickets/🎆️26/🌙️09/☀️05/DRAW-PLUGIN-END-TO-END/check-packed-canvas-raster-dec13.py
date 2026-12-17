"""🧪 Link the packed Canvas raster path against the cached native worker and value crates."""
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import json
import os
import re
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
reuse = "--reuse" in sys.argv
name, digest = (
    ("wgpu-mounted-canvas-paired-sources-dec13.zip", "d259906c2d7c416a481a0ff2586f251a9ac1a4183279679c57bd2d83982b0a01")
    if reuse else
    ("wgpu-mounted-canvas-preparation-packed-dec13.zip", "b3636f4a8f38c78e2ab29258b8e6f773d52abab0a181b5fa886aec5104f6e6ae")
)
archive = generated / name
assert sha256(archive.read_bytes()).hexdigest() == digest
bindings = {
    "/📥️source/🦀️.rs": "binary-source-preallocated-bound-test-source.rs",
    "/🖼️image/📥️decode/🦀️.rs": "image-decode-preallocated-bound-candidate.rs",
    "/📷️png/📥️decode/🦀️.rs": "png-marker-test-source.rs",
    "/🧱️inflate-state/🦀️.rs": "inflate-state-marker-candidate.rs",
    "/🚰️inflater/🦀️.rs": "inflater-marker-candidate.rs",
}
template = (generated / "canvas-source-worker-cell-test-entry.rs").read_text()
response = generated / "canvas-parked-frame-dispatch-test.rsp"
with TemporaryDirectory(prefix="pr-", dir=generated) as scratch, ZipFile(archive) as stage:
    scratch = Path(scratch)
    manifest = json.loads(stage.read("stage.json"))
    def packed(suffix):
        path, = (path for path in manifest["outputs"] if path.endswith(suffix))
        data = stage.read("tree/" + path)
        assert sha256(data).hexdigest() == manifest["outputs"][path]
        return Path(path), data.decode()

    for index, (suffix, fixture) in enumerate(bindings.items()):
        path, source = packed(suffix)
        def absolute(match):
            target = (path.parent / match[1]).absolute()
            assert target.is_file(), target
            return "#[path = " + json.dumps(str(target), ensure_ascii=False) + "]"
        if fixture in {"binary-source-preallocated-bound-test-source.rs", "png-marker-test-source.rs"}:
            source, removed = re.subn(r'#\[cfg\(test\)\]\n#\[path[^\n]*\nmod [a-z_]+;\n?', "", source)
            assert removed == 1, (fixture, removed)
        source = re.sub(r'#\[path\s*=\s*"([^"]+)"\]', absolute, source)
        source_file = scratch / f"codec-{index}.rs"
        source_file.write_text(source)
        from_path = str(generated / fixture)
        assert template.count(from_path) == 1, fixture
        template = template.replace(from_path, str(source_file))
    _, packet = packed("/🪣️packet-image-and-blend/🦀️.rs")
    start = packet.index("/// 🧺 Owns bounded raster requests")
    collector = packet[start:packet.index("    pub fn publish_next(", start)] + "}\n"
    before = packet.rindex("\n", 0, packet.index("pub struct CanvasRasterConversion {")) + 1
    while packet[:before].rstrip().splitlines()[-1].startswith(("///", "#[")):
        before = packet.rindex("\n", 0, before - 1) + 1
    implementation = packet[before:packet.index("pub fn draw_checkerboard(", before)]
    start = template.index("/// 🧺 Owns bounded raster requests")
    stop = template.index("#[path", template.index("mod conversion", start))
    worker = f'include!({json.dumps(str(ticket / "canvas-source-worker-dec13.rs"), ensure_ascii=False)});'
    assert template[start:stop].count(worker) == 1
    fixture_file = ticket / "check-packed-canvas-raster-dec13.rs"
    if reuse:
        assert collector.count("fn own_canvas_raster_text(") == 1
        template = (template[:start] + "mod conversion { use super::*;\n" + collector + implementation + worker
                    + "\n}\nuse conversion::CanvasRasterRequests;\n" + template[stop:])
        fixture = fixture_file.read_text()
        anchor = 'requests.collect("surface", &key, &data_url).unwrap();'
        assert fixture.count(anchor) == 1
        fixture_file = scratch / "shared-asset.rs"
        fixture_file.write_text(fixture.replace(anchor, 'requests.collect_asset("surface", &key, &data_url).unwrap();'))
    else:
        template = template[:start] + collector + "mod conversion { use super::*;\n" + implementation + worker + "\n}\n" + template[stop:]
    root = scratch / "entry.rs"
    fixture = json.dumps(str(fixture_file), ensure_ascii=False)
    root.write_text(template + f"\n#[path = {fixture}] mod packed_round_trip;\n")
    output = scratch / "tests"
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "--cap-lints=allow", "--test",
                    "@" + str(response), str(root), "-o", str(output)], check=True)
    witness = generated / "draw-wire-capture-dec13/raster.json"
    environment = dict(os.environ)
    if witness.is_file():
        (key, url), = json.loads(witness.read_text())
        environment.update(DRAW_VIEWER_RASTER_KEY=key, DRAW_VIEWER_RASTER_URL=url)
    subprocess.run([str(output), "--test-threads=1"], check=True, env=environment)
