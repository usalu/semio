"""🧪 Dry run (no media) of the synthetic stage scene under a profile; prints counters. Usage: synthetic-dry.py preview|final"""
import importlib, os, sys, importlib.util
from pathlib import Path
ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
sys.path.insert(0, str(ROOT))
os.environ["SEMIO_TEACHING_PROFILE"] = sys.argv[1]
os.environ.setdefault("SEMIO_TEACHING_LANGUAGE", "en")
engine = importlib.import_module("manim")
profiles = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🎚️profile.🐍️")
instrument = importlib.import_module("🎓️teaching.🏛️architecture.🔀️morph.📊️instrument.🐍️")
spec = importlib.util.spec_from_file_location("synthetic_stage", Path(__file__).parent / "synthetic-stage" / "🐍️.py")
module = importlib.util.module_from_spec(spec); spec.loader.exec_module(module)
chosen = profiles.profile(sys.argv[1])
with engine.tempconfig(dict(media_dir=str(Path(os.environ.get("SEMIO_TEACHING_OUTPUT_ROOT", "/tmp")) / "syn"), dry_run=True, skip_animations=True, disable_caching=True, pixel_width=854, pixel_height=480, frame_rate=15, progress_bar="none", verbosity="ERROR")):
    module.MorphBench().render()
print(sys.argv[1], instrument.snapshot()["counts"])
