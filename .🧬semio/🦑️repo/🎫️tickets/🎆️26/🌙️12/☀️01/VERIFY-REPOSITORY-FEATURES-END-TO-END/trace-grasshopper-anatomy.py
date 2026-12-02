import faulthandler
from functools import wraps
import importlib
import os
import sys
from pathlib import Path
from time import perf_counter

from manim import tempconfig


root = next(parent for parent in Path(__file__).resolve().parents if (parent / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
target = "🎓️teaching.🏛️architecture.🦗️grasshopper.🎬️clip.🦴️anatomy.🐍️"
directory = Path(sys.argv[1]).resolve()
directory.mkdir(parents=True, exist_ok=True)
os.environ.setdefault("SEMIO_TEACHING_CACHE_ROOT", str(directory.parent / "cache"))


class FirstAnimation(Exception):
    pass


def reached_animation(*args, **kwargs):
    raise FirstAnimation


def trace(owner, name):
    original = getattr(owner, name)

    @wraps(original)
    def measured(*args, **kwargs):
        begin = perf_counter()
        print(f"Starting {name}", flush=True)
        try:
            return original(*args, **kwargs)
        finally:
            print(f"Leaving {name} after {perf_counter() - begin:.3f}s", flush=True)

    setattr(owner, name, measured)


faulthandler.dump_traceback_later(int(sys.argv[2]) if len(sys.argv) > 2 else 25, exit=True)
try:
    module = importlib.import_module(target)
    scene_type = module.Beat1_Anatomy
    for owner, name in (
        (module._drawing, "_section_order"),
        (module._drawing, "_load_order"),
        (module._drawing, "_paint_ordered"),
        (module._snapshot, "capture"),
        (scene_type, "step"),
    ):
        trace(owner, name)
    with tempconfig({
        "media_dir": str(directory),
        "pixel_width": 854,
        "pixel_height": 480,
        "frame_rate": 15,
        "renderer": "cairo",
        "dry_run": True,
    }):
        scene = scene_type()
        scene.play = reached_animation
        scene.construct()
except FirstAnimation:
    print("Scene reached the first animation within the diagnostic budget")
finally:
    faulthandler.cancel_dump_traceback_later()
