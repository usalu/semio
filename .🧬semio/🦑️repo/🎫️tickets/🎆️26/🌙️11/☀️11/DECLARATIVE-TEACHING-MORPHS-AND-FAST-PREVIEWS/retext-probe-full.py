"""Ticket-local probe: the sequence of test_tower_retired_note_does_not_reappear, with the first retext frame diff dumped (location, per-frame count)."""
import importlib, json, os
from pathlib import Path
import numpy as np
from PIL import Image
from manim import Camera, FadeIn, FadeOut, Square, VGroup, tempconfig
tower = importlib.import_module("🎓️teaching.🏛️architecture.🦗️grasshopper.🎬️clip.🗼️tower.🐍️")
_full = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🎞️full.🐍️")
case = json.loads(Path("🎓️teaching/🏛️architecture/🦗️grasshopper/🎬️clip/🧪️tests/🗼️live-snapshot/🔣️.json").read_text(encoding="utf-8"))["note_lifecycle"]
out = Path(os.environ["SEMIO_TEACHING_OUTPUT_ROOT"]) / "retext"; out.mkdir(parents=True, exist_ok=True)
with tempconfig({"dry_run": True, "pixel_width": 320, "pixel_height": 180, "frame_rate": 3, "background_color": "#000000"}):
    scene = tower.Beat3_Tower(); scene.language = lambda: "en"
    def label(text):
        r = scene._say(text, (-2.35, -2.3), 22, tower.TXT); r.plain = True; return r
    old = label(case["old"])
    a = tower._morph.token("76", kind="number", color=tower.ARCH, size=1.3).move_to([.7, -2.3, 0])
    b = tower._morph.token("64", kind="number", color=tower.WARN, size=1.3).move_to([1.7, -2.3, 0])
    group = VGroup(old, a, b)
    sa = [Square(side_length=.1).shift([i*.2, 1, 0]) for i in range(case["target_count"])]
    sb = [Square(side_length=.1).shift([i*.2, 2, 0]) for i in range(case["target_count"])]
    scene.add(*sa, *sb)
    scene.play(FadeIn(old), _full.gather(sa, a, run_time=.4), _full.gather(sb, b, run_time=.4), run_time=.4)
    scene.remove(*group.get_family()[1:]); scene.add(group)
    total = label(case["total"])
    ta = [Square(side_length=.1).shift([i*.2, 1, 0]) for i in range(case["target_count"])]
    tb = [Square(side_length=.1).shift([i*.2, 2, 0]) for i in range(case["target_count"])]
    scene.play(FadeOut(group), FadeIn(total), _full.split(a, ta, run_time=.4), _full.split(b, tb, run_time=.4), run_time=.4)
    scene.play(FadeOut(VGroup(*ta, *tb)), run_time=.4); scene.remove(*ta, *tb)
    tower._retire(scene, group)
    print("total opacity", [round(float(m.get_fill_opacity()), 3) for m in total.submobjects[:3]], "stroke", [round(float(m.get_stroke_opacity()), 3) for m in total.submobjects[:3]], "fill color", total.submobjects[0].get_fill_color())
    fresh = label(case["total"])
    for i, (m, f) in enumerate(zip(total.family_members_with_points(), fresh.family_members_with_points())):
        pts = float(abs(m.points - f.points).max()) if m.points.shape == f.points.shape else "shape"
        print("glyph", i, "fillop", float(m.get_fill_opacity()), float(f.get_fill_opacity()), "strokeop", float(m.get_stroke_opacity()), float(f.get_stroke_opacity()), "sw", float(m.get_stroke_width()), float(f.get_stroke_width()), "pts", pts, "color", m.get_fill_color(), f.get_fill_color())
    oracle = Camera(pixel_width=320, pixel_height=180, frame_width=scene.camera.frame_width, frame_height=scene.camera.frame_height, background_color="#000000", background_opacity=1)
    oracle.capture_mobjects([total]); expected = np.asarray(oracle.get_image(), dtype=int)
    frames = []; original = scene.renderer.update_frame
    def update(*x, **k):
        r = original(*x, **k); frames.append(np.asarray(scene.camera.get_image(), dtype=int)); return r
    scene.renderer.update_frame = update
    scene.play(_full.retext(total, label(case["next"]), run_time=1), run_time=1)
    for i, f in enumerate(frames):
        d = np.abs(f - expected); ys, xs = np.nonzero(d.max(axis=2) > 2)
        print(i, "max", d.max(), "pixels>2", len(ys), "bbox", (int(xs.min()), int(ys.min()), int(xs.max()), int(ys.max())) if len(ys) else None)
    Image.fromarray(frames[0].astype("uint8")).save(out / "first.png"); Image.fromarray(expected.astype("uint8")).save(out / "expected.png")
