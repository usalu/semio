"""🔄️ Hand an obsolete release run off after its emitter checkpoint settles."""

import argparse
import json
import os
import re
from pathlib import Path
import signal
import subprocess
import time


def process(pid):
    """🔎️ Read the current identity and parent of one release process."""
    result = subprocess.run(
        ["ps", "-p", str(pid), "-o", "ppid=", "-o", "command="],
        check=False, capture_output=True, text=True,
    )
    if result.returncode == 1 and not result.stdout.strip():
        return None
    result.check_returncode()
    ppid, command = result.stdout.strip().split(maxsplit=1)
    return int(ppid), command


def checkpoint(log, attempt):
    """📦️ Accept only the published emitter event from the requested attempt."""
    with log.open(encoding="utf-8", errors="replace") as stream:
        for line in stream:
            if not line.startswith('{"version":') or '"descriptor-emitter-prerequisite"' not in line:
                continue
            try:
                event = json.loads(line)
            except json.JSONDecodeError:
                continue
            if (event.get("kind"), event.get("attempt"), event.get("mode"), event.get("stage")) == (
                "descriptor-emitter-prerequisite", attempt, "release", "complete"
            ):
                return True
    return False


def components_still_waiting(log):
    """🔒️ Refuse a mode change once a compiler or staging unit has started."""
    with log.open("rb") as stream:
        stream.seek(max(0, log.stat().st_size - 65536))
        rows = stream.read().decode("utf-8", errors="replace").splitlines()
    for at in range(len(rows) - 1, -1, -1):
        row = rows[at]
        if not row.startswith("[native-build]") or "unit(s) processed" not in row:
            continue
        return bool(re.match(
            r"^\[native-build\] 0 unit\(s\) processed, 0 reused, 0 running · 0/\d+ component\(s\) staged · 0 stage\(s\) running",
            row,
        )) and not any(
            "admitted cargo-growth" in later or '"reason":"compiler-artifact"' in later
            for later in rows[at + 1:]
        )
    return False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("old_log", type=Path)
    parser.add_argument("new_log", type=Path)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("--attempt", required=True)
    parser.add_argument("--producer", type=int, required=True)
    parser.add_argument("--controller", type=int, required=True)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--require-idle-components", action="store_true")
    parser.add_argument("--native-pages", action="store_true", help="Build a held Pages candidate for independent smoke verification")
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    workspace = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
    old_log = args.old_log.resolve(strict=True)
    new_log = args.new_log.resolve()
    checkout = args.checkout.resolve(strict=True)
    if new_log.exists() or new_log.parent != old_log.parent:
        raise SystemExit("A fresh descriptor log is required beside the previous log.")
    controller = process(args.controller)
    producer = process(args.producer)
    if controller is not None and not (
        "watch-release-descriptors.py" in controller[1] and old_log.name in controller[1]
    ):
        raise SystemExit("The previous controller identity changed.")
    if producer is not None and not (
        producer[0] == args.controller
        and producer[1].endswith(" ./📜️script.ts dev browser-describe stdio-mesh stdio")
    ):
        raise SystemExit("The previous producer identity changed.")
    if args.check:
        print(json.dumps({"emitterPublished": checkpoint(old_log, args.attempt), "producerLive": producer is not None}))
        return

    deadline = time.monotonic() + 1800
    print("Waiting for the previous release emitter receipt.", flush=True)
    while producer is not None and process(args.producer) == producer and not checkpoint(old_log, args.attempt):
        if time.monotonic() >= deadline:
            raise SystemExit("The previous emitter checkpoint is still pending.")
        time.sleep(5)
    if producer is not None and process(args.producer) == producer:
        if args.require_idle_components and not components_still_waiting(old_log):
            raise SystemExit("The previous producer advanced beyond the component reservation wait.")
        print("The prior emitter checkpoint is published. Cancelling its obsolete descriptor cut.", flush=True)
        try:
            os.kill(args.producer, signal.SIGINT)
        except ProcessLookupError:
            pass
    deadline = time.monotonic() + 90
    while controller is not None and process(args.controller) == controller:
        if time.monotonic() >= deadline:
            raise SystemExit("The previous release controller did not retire after cancellation.")
        time.sleep(2)

    if args.native_pages:
        with new_log.open("x", encoding="utf-8") as output:
            print(f"Building the held native Pages candidate into {new_log}", flush=True)
            result = subprocess.run(
                ["repo", "./📜️script.ts", "dev", "browser-site", "stdio-gltf", "release", "--pages-release"],
                cwd=workspace, stdout=output, stderr=subprocess.STDOUT, check=False,
            ).returncode
        if result:
            return result
        return subprocess.run([
            "repo", "tools", "exec", "--light", "python3", "--",
            ticket / "watch-release-descriptors.py", new_log, "--native-site", "--checkout", checkout,
        ], cwd=workspace, check=False).returncode
    os.chdir(workspace)
    os.execvp("repo", [
        "repo", "tools", "exec", "--light", "python3", "--",
        str(ticket / "watch-release-descriptors.py"), str(new_log), "--describe", "--checkout", str(checkout),
    ])


if __name__ == "__main__":
    raise SystemExit(main())
