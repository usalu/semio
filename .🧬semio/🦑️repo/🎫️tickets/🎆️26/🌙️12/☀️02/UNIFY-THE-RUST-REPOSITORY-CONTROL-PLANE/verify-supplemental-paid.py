"""🌱 Compare the amount the supplemental caller receives with its committed ledger charge."""
import hashlib
import json
import os
from pathlib import Path
import queue
import subprocess
import sys
import tempfile
import threading

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
root = next(p for p in ticket.parents if (p / "Cargo.toml").exists())
actor = Path(sys.argv[1]).resolve()
with tempfile.TemporaryDirectory(dir=generated) as directory:
    ledger = Path(directory) / "gate"
    subprocess.run([generated / "capacity-lock-actor", "--init", ledger], check=True)
    env = {k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in {"SEMIO_SCHEDULED_JOB","SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY"}}
    env.update(SEMIO_HOST_CAPACITY_DIRECTORY=str(ledger), SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES="4096", SEMIO_HOST_CAPACITY_CORES="1", SEMIO_LANGUAGE="de")
    request = "supplemental-paid"
    session = "0123456789ab.codex"
    child = subprocess.Popen([actor,"--hold-capacity-growth-v1",request,"65536","64",session,"4"], cwd=root,env=env,
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    messages = queue.Queue()
    threading.Thread(target=lambda: messages.put(child.stdout.readline()), daemon=True).start()
    try:
        first = messages.get(timeout=18)
        assert first, (child.poll(),child.stderr.read())
        receipt = json.loads(first)
        grant = json.loads((ledger / "grants" / (request + ".json")).read_bytes())
        assert 64 <= receipt["megabytes"] == grant["reservedMegabytes"] < 65536, (receipt,grant)
        assert grant["plan"]["fixedMegabytes"] == 65536 and grant["label"] == "unit-growth"
        assert grant["session"] == session
        child.stdin.close()
        assert child.wait(timeout=5) == 0
        assert not list((ledger/"grants").glob("*.json"))
        sha = hashlib.file_digest(actor.open("rb"), "sha256").hexdigest()
        (generated/"routes"/("supplemental-paid-"+sha[:12]+".json")).write_text(json.dumps(dict(actor=sha,receipt=receipt,grant=grant),indent=2))
        print(sha, receipt)
    finally:
        if not child.stdin.closed:
            child.stdin.close()
        try:
            child.wait(timeout=5)
        except subprocess.TimeoutExpired:
            child.kill()
            child.wait()
