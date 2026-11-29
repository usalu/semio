"""Ticket-local bisect: which earlier play makes the first retext frame differ from the plain render of the source? Variants by argv: none fadein split full."""
import importlib, sys
import numpy as np
from manim import Camera, FadeIn, FadeOut, Square, VGroup, tempconfig
tower = importlib.import_module("🎓️teaching.🏛️architecture.🦗️grasshopper.🎬️clip.🗼️tower.🐍️")
full = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🎞️full.🐍️")
FPS = int(__import__("os").environ.get("FPS","3"))
def run(variant):
    with tempconfig({"dry_run": True, "pixel_width": 320, "pixel_height": 180, "frame_rate": FPS, "background_color": "#000000"}):
        scene = tower.Beat3_Tower(); scene.language = lambda: "en"
        def label(t):
            r = scene._say(t, (-2.35, -2.3), 22, tower.TXT); r.plain = True; return r
        total = label("76 + 64 = 140")
        if variant == "none": scene.add(total)
        else:
            scene.play(FadeIn(total), run_time=.4)
        oracle = Camera(pixel_width=320, pixel_height=180, frame_width=scene.camera.frame_width, frame_height=scene.camera.frame_height, background_color="#000000", background_opacity=1)
        oracle.capture_mobjects([total]); expected = np.asarray(oracle.get_image(), dtype=int)
        frames = []; original = scene.renderer.update_frame
        def update(*a, **k):
            r = original(*a, **k); frames.append(np.asarray(scene.camera.get_image(), dtype=int)); return r
        scene.renderer.update_frame = update
        nxt = label("Program B → C; porthole stays")
        scene.play(full.retext(total, nxt, run_time=1), run_time=1)
        from PIL import Image; import os
        for n,f in (('frame0',frames[0]),('expected',expected)): Image.fromarray(np.clip(f[130:150,50:170]*9,0,255).astype('uint8')).resize((960,160),Image.NEAREST).save(os.path.join(os.environ['SEMIO_TEACHING_OUTPUT_ROOT'],f'{variant}-{n}.png'))
        print('MOB',variant,[type(m).__name__ for m in scene.mobjects])
        return [int(np.abs(f - expected).max()) for f in frames]
for v in sys.argv[1:]:
    print("RESULT", v, run(v), run(v))
