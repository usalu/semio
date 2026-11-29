"""🔎 Is a presentation frame deterministic alone (twice) and equal across batches? Ticket-local probe; prints pixel diff stats."""
import importlib, os, sys, tempfile
from pathlib import Path
import numpy as np
from PIL import Image
sys.path.insert(0, ".")
P = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation"
render = importlib.import_module(P + ".🥞️hierarchy.🖌️render.🐍️")
hierarchy = importlib.import_module(P + ".🥞️hierarchy.🐍️")
synthetic = importlib.import_module(P + ".🖼️posters.🧪️tests.🧰️synthetic.🐍️")
S = {"language": "en", "audience": "spectator", "resolution": "480,270", "fps": 15.0, "profile": "preview"}
scene = hierarchy.ordered_chapters()[0]["id"]
work = Path(tempfile.mkdtemp(prefix="probe-", dir=Path(os.environ["SEMIO_TEACHING_OUTPUT_ROOT"]).resolve()))
ts = [float(x) for x in sys.argv[1:]] or [0.0, 0.4]
def shoot(order, tag):
    render.frame_batch([{"video_id": scene, "phase": "focus", "t": t, "output": work / f"{tag}-{t}.png"} for t in order], S)
    return {t: np.asarray(Image.open(work / f"{tag}-{t}.png").convert("RGBA")).astype(int) for t in order}
with synthetic.captured():
    a, b, f = shoot(ts, "a1"), shoot(ts, "a2"), shoot(ts, "fwd")
    one = {t: shoot([t], f"one{t}")[t] for t in ts}
for t in ts:
    def d(x, y):
        z = np.abs(x - y); return int((z.max(axis=2) > 0).sum()), int(z.max())
    print(f"t={t} batch-vs-batch(same order) {d(a[t], b[t])}  alone-vs-batch {d(one[t], f[t])}  alone-vs-batch-again {d(one[t], a[t])}")
