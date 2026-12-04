"""🧪 Measures one local Cargo client against a controlled zero-token FIFO."""
import array
import fcntl
import json
import os
from pathlib import Path
import subprocess
import sys
import termios
import time
import tomllib

root = Path(sys.argv[1]).resolve()
toolchain_file = next(parent / "rust-toolchain.toml" for parent in Path(__file__).resolve().parents if (parent / "rust-toolchain.toml").is_file())
with toolchain_file.open("rb") as toolchain_input:
    toolchain = tomllib.load(toolchain_input)["toolchain"]["channel"]
root.mkdir()
(root / "src").mkdir()
(root / "src/lib.rs").write_text("pub fn root() {}\n")
children = [f"leaf-{index:02}" for index in range(24)]
(root / "Cargo.toml").write_text(
    '[package]\nname = "fifo-probe"\nversion = "0.1.0"\nedition = "2021"\n\n[workspace]\n\n[dependencies]\n'
    + "".join(f'{name} = {{ path = "{name}" }}\n' for name in children)
)
for name in children:
    leaf = root / name
    (leaf / "src").mkdir(parents=True)
    (leaf / "src/lib.rs").write_text("pub fn leaf() {}\n")
    (leaf / "Cargo.toml").write_text(f'[package]\nname = "{name}"\nversion = "0.1.0"\nedition = "2021"\n')

fifo = root / "jobs"
os.mkfifo(fifo, 0o600)
owner = os.open(fifo, os.O_RDWR | os.O_NONBLOCK)
observer = os.open(fifo, os.O_RDONLY | os.O_NONBLOCK)
inherited_build_settings = {
    "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER",
    "MAKEFLAGS", "CARGO_MAKEFLAGS", "MFLAGS", "CARGO_BUILD_JOBS", "NUM_JOBS",
    "SEMIO_UNIT_CACHE", "SEMIO_UNIT_CACHE_ROOT", "SEMIO_UNIT_CACHE_JOBSERVER_FDS",
}
settings = {key: value for key, value in os.environ.items() if key not in inherited_build_settings}
flags = f"-j1 --jobserver-auth=fifo:{fifo}"
settings.update({"MAKEFLAGS": flags, "CARGO_MAKEFLAGS": flags, "CARGO_BUILD_JOBS": "1", "CARGO_TARGET_DIR": str(root / "target")})
transcript = root / "rustc-flags.log"
wrapper = root / "observe-rustc.sh"
wrapper.write_text('#!/bin/sh\nprintf "%s\\n" "${CARGO_MAKEFLAGS-}" >> "$SEMIO_FIFO_PROBE_LOG"\nexec "$@"\n')
wrapper.chmod(0o700)
settings.update({"RUSTC_WRAPPER": str(wrapper), "SEMIO_FIFO_PROBE_LOG": str(transcript)})

def unread():
    count = array.array("i", [0])
    fcntl.ioctl(observer, termios.FIONREAD, count, True)
    return count[0]

try:
    before = unread()
    assert before == 0
    peak = before
    with (root / "cargo.log").open("w") as log, subprocess.Popen(
        ["repo", "tools", "exec", f"--cwd={root.anchor}", "--light", "cargo", "--", "+" + toolchain, "check", "--offline", "--manifest-path", str(root / "Cargo.toml")],
        env=settings, stdout=log, stderr=subprocess.STDOUT,
    ) as cargo:
        while cargo.poll() is None:
            peak = max(peak, unread())
            time.sleep(0.02)
        status = cargo.returncode
    observed = transcript.read_text().splitlines() if transcript.is_file() else []
    endpoints = {f"--jobserver-auth=fifo:{fifo}", f"--jobserver-fds=fifo:{fifo}"}
    exact = any(endpoints.intersection(line.split()) for line in observed)
    result = {"initialBytes": before, "peakBytes": peak, "finalBytes": unread(), "status": status, "packages": len(children) + 1, "exactEndpointObserved": exact}
    (root / "result.json").write_text(json.dumps(result) + "\n")
    print(json.dumps(result), flush=True)
    if status != 0:
        raise SystemExit(status)
    if not exact:
        raise SystemExit("Cargo did not preserve the controlled jobserver in its compiler environment")
finally:
    os.close(observer)
    os.close(owner)
    fifo.unlink()
