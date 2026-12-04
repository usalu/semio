from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import sys
import time

generated = Path(__file__).parent / "🗑️generated"
seed, worker = map(Path, sys.argv[1:3])
mode = sys.argv[3] if len(sys.argv) > 3 else "1"
prefix = "fleet-key-adaptive-live" if mode == "adaptive" else "fleet-key-opt-live"
samples = []
for native in (False, True, True, False, False, True):
    environment = dict(os.environ, SEMIO_REPO_PROFILE="1")
    environment.pop("SEMIO_FLEET_NATIVE_READER", None)
    environment.pop("SEMIO_FLEET_NATIVE_KEYS", None)
    if native:
        environment.update(SEMIO_FLEET_NATIVE_READER=str(worker), SEMIO_FLEET_NATIVE_KEYS=mode)
    start = time.monotonic()
    process = subprocess.run([seed, "--lang=en", "fleet", "status", "--section=fleet", "--json"], env=environment, capture_output=True, timeout=14)
    ordinal = len(samples)
    (generated / f"{prefix}-{ordinal}.stderr").write_bytes(process.stderr)
    (generated / f"{prefix}-{ordinal}.json").write_bytes(process.stdout)
    sample = {
        "native": native,
        "exit": process.returncode,
        "ms": round((time.monotonic() - start) * 1000),
        "accepted": b"tool.fleet.fleet.native-keys.accepted" in process.stderr,
        "dispatch": b"tool.fleet.fleet.key-dispatch" in process.stderr,
    }
    try:
        keys = json.loads(process.stdout)["sections"]["fleet"]["keys"]
        stable = json.dumps(keys, separators=(",", ":"), sort_keys=True).encode()
        sample |= {"digest": sha256(stable).hexdigest(), "origins": keys["origins"], "units": keys["units"], "diffs": len(keys["diffs"])}
    except (ValueError, KeyError, TypeError):
        pass
    samples.append(sample)
    print(json.dumps(sample), flush=True)
(generated / f"{prefix}-paired.json").write_text(json.dumps(samples, indent=2))
