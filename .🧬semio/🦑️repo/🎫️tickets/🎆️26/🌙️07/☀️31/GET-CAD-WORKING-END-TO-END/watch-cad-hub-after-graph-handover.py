"""🛰️ Retry only a terminal pre-test Hub graph refusal on the verified successor."""

import argparse
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import time

TICKET = Path(__file__).resolve().parent
RUNNER = runpy.run_path(str(TICKET / "watch-cad-managed-after-warm.py"))
ROOT = RUNNER["ROOT"]
OUTPUT = RUNNER["OUTPUT"]
PHASE, COMMAND = RUNNER["PHASES"][0]
ARCHIVED_COMMAND = tuple(json.loads((TICKET/"hub-archived-command.json").read_text(encoding="utf-8")))
PREVIOUS = "cad-managed-after-warm-gated-2"
NEXT = "cad-managed-after-graph-handover"
FALLBACKS = (NEXT, NEXT + "-rendered", NEXT + "-restored")
PHASE_START = "Starting " + PHASE + ": "
GRAPH_FAILURE = re.compile(r"^(?:(?:Internal error|Error):[ \t]*)?(?:Host graph service unavailable \((?:lost|silent|timeout|down|handover)\)(?::[^\r\n]*)?|The graph service could not answer \((?:lost|silent|timeout|down|handover)(?::[^\r\n]*)?\); look at `repo service host status` and try again)[ \t]*$", re.I | re.M)
TEST_STARTED = re.compile(r"^(?:\s*Test Files\s|\s*RUN\s+v[0-9]|.*Running target two-client-e2e for project os-hub-ts)", re.M)
ANSI = re.compile(r"\x1b\[[0-?]*[ -/]*[@-~]")


def retry_decision(live, code, planning, executed):
    """🧭 Decide whether a retired owner should be retried, retained, or inspected."""
    if live or code is None:
        return "wait"
    if code == 0 and executed:
        return "complete"
    if 1 <= code <= 123 and planning and not executed:
        return "retry"
    return "refuse"


def prior_fallback_decision(live, start_marked, output_exists):
    """🧷 Hold ownership until each predecessor exits without submitting."""
    if live:
        return "wait"
    return "submitted" if start_marked or output_exists else "released"


def published_successor(digest):
    """🔐 Verify all published door parts through Repo's seal reader."""
    script = """
const base = "./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed";
const seal = require(base + "/🟦️.ts");
const store = seal.sealedEntryOfV1(process.cwd(), base.slice(2) + "/🚪️entry/🟦️.ts");
const pointer = seal.readSealedPointerV1(store);
if (!pointer || pointer.digest !== process.argv.at(-1) || !seal.readSealedSnapshotV1(store, pointer)
    || !seal.readSealedLoaderV1(store, pointer) || !seal.readSealedReceiptV1(store, pointer.digest)) process.exitCode = 1;
"""
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", script, digest],
                            cwd=ROOT, capture_output=True, timeout=90)
    return result.returncode == 0


