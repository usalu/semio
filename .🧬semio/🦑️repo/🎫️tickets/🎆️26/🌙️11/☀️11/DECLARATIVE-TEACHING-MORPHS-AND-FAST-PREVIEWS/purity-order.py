"""🔎 Ticket-local probe: does the position inside a browser batch (cold versus warm browser process) change the pixels? Renders a batch with repeated timestamps and prints the pairwise pixel differences."""
import importlib, os, sys, tempfile
from pathlib import Path
import numpy as np
from PIL import Image
sys.path.insert(0, ".")
P = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation"
render = importlib.import_module(P + ".🥞️hierarchy.🖌️render.🐍️")
hierarchy = importlib.import_module(P + ".🥞️hierarchy.🐍️")
synthetic = importlib.import_module(P + ".🖼️posters.🧪️tests.🧰️synthetic.🐍️")
S = {"language": "en", "audience": "spectator", "resolution": os.environ.get("RES", "480,270"), "fps": 15.0, "profile": "preview"}
scene = hierarchy.ordered_chapters()[0]["id"]
work = Path(tempfile.mkdtemp(prefix="order-", dir=Path(os.environ["SEMIO_TEACHING_OUTPUT_ROOT"]).resolve()))
order = [float(x) for x in sys.argv[1:]]
with synthetic.captured():
    meta = render.frame_batch([{"video_id": scene, "phase": "focus", "t": t, "output": work / f"{i}-{t}.png"} for i, t in enumerate(order)], S)

def flat(x, prefix=""):
    if isinstance(x, dict):
        for k, v in x.items(): yield from flat(v, prefix + "/" + str(k))
    elif isinstance(x, list):
        for i, v in enumerate(x): yield from flat(v, prefix + "[" + str(i) + "]")
    else: yield prefix, x
for i, t in enumerate(order):
    for j in range(i):
        if order[j] == t:
            a, b = dict(flat(meta[j]["browser"])), dict(flat(meta[i]["browser"]))
            diffs = [(k, a.get(k), b.get(k)) for k in sorted(set(a) | set(b)) if a.get(k) != b.get(k)]
            print(f"RESULT meta t={t} {j} vs {i}: {len(diffs)} differing fields", len(diffs))
            for d in diffs[:60]: print("DIFF", d)
            print("LAYERS", [(l["id"], round(l["rect"]["width"]), round(l["rect"]["height"]), l["strip_transform"], l["interactive"], len(l["cards"])) for l in meta[i]["browser"]["layers"]])
imgs = [np.asarray(Image.open(work / f"{i}-{t}.png").convert("RGBA")).astype(int) for i, t in enumerate(order)]
for i, t in enumerate(order):
    for j in range(i):
        if order[j] == t:
            d = np.abs(imgs[i] - imgs[j]); print(f"RESULT t={t} position {j} vs {i}: {(d.max(axis=2) > 0).sum()} px, max {d.max()}")
