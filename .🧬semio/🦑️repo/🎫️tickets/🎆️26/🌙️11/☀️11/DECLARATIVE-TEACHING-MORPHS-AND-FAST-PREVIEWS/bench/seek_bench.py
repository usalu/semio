"""⏱️ Seek cost of one declarative transition: `interpolate(alpha)` at 200 seeded random alphas after `begin()`, preview swap against full morph, on the synthetic 192-item scatter. Prints median and p95 in ms as JSON. Usage: seek_bench.py preview|final [items]"""
import importlib, importlib.util, json, math, os, random, statistics, sys, time
from pathlib import Path
ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
profile_name, items = sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "192"
os.environ["SEMIO_TEACHING_PROFILE"], os.environ["SYN_ITEMS"] = profile_name, items
os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "en")
engine = importlib.import_module("manim")
profiles = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎚️profile.🐍️")
module_spec = importlib.util.spec_from_file_location("synthetic_stage", Path(__file__).parent / "synthetic-stage" / "🐍️.py")
synthetic = importlib.util.module_from_spec(module_spec); module_spec.loader.exec_module(synthetic)
morph = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.🐍️")
with engine.tempconfig(dict(media_dir="/tmp/seek", dry_run=True, disable_caching=True, pixel_width=854, pixel_height=480, frame_rate=15, progress_bar="none", verbosity="ERROR")):
    scene = engine.Scene()
    stage = morph.stage(scene, str(synthetic.DOCUMENT))
    colours = ["#4C9AFF", "#36B37E", "#FFAB00", "#FF5630"]
    import numpy as np
    stage.bind("items.small", [synthetic._small(np.array([-4.2 + 0.8 * (i % 12), 0.6 - 0.8 * (i // 12), 0.0]), colours[i % 4]) for i in range(synthetic.ITEMS)])
    stage.bind("items.tokens", [morph.token(str(i), kind="item", color=colours[i % 4]).move_to(np.array([-4.2 + 0.8 * (i % 12), -1.4 - 0.8 * (i // 12), 0.0])) for i in range(synthetic.ITEMS)])
    scene.add(stage.mobject("items.small"))
    animation = stage.transition("items.scatter")
    scene.compile_animation_data(animation)
    scene.begin_animations()
    rng, times = random.Random(7), []
    for _ in range(200):
        alpha = rng.random()
        began = time.perf_counter(); animation.interpolate(alpha); times.append((time.perf_counter() - began) * 1000)
    times.sort()
    print(json.dumps({"profile": profile_name, "items": int(items), "seek_median_ms": round(statistics.median(times), 2), "seek_p95_ms": round(times[math.ceil(.95 * len(times)) - 1], 2)}))
