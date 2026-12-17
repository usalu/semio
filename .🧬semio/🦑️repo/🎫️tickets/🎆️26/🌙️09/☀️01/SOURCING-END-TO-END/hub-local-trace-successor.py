from pathlib import Path
import os, runpy, stat, sys
here = Path(__file__).resolve().parent
trace = here / "🗑️generated/hub-unit-stage-local-dec16.txt"
if not stat.S_ISREG(trace.lstat().st_mode): raise ValueError("regular trace file required")
os.environ["SEMIO_UNIT_CACHE_STAGE_TRACE"] = str(trace)
os.environ["SEMIO_UNIT_CACHE_REMOTE"] = "off"
os.environ.pop("S_HUB_EXACT_SOURCE_CUT", None)
sys.argv = [str(here / "hub-user-route-supervisor.py"), "hub-repaired-local-trace-dec16"]
runpy.run_path(sys.argv[0], run_name="__main__")
