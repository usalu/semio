"""🕰️ Binds the acceptance runner to the exact queued browser producer."""

import argparse
from pathlib import Path
import subprocess
from time import monotonic, sleep


def find_launcher(owner, command_suffixes):
    """🔎 Finds a unique pinned Bun launcher descended from the queued owner."""
    result = subprocess.run(
        ["ps", "-axo", "pid=,ppid=,command="],
        check=True, capture_output=True, text=True,
    )
    rows = {}
    for line in result.stdout.splitlines():
        pid, parent, command = line.strip().split(maxsplit=2)
        rows[int(pid)] = (int(parent), command)
    if owner not in rows:
        raise RuntimeError(f"Queued browser producer {owner} exited before launch")
    launchers = []
    for pid, (parent, command) in rows.items():
        if "/bun " not in command or not command.endswith(command_suffixes):
            continue
        while parent > 1 and parent != owner:
            parent = rows.get(parent, (0, ""))[0]
        if parent == owner:
            launchers.append(pid)
    if len(launchers) > 1:
        raise RuntimeError(f"Queued browser producer {owner} launched multiple matches")
    return next(iter(launchers), None)


def main():
    """🧪 Starts the existing Chromium acceptance under the live parent."""
    parser = argparse.ArgumentParser()
    parser.add_argument("owner", type=int)
    parser.add_argument("log", type=Path)
    parser.add_argument("source", type=Path)
    parser.add_argument("cut")
    parser.add_argument("emitter")
    args = parser.parse_args()
    script = Path.cwd() / "📜️script.ts"
    suffixes = tuple(
        f"{script} dev playground bim react prototype "
        f"--published-emitter{separator}{args.emitter} --source-cut={args.cut}"
        for separator in (" ", "=")
    )
    deadline = monotonic() + 2 * 60 * 60
    while monotonic() < deadline:
        launcher = find_launcher(args.owner, suffixes)
        if launcher is not None:
            print(f"Binding Chromium acceptance to launcher {launcher}", flush=True)
            watcher = Path(__file__).with_name("bim-current-invocation-watch.mjs")
            return subprocess.run([
                "repo", "tools", "exec", "--light", "bun", "--", str(watcher),
                str(args.log), str(launcher), str(args.source), args.cut,
            ]).returncode
        sleep(5)
    raise TimeoutError(f"Queued browser producer {args.owner} did not launch")


if __name__ == "__main__":
    raise SystemExit(main())
