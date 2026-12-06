"""🖼️ Split standalone first paint at parent-side PTY observation boundaries."""
import argparse
import fcntl
import hashlib
import json
import os
from pathlib import Path
import pty
import select
import statistics
import struct
import subprocess
import tempfile
import termios
import time

TICKET = Path(__file__).resolve().parent
WORKSPACE = next(parent for parent in TICKET.parents if (parent / "Cargo.toml").is_file())
GENERATED = TICKET / "🗑️generated"
FIXTURES = WORKSPACE / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys"
ENTER_SCREEN = b"\x1b[?1049h"
LABELS = json.loads((FIXTURES / "🔣️.json").read_bytes())["localizedForm"]["labels"]

def binary_digest(binary):
    with binary.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def milliseconds(after, before):
    return round((after - before) / 1_000_000, 3)

def own_terminal():
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)

def exit_terminal(process, master):
    os.write(master, b"\x02d")
    deadline = time.monotonic() + 5
    while process.poll() is None and time.monotonic() < deadline:
        if select.select([master], [], [], .05)[0]:
            try:
                if not os.read(master, 16384):
                    break
            except OSError:
                break
    assert process.wait(timeout=1) == 0

def trial(binary, locale, scenario):
    label = LABELS[locale]["newTask"].encode()
    with tempfile.TemporaryDirectory(prefix="dash-phase-", dir=GENERATED) as directory:
        base = Path(directory)
        root = base / "w"
        (root / ".git").mkdir(parents=True)
        runtime = base / "r"
        runtime.mkdir()
        (root / "📋️project.json").write_bytes((FIXTURES / "🏗️workspace/📋️project.json").read_bytes())
        environment = dict(os.environ, SEMIO_DASHBOARD_RUNTIME_DIR=str(runtime), SEMIO_DASHBOARD_INSTANCE="",
                           SEMIO_DASHBOARD_CONFIG=str(root / "preferences"), SEMIO_DASHBOARD_PREFIX="",
                           TERM="xterm-256color", COLORTERM="truecolor", SEMIO_LANGUAGE=locale)
        ready = subprocess.run([binary, "daemon", "start"], cwd=root, env=environment,
                               capture_output=True, timeout=8)
        assert ready.returncode == 0, ready.stderr
        setup = None
        captured = bytearray()
        process = None
        master = slave = None
        try:
            start = time.monotonic_ns()
            master, slave = pty.openpty()
            fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 28, 220, 0, 0))
            opened = time.monotonic_ns()
            process = subprocess.Popen([binary, "--language", locale], cwd=root, env=environment,
                                       stdin=slave, stdout=slave, stderr=slave, start_new_session=True,
                                       preexec_fn=own_terminal)
            spawned = time.monotonic_ns()
            os.close(slave)
            slave = None
            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                if not select.select([master], [], [], max(0, deadline - time.monotonic()))[0]:
                    break
                captured.extend(os.read(master, 16384))
                observed = time.monotonic_ns()
                if setup is None and ENTER_SCREEN in captured:
                    setup = observed
                if label in captured:
                    assert setup is not None, captured[-2000:]
                    exit_terminal(process, master)
                    return {
                        "pty": milliseconds(opened, start),
                        "spawn": milliseconds(spawned, opened),
                        "spawnToSetup": milliseconds(setup, spawned),
                        "setupToLabel": milliseconds(observed, setup),
                        "total": milliseconds(observed, start),
                        "scenario": scenario,
                    }
            raise AssertionError((scenario, locale, captured[-2000:]))
        finally:
            if process is not None and process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait(timeout=3)
            for fd in (master, slave):
                if fd is not None:
                    os.close(fd)
            stop = subprocess.run([binary, "daemon", "stop"], cwd=root, env=environment,
                                  capture_output=True, timeout=10)
            assert stop.returncode == 0, stop.stderr
            time.sleep(.15)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binaries", type=Path, nargs="+")
    parser.add_argument("--repetitions", type=int, default=12)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    binaries = [path.resolve(strict=True) for path in args.binaries]
    digests = {str(binary): binary_digest(binary) for binary in binaries}
    rows = []
    for sample in range(args.repetitions):
        order = binaries if sample % 2 == 0 else list(reversed(binaries))
        for binary in order:
            locales = ("en", "de") if sample % 2 == 0 else ("de", "en")
            for locale in locales:
                rows.append(dict(trial(binary, locale, "warm daemon in minimal retained-free workspace"),
                                 binary=str(binary), locale=locale, sample=sample + 1,
                                 load=os.getloadavg()[0]))
    assert digests == {str(binary): binary_digest(binary) for binary in binaries}
    summary = {}
    for binary in binaries:
        for locale in ("en", "de"):
            group = [row for row in rows if row["binary"] == str(binary) and row["locale"] == locale]
            summary[f"{digests[str(binary)][:12]}-{locale}"] = {
                name: {"median": statistics.median(values), "max": max(values)}
                for name in ("pty", "spawn", "spawnToSetup", "setupToLabel", "total")
                if (values := [row[name] for row in group])
            }
    args.output.write_text(json.dumps({"subjects": digests, "samples": rows, "summary": summary}, indent=2) + "\n")
    print(json.dumps(summary))

if __name__ == "__main__":
    main()
