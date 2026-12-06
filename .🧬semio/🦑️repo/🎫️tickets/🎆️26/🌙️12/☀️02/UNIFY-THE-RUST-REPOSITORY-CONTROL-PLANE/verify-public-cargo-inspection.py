"""🛰️ Verify the public, registered isolated Cargo metadata admission."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import threading
import time

ticket = Path(__file__).parent
root = next(p for p in ticket.parents if (p / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
repo = Path(sys.argv[1]).resolve(strict=True)
timeout = int(sys.argv[2]) if len(sys.argv) > 2 else 180
env = dict(os.environ, SEMIO_REPO_PROFILE="1", SEMIO_OFFLOAD="never", SEMIO_SOURCE_SNAPSHOT_MODE="off")
manifest = b'[workspace]\n[package]\nname="metadata_public_probe"\nversion="0.2.0"\nedition="2021"\n[lib]\npath="lib.rs"\n'
lock = b'version = 4\n\n[[package]]\nname = "metadata_public_probe"\nversion = "0.1.0"\n'
with tempfile.TemporaryDirectory(prefix="ci-", dir=generated) as scratch:
    directory = Path(scratch)
    entry, library, cargo_lock = (directory / name for name in ("Cargo.toml", "lib.rs", "Cargo.lock"))
    entry.write_bytes(manifest)
    library.write_text("pub fn evidence() {}\n")
    cargo_lock.write_bytes(lock)
    arguments = [repo, "--repo", root, "--lang=en", "cargo", "--store=isolated", "--configuration=prototype",
                 "--", "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1",
                 "--manifest-path", entry.relative_to(root).as_posix()]
    start = time.monotonic()
    peak = 0
    stop = threading.Event()

    def observe(pid):
        global peak
        while not stop.is_set():
            process = subprocess.run(["ps", "-axo", "pid=,ppid=,rss="], capture_output=True, text=True)
            if process.returncode == 0:
                rows = [tuple(map(int, line.split())) for line in process.stdout.splitlines() if len(line.split()) == 3]
                tree = {pid}
                while True:
                    grown = tree | {child for child, parent, _ in rows if parent in tree}
                    if grown == tree:
                        break
                    tree = grown
                peak = max(peak, sum(rss for child, _, rss in rows if child in tree))
            stop.wait(0.10)

    with subprocess.Popen(arguments, cwd=root, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          start_new_session=os.name == "posix",
                          creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0) as child:
        monitor = threading.Thread(target=observe, args=(child.pid,)) if os.name == "posix" else None
        if monitor is not None:
            monitor.start()
        try:
            stdout, stderr = child.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            child.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
            try:
                stdout, stderr = child.communicate(timeout=20)
            except subprocess.TimeoutExpired:
                child.terminate()
                stdout, stderr = child.communicate(timeout=15)
        finally:
            stop.set()
            if monitor is not None:
                monitor.join()
    assert entry.read_bytes() == manifest and cargo_lock.read_bytes() == lock
    print(json.dumps({"pid":child.pid,"status":child.returncode,
                      "elapsedMilliseconds":round((time.monotonic()-start)*1000),
                      "peakProcessTreeKiB":peak if monitor is not None else None,
                      "stdout":stdout.decode(errors="replace"),"stderr":stderr.decode(errors="replace")}),flush=True)
    assert child.returncode == 0
    data = json.loads(stdout)
    assert data["resolve"] is None and data["version"] == 1
    assert data["packages"][0]["version"] == "0.2.0"
    assert Path(data["packages"][0]["manifest_path"]) == entry
    assert not Path(data["target_directory"]).exists()
    assert b"\tcargo.metadata.disk\t" in stderr and b"\tcargo.metadata.inspection\t" in stderr
    assert b"\tcargo.compiler.image-open\t" not in stderr
