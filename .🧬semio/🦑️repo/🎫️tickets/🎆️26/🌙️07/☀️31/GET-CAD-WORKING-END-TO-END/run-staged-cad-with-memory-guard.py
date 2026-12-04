"""🖥️ Run the staged CAD browser sequence against observed host and child memory."""

import hashlib
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import time

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
digest = "2216a48900a28e6dbbd515340bc2d52f09aec0db7370d241a6900997363c594a"
memory_limit = 3584
initial_headroom = 5200
stop_headroom = 2650


def capacity():
    result = subprocess.run(["repo", "capacity", "status", "--json", "--lang=en"], check=True, capture_output=True, text=True)
    return json.loads(result.stdout)


def descendants_rss(root_pid):
    rows = subprocess.run(["ps", "-axo", "pid=,ppid=,rss="], check=True, capture_output=True, text=True).stdout.splitlines()
    tree = {root_pid}
    samples = [tuple(map(int, row.split())) for row in rows if len(row.split()) == 3]
    while True:
        additional = {pid for pid, parent, _ in samples if parent in tree}
        if additional <= tree:
            return sum(rss for pid, _, rss in samples if pid in tree) / 1024
        tree |= additional


def stop_group(process):
    if process.poll() is None:
        os.killpg(process.pid, signal.SIGTERM)
        try:
            process.wait(timeout=10)
        except subprocess.TimeoutExpired:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()


def main():
    source = generated / "native-wasm" / "semio_hub_cad_component.wasm"
    with source.open("rb") as stream:
        assert hashlib.file_digest(stream, "sha256").hexdigest() == digest
    receipt = root / ".cache/b/p/m/browser/prototype/modules/📐️cad/🧾️receipt.json"
    assert json.loads(receipt.read_text())["wasmSha256"] == digest
    probe = capacity()
    host = probe["host"]
    assert host["pressure"] == "normal" and host["availableMegabytes"] >= initial_headroom and host["swapOutMegabytesPerSecond"] <= 4, host
    environment = {
        **os.environ,
        "CAD_ARCHIVE_PROBE": "1",
        "CAD_ARCHIVE_DIAGNOSTICS": "1",
        "CAD_FOLLOWUP_VERIFY_SERVED": "1",
        "CAD_STAGE_CHILD_HISTORY_FIRST": "1",
        "CAD_JOURNEY_CASES": "cad-journey cad-journey-editing cad-journey-history cad-journey-viewer cad-journey-io cad-journey-context",
        "CAD_JOURNEY_OUTPUT": str(generated / f"all-journeys-{digest[:12]}-live-child-projection-retry"),
        "LANGS": "en de",
    }
    with (generated / "hub-cad-live-child-projection-browser-native-retry.log").open("x") as log:
        for _ in range(10):
            try:
                with socket.create_connection(("127.0.0.1", 6020), timeout=0.25):
                    time.sleep(0.5)
            except OSError:
                break
        else:
            raise RuntimeError("The previous server still owns port 6020")
        print(f"Native browser fallback after {host['availableMegabytes']} MiB available and normal host pressure", file=log, flush=True)
        process = subprocess.Popen(
            ["sh", str(ticket / "stage-all.sh"), "--granted", "--already-staged"],
            cwd=root, env=environment, stdout=log, stderr=subprocess.STDOUT, start_new_session=True,
        )
        peak = 0.0
        consecutive = 0
        try:
            while process.poll() is None:
                time.sleep(1.5)
                host = capacity()["host"]
                resident = descendants_rss(process.pid)
                peak = max(peak, resident)
                pressure = host["availableMegabytes"] < stop_headroom or host["pressure"] != "normal" and host["availableMegabytes"] < 3400
                consecutive = consecutive + 1 if pressure or resident > memory_limit else 0
                if consecutive >= 3:
                    print(f"Browser memory guard stopped its own process group at {resident:.0f} MiB RSS, {host['availableMegabytes']} MiB available", file=log, flush=True)
                    stop_group(process)
                    return 75
            return process.returncode
        finally:
            stop_group(process)
            print(f"Browser process-tree peak {peak:.0f} MiB RSS", file=log, flush=True)
            print(f"Current CAD History browser verification exit {process.returncode}", file=log, flush=True)


if __name__ == "__main__":
    raise SystemExit(main())
