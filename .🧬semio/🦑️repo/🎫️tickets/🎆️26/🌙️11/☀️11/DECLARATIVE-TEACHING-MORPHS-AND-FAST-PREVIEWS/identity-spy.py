"""🔎 Ticket-local probe: why does the handoff identity change during a canonical batch? Spies the source list and file hashes before and after one probe batch."""
import hashlib, importlib, os, sys, tempfile
from pathlib import Path
sys.path.insert(0, ".")
P = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation"
b = importlib.import_module(P + ".🌐️browser.🐍️")
render = importlib.import_module(P + ".🥞️hierarchy.🖌️render.🐍️")
hierarchy = importlib.import_module(P + ".🥞️hierarchy.🐍️")
synthetic = importlib.import_module(P + ".🖼️posters.🧪️tests.🧰️synthetic.🐍️")
S = {"language": "en", "audience": "spectator", "resolution": "480,270", "fps": 15.0, "profile": "preview"}
scene = hierarchy.ordered_chapters()[0]["id"]
work = Path(tempfile.mkdtemp(prefix="spy-", dir=Path(os.environ["SEMIO_TEACHING_OUTPUT_ROOT"]).resolve()))
snaps = []
original = b._handoff_identity
def spy(batch):
    files = b.source_files()
    snaps.append({str(p): (hashlib.sha256(p.read_bytes()).hexdigest() if p.is_file() else None) for p in files})
    return original(batch)
b._handoff_identity = spy
import json
samples = json.loads(Path("🎓️teaching/🏛️architecture/⚡️energy/🏗️authoring/🎬️clip/🪟️presentation/🧪️tests/⏱️purity/🔣️.cases.json").read_text(encoding="utf-8"))["samples"]
orders = [samples, list(reversed(samples)), [samples[i] for i in (3, 0, 5, 2, 4, 1)]] + [[t] for t in samples]
try:
    with synthetic.captured():
        for n, order in enumerate(orders):
            render.frame_batch([{"video_id": scene, "phase": "focus", "t": t, "output": work / f"{n}-{t}.png"} for t in order], S)
            print("RESULT batch", n, "ok", flush=True)
except RuntimeError as error:
    print("RESULT", error)
for i in range(1, len(snaps)):
    a, c = snaps[i - 1], snaps[i]
    print("RESULT snapshot", i, "added", sorted(set(c) - set(a))[:10], "removed", sorted(set(a) - set(c))[:10], "changed", [k for k in a if k in c and a[k] != c[k]][:10])
