import importlib.util
import json
import os
import subprocess
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("promote", HERE / "promote-verified-norm-preview.py")
promote = importlib.util.module_from_spec(spec)
spec.loader.exec_module(promote)
with urllib.request.urlopen(promote.ORIGIN, timeout=240) as response:
    response.read()
env = dict(os.environ, NORM_PLAY_REPLAY_PROFILE="prototype", PLAYWRIGHT_BASE_URL=promote.ORIGIN, PLAY_COMPONENT_RUN_NAME="norm-live-cohort-record")
result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "verify-play-components.mjs"), "delivery"],
                        cwd=promote.ROOT, env=env, capture_output=True, text=True, timeout=400, check=True)
rows = promote.deliveries(result.stdout)
assert len(rows) == 5 and all(len(r["served"]) == 9 for r in rows)
record = dict(source="", profile="prototype", digest="live-tree", deliveries=rows, cohort="full", interactive_service=True, pid=int(os.environ["PREVIEW_PID"]))
promote.verify_published(record)
promote.GENERATED.mkdir(exist_ok=True)
promote.ACTIVE.write_text(json.dumps(record) + "\n")
print("recorded", record["pid"], sum(len(r["served"]) for r in rows), "served hashes equal the published prototype store")
