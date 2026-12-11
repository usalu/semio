"""📦 Opens the actual WGPU archive journey after a fresh renderer publication."""
import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time

WORKER = "0f3f9f46c5335d3a6e12288de3c5c34cfa638ca660c3dc1433253fa46110125b"
PREVIOUS_RENDERER = "b6eaaf05cf0cd12c20597e09a246a84d3e62be6223c21d29517c2a373f35277f"
GLUE = "semio-renderer-wgpu-component.js"
WASM = "semio-renderer-wgpu-component_bg.wasm"
BUILD = "repo run @semio-tech/framework-renderer-wgpu:wasm:prototype --output=stream"


def fresh_renderer(start, finish, created, previous, current):
    return len(created) == 3 and all(start <= stamp <= finish for stamp in created) and current != previous


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def interrupt(signum, _frame):
    raise KeyboardInterrupt(signum)


def main(run_id, mode="planned"):
    assert re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", run_id)
    ticket = Path(__file__).resolve().parent
    workspace = ticket.parents[6]
    generated = ticket / "🗑️generated"
    receipt_path = workspace / ".cache/f/runs" / run_id / "run.json"
    assert mode in ("planned", "direct")
    producer_log = generated / ("layout-wgpu-direct-renderer.log" if mode == "direct" else "layout-wgpu-current-renderer.log")
    script = (ticket / "build-wgpu-renderer.ts").relative_to(workspace).as_posix()
    expected_command = f"repo capacity run --memory=2304 --cpu=1 -- repo {script}" if mode == "direct" else BUILD
    assert f"Run {run_id}:" in producer_log.read_text(encoding="utf-8")
    deadline = time.monotonic() + 6 * 60 * 60
    while True:
        receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
        assert receipt["id"] == run_id and receipt["command"].replace(chr(92), "/") == expected_command
        if receipt["state"] == "finished":
            assert receipt["exitCode"] == 0, "WGPU renderer build failed"
            assert "[renderer-wasm] Published " in producer_log.read_text(encoding="utf-8"), "Missing completed renderer publication line"
            break
        assert receipt["state"] == "running" and time.monotonic() < deadline, "WGPU renderer did not finish in time"
        time.sleep(5)

    product = workspace / ".cache/b/p/m/renderer/513017abe154c7333be5/prototype/wasm"
    descriptor = product / ".semio-artifact.json"
    manifest = json.loads(descriptor.read_text(encoding="utf-8"))
    assert manifest["version"] == 1 and manifest["owner"] == "wgpu-renderer:prototype"
    assert sorted(manifest["files"]) == sorted([GLUE, WASM])
    glue = product / GLUE
    renderer = product / WASM
    renderer_hash = digest(renderer)
    glue_hash = digest(glue)
    created = [path.stat().st_mtime_ns / 1_000_000 for path in (descriptor, glue, renderer)]
    assert fresh_renderer(receipt["startedAtMs"], receipt["finishedAtMs"], created, PREVIOUS_RENDERER, renderer_hash), "Expected new WGPU Wasm and glue from the exact renderer run"
    print(json.dumps({"renderer": renderer_hash, "glue": glue_hash, "build": run_id}), flush=True)

    repo = os.environ.get("SEMIO_LAYOUT_REPO", "repo")
    browser = [
        repo, "capacity", "run", "--memory=3328", "--cpu=2", "--",
        repo, "tools", "exec", "--light", "python", "--",
        str(ticket / "wgpu-published-browser.py"), "wgpu-layout-archive-current", WORKER, renderer_hash,
        str(generated / "layout-wgpu-full-module-proof.json"),
    ]
    env = dict(os.environ, SEMIO_WGPU_SMOKE="demo-archive", S_OS_PORT="6196",
               VITE_SEMIO_RUNTIME_DIAGNOSTICS="0", SEMIO_WGPU_RENDERER_GLUE_SHA=glue_hash,
               SEMIO_WGPU_BROWSER_BUNDLE_PROOF=str(generated / "layout-wgpu-stamped-bundles.json"))
    with subprocess.Popen(browser, cwd=workspace, env=env) as child:
        try:
            return child.wait()
        finally:
            if child.poll() is None:
                child.terminate()
                try:
                    child.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    child.kill()


if __name__ == "__main__":
    signal.signal(signal.SIGTERM, interrupt)
    signal.signal(signal.SIGINT, interrupt)
    try:
        sys.exit(main(*sys.argv[1:]))
    except KeyboardInterrupt as exc:
        sys.exit(128 + exc.args[0])
