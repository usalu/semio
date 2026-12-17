from hashlib import file_digest
from pathlib import Path
from urllib.parse import quote
from urllib.request import urlopen
import argparse
import mmap

GUEST_CUT = "b82d38591ddfa1fa147e2879e9c473f5b2ebe34f7bc5d31049443a1dd48fd3c0"
RENDERER = "semio-renderer-wgpu-component_bg.wasm"
GUEST = "semio_hub_raster_component.core.wasm"
GUEST_SHA = "848055e388c201b13a74eb50d46d474cc8999ba6aa624f7a747658b92bbacb8f"

parser = argparse.ArgumentParser(description="Attest the Raster WebGPU browser artifact bytes")
parser.add_argument("renderer_digest")
parser.add_argument("--url", default="http://127.0.0.1:6161")
parser.add_argument("--guest-digest", default=GUEST_CUT)
parser.add_argument("--guest-sha")
parser.add_argument("--frame-worker-sha", default="839844eedc9a06801ec3d1d000ea398d97a03f6472b3334a607746d0bcd0ee6b")
args = parser.parse_args()
products = Path(".cache/b/p/m")
renderer_base = products / "renderer/513017abe154c7333be5/prototype"
renderer = (renderer_base / "wasm" if args.renderer_digest == "live" else renderer_base / "cut" / args.renderer_digest / "wasm") / RENDERER
guest = products / "c" / args.guest_digest / "browser/prototype/modules/🖨️raster" / GUEST

def sha(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()

with renderer.open("rb") as stream, mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as payload:
    for marker in (b"document_census=", b"built_node_census=", b"retained-ui"):
        assert payload.find(marker) >= 0, marker

guest_digest = sha(guest)
if args.guest_sha:
    assert guest_digest == args.guest_sha, (guest_digest, args.guest_sha)
if args.guest_digest == GUEST_CUT:
    assert guest_digest == GUEST_SHA

expected = {
    f"renderer-modules/wgpu/{RENDERER}": sha(renderer),
    "🚀️boot.js/🟨️.js": "9ecfe26539805f4efb5d0bb4ab6f7fbee88afec30f76a8e72245b267cd3d7603",
    "🎞️frame-worker.js/🟨️.js": args.frame_worker_sha,
    f"🔌️plugin-modules/🖨️raster/{GUEST}": guest_digest,
}
for route, digest in expected.items():
    with urlopen(f"{args.url.rstrip('/')}/{quote(route)}", timeout=20) as stream:
        actual = file_digest(stream, "sha256").hexdigest()
    assert actual == digest, (route, actual, digest)
    print(route, actual)
