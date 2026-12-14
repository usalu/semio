import hashlib
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import time
from urllib.parse import urlsplit


STEPS = ("source-en", "source-de", "source-apply-en", "source-apply-de")
TOOLS = ("repo", "tools", "exec", "--light")
HASH = r"[0-9a-f]{64}"
PIN_PAIR = re.compile(HASH + "," + HASH)


def sha(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def extent(path):
    if len(str(path.absolute()).encode("utf-16-le")) // 2 > 256:
        raise ValueError(f"Path exceeds the workspace budget: {path}")


def materialization(generated, editor):
    output = generated / editor
    receipt = output / "materialization.json"
    delivery = output / "delivery.json"
    row = json.loads(receipt.read_text(encoding="utf-8"))
    if (row["version"], row["kind"]) != (1, "isolated-pdf-editor-materialization"):
        raise ValueError("The materialization is not a staged PDF diagnostic")
    build = Path(row["buildReceipt"]).resolve()
    if not build.is_relative_to(generated) or sha(build) != row["buildReceiptSha256"]:
        raise ValueError("Staged build receipt identity changed")
    if Path(row["deliveryProof"]).resolve() != delivery or sha(delivery) != row["deliveryProofSha256"]:
        raise ValueError("Browser delivery receipt identity changed")
    build_proof = json.loads(build.read_text(encoding="utf-8"))
    evidence = json.loads(delivery.read_text(encoding="utf-8"))
    component = build.parent / "component.wasm"
    expected = row["capturedComponentSha256"]
    if (build_proof["artifact"]["sha256"] != expected or evidence["component"]["sha256"] != expected
        or sha(component) != expected or sha(output / "editor.wasm") != row["strippedComponentSha256"]):
        raise ValueError("Materialized editor bytes do not match the capture")
    return output, delivery


def loopback(value):
    url = urlsplit(value)
    if (url.scheme, url.hostname, url.path) != ("http", "127.0.0.1", "/"):
        raise ValueError("Expected the fresh local diagnostic listener")
    if url.port is None or url.port in (58313, 59098, 62285) or url.netloc != f"127.0.0.1:{url.port}" or url.query or url.fragment:
        raise ValueError("Refusing to reuse a named or existing preview")
    return value


def wait_ready(host, ready):
    deadline = time.monotonic() + 180
    while time.monotonic() < deadline:
        status = host.poll()
        if status is not None:
            raise RuntimeError(f"Diagnostic host exited before ready: {status}")
        if ready.is_file():
            value = ready.read_text(encoding="utf-8").strip()
            if value:
                return loopback(value)
        time.sleep(0.25)
    raise TimeoutError("Diagnostic listener did not report readiness")


def pin(harness, name, environment):
    result = subprocess.run([*TOOLS, "node", "--", str(harness / name)], env=environment,
                            stdout=subprocess.PIPE, text=True, timeout=90, check=True)
    found = [line.strip() for line in result.stdout.splitlines() if PIN_PAIR.fullmatch(line.strip())]
    if len(found) != 1:
        raise ValueError(f"Unique module digest pair missing from {name}")
    return found[0]


def stop(host):
    if host.poll() is not None:
        return
    try:
        if os.name == "nt":
            host.send_signal(signal.CTRL_BREAK_EVENT)
        else:
            os.killpg(host.pid, signal.SIGTERM)
        host.wait(timeout=10)
    except subprocess.TimeoutExpired:
        if os.name == "nt":
            host.kill()
        else:
            os.killpg(host.pid, signal.SIGKILL)
        host.wait(timeout=10)
    except ProcessLookupError:
        host.poll()


def run(ticket, overlay, editor, name):
    if any(not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,20}", part) for part in (overlay, editor, name)):
        raise ValueError("Overlay, editor and run names must be short directory components")
    generated = (ticket / "🗑️generated").resolve()
    wrapper = generated / overlay / "serve.ts"
    harness = generated / "source-acceptance"
    exact_editor, delivery = materialization(generated, editor)
    ready = generated / (name + "-ready")
    cache = generated / (name + "-cache")
    results = generated / name
    data = (Path.cwd() / ".cache/b/p/m").resolve() / ("pdf-" + name)
    for path in (ready, cache, results, data):
        extent(path)
        if path.exists() or path.is_symlink():
            raise ValueError(f"Fresh destination already exists: {path}")
    if not wrapper.is_file():
        raise ValueError(f"Verified renderer wrapper missing: {wrapper}")
    environment = {**os.environ, "PDF_ISOLATED_EDITOR": "1", "PDF_DIAGNOSTIC_RENDERER": "1",
                   "PDF_EDITOR_DIAGNOSTIC_DIR": editor, "S_OS_PORT": "0", "S_DATA_DIR": str(data),
                   "SEMIO_VITE_CACHE_DIRECTORY": str(cache), "PDF_HOST_READY": str(ready)}
    environment.pop("PDF_CONNECTED_HUB_URL", None)
    flags = {"creationflags": subprocess.CREATE_NEW_PROCESS_GROUP} if os.name == "nt" else {"start_new_session": True}
    host = subprocess.Popen([*TOOLS, "bun", "--", str(wrapper)], env=environment, **flags)
    original_term = signal.signal(signal.SIGTERM, lambda *_: signal.raise_signal(signal.SIGINT))
    try:
        address = wait_ready(host, ready)
        environment.update(PDF_PANE_URL=address, PDF_ACCEPTANCE_ROUTE="diagnostic",
                           PDF_DIAGNOSTIC_EDITOR_DIR=str(exact_editor), PDF_DIAGNOSTIC_PROOF=str(delivery),
                           PDF_JOURNEY_OUT=name)
        environment["PDF_OBSERVER_MODULE_SHA256"] = pin(harness, "pin-refresh.mjs", environment)
        environment["PDF_LANE_OBSERVER_SHA256"] = pin(harness, "pin-lane.mjs", environment)
        command = ["repo", "capacity", "run", "--memory=1280", "--jobs=1", "--",
                   *TOOLS, "bun", "--", "--preload", str(generated / "pdf-preview-preload-1707.ts"),
                   str(harness / "journey.ts"), *STEPS]
        subprocess.run(command, env=environment, check=True)
    finally:
        signal.signal(signal.SIGTERM, original_term)
        stop(host)


def wait_capture(run_id):
    if not re.fullmatch(r"[0-9]{8}T[0-9]{9}Z-[0-9]+-[a-z0-9]+", run_id):
        raise ValueError("Expected the exact repo capture run id")
    record = Path(".cache/f/runs") / run_id / "run.json"
    print(f"Waiting for the managed PDF component capture {run_id}", flush=True)
    unreadable = 0
    while True:
        try:
            row = json.loads(record.read_text(encoding="utf-8"))
        except (FileNotFoundError, json.JSONDecodeError):
            unreadable += 1
            if unreadable == 4:
                raise
            time.sleep(2)
            continue
        unreadable = 0
        if row["id"] != run_id:
            raise ValueError("Capture run identity changed")
        if row.get("exitCode") == 0 and row["state"] == "finished":
            return
        if row["state"] != "running":
            raise ValueError(f"Capture ended with {row['state']} / {row.get('exitCode')}")
        time.sleep(8)


if __name__ == "__main__":
    if len(sys.argv) not in (5, 6):
        raise SystemExit("usage: run-pdf-diagnostic-acceptance.py <ticket> <fresh-renderer-overlay> <materialized-editor> <fresh-run> [capture-run-id]")
    if len(sys.argv) == 6:
        wait_capture(sys.argv[5])
    run(Path(sys.argv[1]), *sys.argv[2:5])
