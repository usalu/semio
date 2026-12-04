"""🕓️ Captures actual localized timeout and cancellation at the public light-tool gate."""
import concurrent.futures
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).resolve().parent
root = next(path for path in ticket.parents if (path / "Cargo.toml").exists())
config = next(root.glob("🧰*/🛍*/🦑*/🔨*/🚀*launcher/*registry/*.json"))
messages = json.loads(config.read_text())["messages"]
kind = sys.argv[2] if len(sys.argv) > 2 else "namespace"
if kind not in {"namespace", "runtime"}:
    raise ValueError(kind)
env = dict(os.environ)
if kind == "runtime":
    env.update(SEMIO_RUNTIME_CACHE=str(ticket / "🗑️generated/absent-runtime-cache"), CARGO_NET_OFFLINE="true")
def probe(case):
    lang, interrupt = case
    start = time.monotonic()
    child = subprocess.Popen([sys.argv[1], "--repo", str(root), "--lang="+lang, "tools", "exec", "--light", "bun", "--", "--version"],
                             cwd=tempfile.gettempdir(), env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        if interrupt:
            time.sleep(1.5)
            if child.poll() is None: child.send_signal(signal.SIGINT)
        out, err = child.communicate(timeout=7)
    finally:
        if child.poll() is None: child.kill(); child.wait()
    elapsed = round(1000*(time.monotonic()-start))
    expected = messages["cancelled" if interrupt else ("workspaceObservationTimeout" if kind == "namespace" else "runtimeObservationTimeout")][lang]
    return {"language":lang,"interrupt":interrupt,"code":child.returncode,"elapsedMs":elapsed,
            "diagnostic":err.strip(),"emptyOutput":out=="","matched":child.returncode==(130 if interrupt else 75) and expected in err and not out}
with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
    rows = list(pool.map(probe,[("en",False),("de",False),("en",True),("de",True)]))
(ticket/f"🗑️generated/{kind}-outage-public.json").write_text(json.dumps(rows,ensure_ascii=False,indent=2))
for row in rows: print(row)
assert all(row["matched"] for row in rows)
