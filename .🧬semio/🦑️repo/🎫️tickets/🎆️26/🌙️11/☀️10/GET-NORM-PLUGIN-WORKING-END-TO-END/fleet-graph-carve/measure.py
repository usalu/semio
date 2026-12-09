import importlib.util, sys, os
from pathlib import Path
T = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("sba", T / "source-boundary-audit.py")
m = importlib.util.module_from_spec(spec); spec.loader.exec_module(m)
root = Path(os.environ.get("ROOT", Path.cwd()))
cache = {}
for mf in sys.argv[1:]:
    info = m.manifest_info(Path(mf))
    if info is None: print("skip", mf); continue
    for group, label, entry, test, feats in m.units_of(info):
        cfg = m.unit_cfg("macos", feats, test)
        f, s, issues = m.closure(str(entry), cfg, cache)
        print(f"{info['name']:60} {group:5} {label:28} {f:3} files {s:8} B {100*max(f/32,s/262144):5.0f}%", issues[:2])
