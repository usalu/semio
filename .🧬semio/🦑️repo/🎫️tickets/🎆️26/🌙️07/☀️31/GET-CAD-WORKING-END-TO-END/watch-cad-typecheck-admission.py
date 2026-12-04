"""⏳️ Start one current CAD typecheck after priority owners and a fresh clear warden."""
import sys
sys.dont_write_bytecode = True
from watch_priority_owners import alive, confirmed_alive
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import subprocess
import time

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUTPUT = TICKET / "🗑️generated" / "cad-typecheck-after-compiler-admission.log"
OWNERS = {"wasm-driver":4861,"wasm-command":5094,"wasm-cargo":56138,"wasm-receipt":28748,"obj":56791,"archive-chain":99334,"archive-waiter":99392,"private-acceptance":88181}
BASE = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck"
SOURCES = [BASE / name for name in ("🛂️capacity/🟦️.ts","🛂️capacity/🧪️tests/🟦️.test.ts","🛂️capacity/🧪️tests/🔣️.json","🛂️capacity/🧪️tests/🧬️schema.json","🟦️.ts","⚙️compiler/🟦️.ts","🏃️local/🟦️.ts",
 "⌨️command/🟦️.ts","🏭️generated-inputs/🟦️.ts","🧪️tests/generator-lanes.json")]
WAIT_SECONDS = 28800
FOCUSED_LAWS = [BASE / name for name in ("🧪️tests/🟦️.ts", "🛂️capacity/🧪️tests/🟦️.test.ts", "🏃️local/🧪️tests/🟦️.ts")]
FOCUSED_PATTERN = "STALENESS|externally interrupted compiler|compiler grant reaches|caller cancellation while waiting|local planning time|typecheck shares generated owner settlements"


def source_hashes(paths):
    """🔏️ Bind evidence to the exact local source and test bytes."""
    return {str(path.relative_to(ROOT)): hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}


def stale_terminal(lines, pid):
    """🚧️ Require the named predecessor to have refused before dispatch."""
    return (
        bool(lines)
        and lines[0].startswith(f"Owner PID {pid}; tested source hashes ")
        and lines[-1] == "SKIPPED: tested compiler source changed while waiting"
        and not any(line.startswith("Starting one normal owner command: ") for line in lines)
    )


def warden_ready(directory):
    """🛡️ Require a fresh clear observation from the live enforcing host warden."""
    try:
        state = json.loads((directory / "state.json").read_text())
        age = time.time() * 1000 - state["atMs"]
        return state.get("mode") == "enforce" and state.get("hold") is False and 0 <= age < 15000 and confirmed_alive(state["pid"])
    except (OSError, ValueError, TypeError, KeyError):
        return False


