"""🔎 Prints rest frames and realistic boxes of one asset: `python3.12 facts-park.py <folder>/<slug>`."""
import json, sys
from pathlib import Path
K = next(p for p in Path(__file__).resolve().parents if (p / "slot.py").is_file())
sys.path.insert(0, str(K.parents[2] / "🌙️11/☀️30/STAFFAGE-STYLES-LIBRARY-ROLL-OUT-ALL-ASSETS-ALL-SCALES"))
import engine
d = json.loads(engine.facts("futuristic", sys.argv[1]).read_text(encoding="utf-8"))
print([k for k in d])
for s, b in d["bounds"].items(): print(s, [round(x, 4) for x in b])
r = lambda v: [round(x, 4) for x in v]
for b, f in d["frames"].items(): print(b, "o", r(f["o"]), "u", r(f["u"]), "v", r(f["v"]), "w", r(f["w"]))
