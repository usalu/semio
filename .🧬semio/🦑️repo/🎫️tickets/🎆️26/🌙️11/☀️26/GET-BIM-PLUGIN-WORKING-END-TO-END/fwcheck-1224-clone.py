"""🧊️ Private APFS snapshot of the live tree in the frozen-build.py layout, without its store overrides or closure check."""
import importlib.util, os, pathlib, sys, time

HERE = pathlib.Path(__file__).resolve().parent
os.environ["FROZEN"] = sys.argv[1]
spec = importlib.util.spec_from_file_location("frozen", HERE / "frozen-build.py")
frozen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(frozen)
frozen.override = lambda: True
frozen.check = lambda *a, **k: True
started = time.strftime("%F %T")
frozen.create([])
print("snapshot", started, "to", time.strftime("%F %T"))