def authored_live_successor(digest):
    """🧭 Match the running live service to Repo's current source implementation."""
    script = """
const api = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🛰️plan/🟦️.ts");
const environment = {...process.env, SEMIO_REPO_SEAL: "live", SEMIO_SEALED_DOOR_DIGEST: undefined};
if (api.hostImplementationV1(process.cwd(), environment) !== process.argv.at(-1)) process.exitCode = 1;
"""
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "-e", script, digest],
                            cwd=ROOT, capture_output=True, timeout=90)
    return result.returncode == 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--previous-pid", type=int, required=True)
    parser.add_argument("--after-fallback-pid", type=int, action="append", default=[])
    parser.add_argument("--successor-digest", required=True)
    parser.add_argument("--successor-mode", choices=("sealed", "live"), default="sealed")
    args = parser.parse_args()
    if args.previous_pid <= 0 or not re.fullmatch(r"[a-f0-9]{64}", args.successor_digest):
        parser.error("Provide the original positive request PID and exact promoted SHA-256")
    watcher = OUTPUT / f"{PREVIOUS}-watch.log"
    predecessor_pids = args.after_fallback_pid
    if len(predecessor_pids) >= len(FALLBACKS) or len(set(predecessor_pids)) != len(predecessor_pids):
        parser.error("Provide one distinct PID for each earlier fallback in launch order")
    earlier = []
    for label, pid in zip(FALLBACKS, predecessor_pids):
        old_fallback = OUTPUT / f"{label}-watch.log"
        previous_header = f"Hub graph fallback PID {pid}; awaiting original requester {args.previous_pid}"
        if pid <= 0 or old_fallback.read_text(encoding="utf-8").splitlines()[:1] != [previous_header]:
            parser.error("Provide the original fallback owner proved by its log header")
        earlier.append((label, pid, old_fallback))
    next_label = FALLBACKS[len(earlier)]
    history = watcher.read_text(encoding="utf-8").splitlines()
    if [tuple(json.loads(line.removeprefix(PHASE_START))) for line in history if line.startswith(PHASE_START)] != [ARCHIVED_COMMAND]:
        parser.error("The original watcher must bind the exact authenticated target and selector")
    with (OUTPUT / f"{next_label}-watch.log").open("x", encoding="utf-8", buffering=1) as log:
        def say(line):
            print(line, file=log)
        say(f"Hub graph fallback PID {os.getpid()}; awaiting original requester {args.previous_pid}")
        if earlier:
            say(f"Awaiting previous fallback owners {predecessor_pids} before considering a retry")
        deadline = time.monotonic() + 21600
        while time.monotonic() < deadline:
            pending = [prior_fallback_decision(
                RUNNER["ALIVE"](pid),
                any(line.startswith(PHASE_START) for line in source.read_text(encoding="utf-8").splitlines()),
                any((OUTPUT / f"{label}-{PHASE}.{stream}.log").exists() for stream in ("stdout", "stderr")),
            ) for label, pid, source in earlier]
            if "submitted" in pending:
                say("A previous fallback already submitted the exact Hub phase")
                return 0
            if "wait" not in pending and not RUNNER["ALIVE"](args.previous_pid):
                matches = re.findall(r"^hub-authenticated exit (-?[0-9]+)$", watcher.read_text(encoding="utf-8"), re.M)
                if len(matches) > 1:
                    say("Refused duplicate original Hub terminals")
                    return 2
                if matches:
                    break
            time.sleep(5)
        else:
            say("Original Hub requester or terminal did not settle within the wait")
            return 124
        text = ANSI.sub("", "\n".join((OUTPUT / f"{PREVIOUS}-{PHASE}.{stream}.log").read_text(
            encoding="utf-8", errors="replace") for stream in ("stdout", "stderr")))
        code = int(matches[0])
        decision = retry_decision(False, code, GRAPH_FAILURE.search(text) is not None,
                                 RUNNER["hub_result_passed"](text) or TEST_STARTED.search(text) is not None)
        say(f"Original Hub exit {code}; guarded retry decision {decision}")
        if decision != "retry":
            return 0 if decision == "complete" else 2
        verify = published_successor if args.successor_mode == "sealed" else authored_live_successor
        if not verify(args.successor_digest):
            say(f"Refused dispatch without the exact {args.successor_mode} implementation")
            return 2
        if args.successor_mode == "live":
            os.environ.pop("SEMIO_SEALED_DOOR_DIGEST", None)
            os.environ.pop("SEMIO_SEALED_PARTITION_PIN", None)
        os.environ["SEMIO_REPO_SEAL"] = args.successor_mode
        status = json.loads(subprocess.run(["repo", "service", "host", "status", "--json", "--lang=en"],
                                          cwd=ROOT, check=True, capture_output=True, text=True, timeout=90).stdout)
        if (status.get("implementation") != args.successor_digest or status.get("identity", {}).get("root") != str(ROOT)
                or not RUNNER["CONFIRMED_ALIVE"](status.get("pid"))):
            say("Refused dispatch without the exact authenticated successor")
            return 2
        say(f"Verified {args.successor_mode} successor PID {status['pid']} at {args.successor_digest}")
        return RUNNER["execute"](PHASE, COMMAND, say, next_label)


if __name__ == "__main__":
    raise SystemExit(main())
