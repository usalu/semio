"""🔎 Print cursor, transition_elapsed and menu state of the purity-test frames (no browser). Ticket-local probe."""
import importlib, json, sys, tempfile, unittest
from pathlib import Path
sys.path.insert(0, ".")
P = "🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.🪟️presentation"
t = importlib.import_module(P + ".🧪️tests.⏱️purity.🐍️")
case = t.FramePurity("test_reordered_batch_yields_the_same_packets")
case.setUp()
scene = case.hierarchy.ordered_chapters()[0]["id"]
requests = [{"video_id": scene, "phase": "focus", "t": x, "output": Path(tempfile.gettempdir()) / f"p-{x}.png"} for x in t.CASES["samples"]]
for frame in case.packet(requests):
    print({k: frame.get(k) for k in ("transition_elapsed", "cursor", "menu_open")}, json.dumps(frame["hierarchy"].get("opened_path")))