def current_proof(say):
    """🧪️ Run the selected source laws and reject drift while they execute."""
    paths = list(dict.fromkeys(SOURCES + FOCUSED_LAWS))
    before = source_hashes(paths)
    names = ["./" + str(path.relative_to(ROOT)) for path in FOCUSED_LAWS]
    command = [
        "repo", "capacity", "run", "--lang=en", "--memory=768", "--cpu=1", "--",
        "repo", "tools", "exec", "--light", "bun", "--", "test", *names,
        "--test-name-pattern", FOCUSED_PATTERN,
    ]
    try:
        result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=900)
    except subprocess.TimeoutExpired as error:
        for output in (error.stdout, error.stderr):
            if output:
                say(output.decode("utf-8", errors="replace").rstrip() if isinstance(output, bytes) else output.rstrip())
        raise
    output = result.stdout + result.stderr
    say(output.rstrip())
    if result.returncode or not re.search(r"^\s*10 pass\s*$", output, re.MULTILINE) or before != source_hashes(paths):
        raise ValueError("ten focused laws did not pass on one unchanged source cut")
    return before


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label")
    parser.add_argument("--wait-pid", type=int, action="append", default=[])
    proof_group = parser.add_mutually_exclusive_group()
    proof_group.add_argument("--source-proof", type=Path)
    proof_group.add_argument("--verify-current", action="store_true", help="Run the focused source checks after the named owners retire")
    proof_group.add_argument("--reverify-after", action="append", default=[], metavar="LABEL=PID")
    args = parser.parse_args()
    if args.label is not None and not re.fullmatch(r"[a-z0-9-]+", args.label):
        parser.error("--label requires lowercase letters, digits or hyphens")
    predecessors = {}
    for value in args.reverify_after:
        match = re.fullmatch(r"([a-z0-9-]+)=([1-9][0-9]*)", value)
        if not match or match[1] == args.label or int(match[2]) not in args.wait_pid or match[1] in predecessors:
            parser.error("--reverify-after requires a distinct predecessor label and an exact --wait-pid")
        predecessors[match[1]] = int(match[2])
    verify_current = args.verify_current or bool(predecessors)
    if any(pid <= 0 for pid in args.wait_pid) or args.label is not None and not (args.source_proof or verify_current):
        parser.error("Use positive process IDs and specify how to verify the compiler source")
    if args.verify_current and (args.label is None or not args.wait_pid):
        parser.error("--verify-current requires a distinct output label and named priority PIDs")
    if predecessors and args.label is None:
        parser.error("--reverify-after requires a distinct output label")
    output = OUTPUT if args.label is None else OUTPUT.with_name(f"cad-typecheck-{args.label}.log")
    with output.open("x", encoding="utf-8", buffering=1) as log:
        def say(text):
            print(text, file=log, flush=True)
        hashes = source_hashes(SOURCES)
        if args.source_proof is not None and hashes != json.loads(args.source_proof.read_text(encoding="utf-8")):
            say("SKIPPED: focused test proof identifies a different compiler source cut"); return 2
        if predecessors:
            say(f"Owner PID {os.getpid()}; awaiting stale predecessors {json.dumps(predecessors)}")
        elif args.verify_current:
            say(f"Owner PID {os.getpid()}; awaiting priority owners before current source verification {args.wait_pid}")
        else:
            say("Owner PID %d; tested source hashes %s" % (os.getpid(), json.dumps(hashes, ensure_ascii=False)))
        query = ["repo","tools","exec","--light","bun","--","-e", "const p=require(\"./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts\");process.stdout.write(p.hostWardenDirectoryV1())"]
        try:
            directory = Path(subprocess.run(query, cwd=ROOT, check=True, capture_output=True, text=True, timeout=30).stdout.strip())
        except (OSError, subprocess.SubprocessError) as error:
            say("SKIPPED: could not locate warden: " + str(error)); return 2
        pending = {f"deferred-{pid}": pid for pid in args.wait_pid} if args.wait_pid else dict(OWNERS)
        deadline = time.monotonic() + WAIT_SECONDS
        while time.monotonic() < deadline:
            for name,pid in list(pending.items()):
                if not alive(pid):
                    say("Priority %s PID %d ended" % (name,pid)); del pending[name]
            if not pending and warden_ready(directory):
                break
            time.sleep(10)
        else:
            say("SKIPPED: priority owner or fresh clear warden unavailable at wait bound: " + str(pending)); return 124
        if verify_current:
            try:
                for label, pid in predecessors.items():
                    path = OUTPUT.with_name(f"cad-typecheck-{label}.log")
                    if path.is_symlink() or not stale_terminal(path.read_text(encoding="utf-8").splitlines(), pid):
                        raise ValueError(f"{label} lacks the exact stale-before-dispatch terminal")
                hashes = current_proof(say)
                say("Just-in-time focused source hashes " + json.dumps(hashes, ensure_ascii=False))
                if not warden_ready(directory):
                    say("Waiting for the enforcing warden after focused source verification")
                    while time.monotonic() < deadline:
                        time.sleep(10)
                        if warden_ready(directory):
                            break
                    else:
                        raise ValueError("the enforcing warden did not clear before the wait bound")
            except (OSError, ValueError, subprocess.SubprocessError) as error:
                say(f"SKIPPED: current compiler proof unavailable: {error}")
                return 2
        if any(hashlib.sha256((ROOT / name).read_bytes()).hexdigest()!=digest for name,digest in hashes.items()):
            say("SKIPPED: tested compiler source changed while waiting"); return 2
        cmd=["repo","typecheck","--lang=en","--json","--","✏️s/🔌️plugins/📐️cad","✏️s/🧑‍💻dev/🎭️variants/📐️cad"]
        say("Starting one normal owner command: " + json.dumps(cmd,ensure_ascii=False))
        result=subprocess.run(cmd,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT)
        say("Typecheck exit %d" % result.returncode)
        return result.returncode

if __name__ == "__main__":
    raise SystemExit(main())
