import importlib.util
import json
import os
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("promote", HERE / "promote-verified-norm-preview.py")
promote = importlib.util.module_from_spec(spec)
spec.loader.exec_module(promote)

pid = int(os.environ["PREVIEW_PID"])
env = dict(os.environ, NORM_PLAY_REPLAY_PROFILE="prototype", PLAYWRIGHT_BASE_URL=promote.ORIGIN, PLAY_COMPONENT_RUN_NAME="norm-live-record")
result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "verify-play-components.mjs"), "delivery"],
                        cwd=promote.ROOT, env=env, capture_output=True, text=True, timeout=300, check=True)
rows = promote.deliveries(result.stdout)
record = dict(source=str(promote.ROOT / ".cache/s/7474e93ae456"), profile="prototype", digest="7474e93ae456af679b6c5602d1c0d50ce22808b3c2e2d1ecc5133840b46da215",
              deliveries=rows, cohort="full", pid=pid, interactive_service=True)
assert len(rows) == 5 and all(len(r["served"]) == 9 for r in rows)
promote.verify_published(record)
promote.GENERATED.mkdir(exist_ok=True)
promote.ACTIVE.write_text(json.dumps(record) + "\n")
print("recorded", pid, sum(len(r["served"]) for r in rows), "hashes verified against the published store")
