#!/usr/bin/env python3
"""🎥️ Run the recovered requester and the focused React journey under one capacity grant."""
from pathlib import Path
import os
import re
import subprocess
import sys
import time
from urllib.error import URLError
from urllib.request import urlopen

sys.dont_write_bytecode = True
from diagnostic_providers import stage_providers

ticket = Path(__file__).resolve().parent
workspace = Path.cwd()
session = ticket / "🗑️generated/dec03-wire"
runtime = session / "runtime"
label, = sys.argv[1:]
if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,31}", label):
    raise ValueError("Expected a unique lowercase diagnostic label")
editor = "http://127.0.0.1:6032/?plugin=generation3d"
probe = {
    "SEMIO_PROBE_URL": editor,
    "SEMIO_PROBE_OUT": f"diagnostic-wire-{label}",
    "SEMIO_PROBE_ONLY": "4",
    "SEMIO_PROBE_EXTENSION_TRACE": "1",
    "SEMIO_PROBE_EXT_DUMP": "1",
    "SEMIO_PROBE_WORKER_TRACE": "1",
    "SEMIO_PROBE_REQUESTER_CORE_SHA256": "b90b3bcd5215216a185b154d4ac2fd905a8d1bee3d1fbf98cde161c7b7c9bd3f",
    "SEMIO_PROBE_BASELINE_FIRST": "1",
    "SEMIO_PROBE_MOUNT_MS": "240000",
    "SEMIO_PROBE_BASELINE_MS": "1200000",
    "SEMIO_PROBE_MAX_MS": "2200000",
    "SEMIO_PROBE_SINGLE_COMPILER": "1",
}
run = ["repo", "tools", "exec", "--light", "bun", "--"]
host = dict(os.environ, S_OS_PORT="6032", S_DATA_DIR=str(session / f"data-{label}"), SEMIO_PROBE_RUNTIME_DIR=str(runtime))
if os.environ.get("SEMIO_PROBE_CAPTURE_TICK_ONLY") == "1":
    pinned = stage_providers(workspace, ticket, session / f"providers-{label}")
    host.update(SEMIO_PROBE_BREP_MODULE_DIR=str(pinned["brep"]), SEMIO_PROBE_MATH_MODULE_DIR=str(pinned["math"]))
with (session / f"host-{label}.log").open("x") as log:
    server = subprocess.Popen(run + [str(ticket / "serve-generation3d-native.ts")], cwd=workspace, env=host, stdout=log, stderr=subprocess.STDOUT)
    try:
        until = time.monotonic() + 120
        ready = "generation3d React dev host ready"
        while time.monotonic() < until:
            if server.poll() is not None:
                raise RuntimeError(f"React host exited with {server.returncode}, see {log.name}")
            if ready in Path(log.name).read_text(errors="replace"):
                try:
                    with urlopen(editor, timeout=5) as response:
                        if response.status == 200:
                            break
                except (URLError, TimeoutError):
                    pass
            time.sleep(1)
        else:
            raise TimeoutError(f"React host did not become ready, see {log.name}")
        status = subprocess.run(run + ["./react-journey-probe.mjs"], cwd=ticket, env=os.environ | probe).returncode
    finally:
        if server.poll() is None:
            server.terminate()
            try:
                server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                server.kill()
                server.wait()
raise SystemExit(status)
