"""Ticket-local probe: where does the first frame of a retext differ from the plain frame of its source, and does the font matter?"""
import importlib, os, sys
import numpy as np
from PIL import Image
from manim import Camera, Scene, VGroup, tempconfig
tower = importlib.import_module("🎓️teaching.🏛️architecture.🦗️grasshopper.🎬️clip.🗼️tower.🐍️")
full = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🎞️full.🐍️")
out = os.path.join(os.environ["SEMIO_TEACHING_OUTPUT_ROOT"], "retext")
os.makedirs(out, exist_ok=True)
mode = sys.argv[1] if len(sys.argv) > 1 else "retext"
with tempconfig({"dry_run": True, "pixel_width": 320, "pixel_height": 180, "frame_rate": 3, "background_color": "#000000"}):
    scene = tower.Beat3_Tower(); scene.language = lambda: "en"
    def label(text):
        r = scene._say(text, (-2.35, -2.3), 22, tower.TXT); r.plain = True; return r
    total = label("76 + 64 = 140"); scene.add(total)
    oracle = Camera(pixel_width=320, pixel_height=180, frame_width=scene.camera.frame_width, frame_height=scene.camera.frame_height, background_color="#000000", background_opacity=1)
    oracle.capture_mobjects([total]); expected = np.asarray(oracle.get_image(), dtype=int)
    frames = []; original = scene.renderer.update_frame
    def update(*a, **k):
        r = original(*a, **k); frames.append(np.asarray(scene.camera.get_image(), dtype=int)); return r
    scene.renderer.update_frame = update
    nxt = label("Program B → C; porthole stays")
    anim = full.retext(total, nxt, run_time=1) if mode == "retext" else None
    print("class", type(total).__name__, "submobjects", len(total.submobjects), "family", len(total.family_members_with_points()))
    scene.play(anim, run_time=1)
    d = np.abs(frames[0] - expected); ys, xs = np.nonzero(d.max(axis=2))
    print("max", d.max(), "pixels", len(ys), "bbox", (xs.min(), ys.min(), xs.max(), ys.max()) if len(ys) else None)
    Image.fromarray(frames[0].astype("uint8")).save(os.path.join(out, "first.png")); Image.fromarray(expected.astype("uint8")).save(os.path.join(out, "expected.png"))
    Image.fromarray(np.clip(d * 10, 0, 255).astype("uint8")).save(os.path.join(out, "diff.png"))
