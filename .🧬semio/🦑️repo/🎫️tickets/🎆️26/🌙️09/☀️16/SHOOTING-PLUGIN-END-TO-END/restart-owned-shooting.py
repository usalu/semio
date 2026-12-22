"""🎬 Launch managed Shooting and attach both browser replays."""

import os
from pathlib import Path
import subprocess
import sys
import time


def launch() -> int:
    launcher, forms_watcher = sys.argv[1:]
    ticket = Path(__file__).parent
    output = ticket / "🗑️generated"
    main_logs = ("projection-wgpu.log", "projection-wgpu-occlusion-watch.log",
                 "certified-shooting-watch.log")
    record = output / "projection-wgpu.pid"
    if record.is_file():
        prior = int(record.read_text())
        try:
            os.kill(prior, 0)
        except ProcessLookupError:
            pass
        else:
            raise RuntimeError(f"Shooting owner {prior} is still live")
    attempt = time.time_ns()
    for name in main_logs:
        previous = output / name
        if previous.is_file():
            previous.rename(output / f"{attempt}-{name}")

    base = [launcher, "--language=en"]
    browser = base + ["tools", "exec", "--light", "bun", "--"]
    children: list[subprocess.Popen] = []
    try:
        with (output / main_logs[0]).open("wb") as log:
            owner = subprocess.Popen(
                base + ["dev", "playground", "shooting", "wgpu", "prototype"],
                stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT,
            )
        children.append(owner)
        record.write_text(f"{owner.pid}\n")
        watchers = (
            ("run-browser-when-ready.mjs", "wgpu", str(output / main_logs[0]),
             str(owner.pid), launcher),
            ("watch-certified-shooting.mjs", str(owner.pid), forms_watcher, launcher),
        )
        for name, (entry, *args) in zip(main_logs[1:], watchers):
            with (output / name).open("wb") as log:
                children.append(subprocess.Popen(
                    browser + [str(ticket / entry), *args], stdin=subprocess.DEVNULL,
                    stdout=log, stderr=subprocess.STDOUT,
                ))
        print(f"Shooting owner {owner.pid} with replay watchers "
              f"{children[1].pid} and {children[2].pid}", flush=True)
        return owner.wait()
    finally:
        for child in reversed(children):
            if child.poll() is None:
                child.terminate()
        for child in children:
            child.wait()


if __name__ == "__main__":
    sys.exit(launch())
