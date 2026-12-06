"""Profile the registered child used by ordinary native Stage lock."""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
binary = Path(sys.argv[1]).resolve(strict=True)
generated = ticket / "🗑️generated"
environment = dict(os.environ, SEMIO_REPO_PROFILE="json", SEMIO_CARGO_TIMING="1",
                   SEMIO_SOURCE_SNAPSHOT_MODE="off", SEMIO_OFFLOAD="never")
mode = sys.argv[2] if len(sys.argv)>2 else "shared"
if mode not in ("isolated","shared"):
    raise ValueError(mode)
prefix = "stage-lock-cargo-profile" if len(sys.argv)==2 else f"stage-lock-cargo-{mode}-{binary.parent.name[:12]}"
parent = root / ".cache/l"
parent.mkdir(parents=True, exist_ok=True)

with tempfile.TemporaryDirectory(prefix="sl-t-", dir=parent) as area:
    cwd = Path(area)
    (cwd / "Cargo.toml").write_text('[workspace]\n[package]\nname="stage_lock_public_probe"\nversion="0.2.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (cwd / "Cargo.lock").write_text('version = 4\n\n[[package]]\nname = "stage_lock_public_probe"\nversion = "0.1.0"\n')
    (cwd / "lib.rs").write_text("pub fn evidence() -> u32 { 173 }\n")
    argv = [binary, "--repo", root, "--lang=en", "cargo", f"--store={mode}", "--configuration=prototype", "--",
            "update", "--workspace", "--offline", "--manifest-path", "Cargo.toml"]
    started = time.monotonic()
    with (generated / "routes" / (prefix+".stderr")).open("wb") as error, \
         (generated / "routes" / (prefix+".stdout")).open("wb") as output:
        with subprocess.Popen(argv, cwd=cwd, env=environment, stderr=error, stdout=output,
                              start_new_session=os.name == "posix",
                              creationflags=subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0) as owned:
            print(json.dumps({"pid":owned.pid,"fixture":str(cwd),"selectedNestedBinary":environment.get("SEMIO_REPO_BINARY")==str(binary),
                              "explicitNestedBinary":bool(environment.get("SEMIO_REPO_BINARY"))}), flush=True)
            try:
                status = owned.wait(timeout=420)
            except (subprocess.TimeoutExpired, KeyboardInterrupt):
                owned.send_signal(signal.CTRL_BREAK_EVENT if os.name == "nt" else signal.SIGINT)
                try:
                    owned.wait(timeout=15)
                except subprocess.TimeoutExpired:
                    owned.terminate()
                    owned.wait(timeout=15)
                raise
    print(json.dumps({"wallMs":round((time.monotonic()-started)*1000,1),"status":status}),flush=True)
    assert status == 0 and 'version = "0.2.0"' in (cwd / "Cargo.lock").read_text()
