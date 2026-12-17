#!/usr/bin/env python3
"""🧷 Reuse pinned unaffected metadata for the reconciled Viewer check."""
import hashlib
import json
import os
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
prior = generated / "vpr2"
out = generated / "vfr3"
assert not out.exists()
pins = json.loads((generated / "vpr2-pins.json").read_text())
rebuild = {"libsemio_s_artifact_draw_drawing_scene.rmeta", "libsemio_s_artifact_draw_drawing_scene_paint.rmeta", "libsemio_s_artifact_draw_drawing_scene_mounted.rmeta"}
out.mkdir()
kept = {}
for name,digest in pins.items():
    if name in rebuild: continue
    source = prior / name
    assert hashlib.sha256(source.read_bytes()).hexdigest() == digest, name
    os.link(source, out / name)
    kept[name] = digest
(generated / "vfr3-pins.json").write_text(json.dumps(kept,ensure_ascii=False))
source = (ticket / "resume-draw-viewer-paired-metadata-dec12.py").read_text()
source = source.replace("draw-viewer-paired-image-reference-dec12.zip", "draw-mounted-fully-reconciled-dec13.zip")
source = source.replace("5171c60e63e2c4556d035ab2fdc307caa8a4b9228d7bd6febd24c48845ff7143", "bdaafb07b9260b46e18e7eb161432929a4fcfb9973b5e51424ff5e5f3cd13ce3")
source = source.replace('authority = generated / ("m" + hashlib.sha256(scope.encode()).hexdigest()[:5])', 'authority = generated / ("n" + hashlib.sha256(scope.encode()).hexdigest()[:5])')
(ticket / "check-viewer-reconciled-metadata-dec13.py").write_text(source)
consumer = (ticket / "check-draw-viewer-paired-consumer-native-dec12.py").read_text()
consumer = consumer.replace('out = generated / "vconsumer"', 'out = generated / "vfconsumer"')
(ticket / "check-viewer-reconciled-consumer-dec13.py").write_text(consumer)
print(json.dumps({"hardlinked":len(kept),"rebuild":sorted(rebuild)}))
