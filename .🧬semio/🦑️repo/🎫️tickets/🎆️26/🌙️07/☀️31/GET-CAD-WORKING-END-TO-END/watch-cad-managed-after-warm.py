"""🌐️ Run the normal authenticated Hub and managed CAD browser owners once."""
import argparse
import json
import os
import re
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import time

sys.dont_write_bytecode = True
TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
OUTPUT = TICKET / "🗑️generated"
GRAPH = ROOT / ".cache/b/g/m"
GRAPH_POLICY = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json"
HUB_COMPLETION_PROTOCOL = ROOT / "🌎️hub/🧪️testing/🎛️run/🧾️completion/🧬️schema/🔣️.json"
HUB_COMPLETION_MARKER = json.loads(HUB_COMPLETION_PROTOCOL.read_text(encoding="utf-8"))["definitions"]["Protocol"]["const"]["completionMarker"]
SUITE = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/📐️cad-managed-browser/🟦️.ts"
PROCESS = runpy.run_path(str(TICKET / "watch_priority_owners.py"))
ALIVE = PROCESS["alive"]
CONFIRMED_ALIVE = PROCESS["confirmed_alive"]
PHASES = (
    ("hub-authenticated", ("repo", "run", "os-hub-ts:test-authenticated-cad", "--configuration=release", "--lang=en")),
    ("browser-managed", ("repo", "test-file", "--lang=en", "--json", "--", SUITE)),
)


def phase_environment(phase, environment):
    """🔐️ Enable only the explicitly selected authenticated CAD test."""
    selected={**environment}
    if phase=="hub-authenticated":
        selected.update(HUB_CAD_ROOT_E2E="1", SEMIO_BUILD_MODE="release", SEMIO_SOURCE_SNAPSHOT_MODE="off")
        selected.pop("SEMIO_SOURCE_SNAPSHOT_FRESH", None)
    else:
        selected.pop("HUB_CAD_ROOT_E2E", None)
    return selected

def hub_result_passed(text):
    """🔎️ Require a real verbose success for the selected test, not a skipped suite."""
    clean=re.sub(r"\x1b\[[0-9;]*m","",text)
    title="creates a CAD root and opens the same genesis for two independent authors"
    return any(("✓" in line or "✔" in line) and not re.search(r"\b(?:skip(?:ped)?|todo)\b",line,re.IGNORECASE) and "authenticated CAD root" in line and title in line for line in clean.splitlines())

def hub_release_result_passed(text):
    """🧪️ Require the named test result and its single completion marker."""
    clean = re.sub(r"\x1b\[[0-9;]*m", "", text)
    return hub_result_passed(clean) and clean.splitlines().count(HUB_COMPLETION_MARKER) == 1

def suite_result_passed(value, file, suite):
    """📋️ Require the exact managed suite row and a positive executed-test count."""
    if not isinstance(value,dict) or value.get("version")!=1 or value.get("status")!="passed":return False
    rows=value.get("files")
    if not isinstance(rows,list) or len(rows)!=1 or not isinstance(rows[0],dict):return False
    row=rows[0];count=row.get("pass")
    return row.get("file")==file and row.get("mode")=="suite" and row.get("suite")==suite and row.get("status")=="passed" and isinstance(count,int) and not isinstance(count,bool) and count>0 and row.get("fail",0)==0 and not row.get("shared") and not row.get("unverified")

def browser_result_passed(value):
    """🧪️ Checks the exact managed browser receipt."""
    return suite_result_passed(value, SUITE, "cad-managed-browser")

def failed_predecessor_ready(log, owner_pid, phase, command):
    """🧷️ Require a terminal failure from the named original command."""
    lines=log.read_text(encoding="utf-8").splitlines()
    start=f"Starting {phase}: "+json.dumps(command,ensure_ascii=False)
    if not lines or not lines[0].startswith(f"Managed watcher PID {owner_pid}; awaiting "):
        raise ValueError("predecessor owner does not match")
    if [line for line in lines if line.startswith(f"Starting {phase}: ")]!=[start]:
        raise ValueError("predecessor command does not match")
    terminals=[line.removeprefix(f"{phase} exit ") for line in lines if line.startswith(f"{phase} exit ")]
    if not terminals:return False
    if len(terminals)!=1 or not re.fullmatch(r"-?[0-9]+",terminals[0]) or int(terminals[0])==0:
        raise ValueError("predecessor lacks a unique failed terminal")
    return True


def wait_ready(pids, warden, minimum_bytes, deadline, say, predecessor_ready=None):
    """🔎️ Wait for priority owners to exit and for current resource observations."""
    pending = set(pids)
    while time.monotonic() < deadline:
        for pid in list(pending):
            if not ALIVE(pid):
                pending.remove(pid)
                say(f"Priority PID {pid} ended")
        if not pending and (predecessor_ready is None or predecessor_ready()):
            try:
                state = json.loads((warden / "state.json").read_text(encoding="utf-8"))
                age = time.time() * 1000 - state["atMs"]
                if (state["mode"] == "enforce" and state["hold"] is False and 0 <= age < 15000
                        and CONFIRMED_ALIVE(state["pid"]) and shutil.disk_usage(GRAPH).free >= minimum_bytes):
                    return True
            except (OSError, ValueError, TypeError, KeyError):
                pass
        time.sleep(10)
    say(f"SKIPPED: priority owners or current graph headroom unavailable; pending={sorted(pending)}")
    return False


def execute(phase, command, say, prefix="cad-managed-after-warm", *, environment=None):
    """⚙️ Retain each standard command's output and exact terminal separately."""
    stdout = OUTPUT / f"{prefix}-{phase}.stdout.log"
    stderr = OUTPUT / f"{prefix}-{phase}.stderr.log"
    say(f"Starting {phase}: {json.dumps(command, ensure_ascii=False)}")
    with stdout.open("x", encoding="utf-8") as out, stderr.open("x", encoding="utf-8") as err:
        env = phase_environment(phase, os.environ if environment is None else environment)
        with subprocess.Popen(command, cwd=ROOT, stdout=out, stderr=err, env=env) as process:
            try:
                code = process.wait(timeout=21600)
            except subprocess.TimeoutExpired:
                process.terminate()
                try:
                    process.wait(timeout=30)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
                code = 124
    if code==0:
        try:
            if phase=="hub-authenticated":passed=hub_release_result_passed(stdout.read_text(encoding="utf-8",errors="replace")+"\n"+stderr.read_text(encoding="utf-8",errors="replace"))
            elif phase=="browser-managed":passed=browser_result_passed(json.loads(stdout.read_text(encoding="utf-8")))
            else:passed=False
        except (OSError,ValueError,TypeError):passed=False
        if not passed:
            say(f"{phase} refused: successful exit lacks an exact executed-test witness")
            code=2
    say(f"{phase} exit {code}")
    return code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--wait-pid", type=int, action="append", required=True)
    parser.add_argument("--label", help="unique output label for this attempt")
    parser.add_argument("--phase", choices=tuple(name for name, _ in PHASES))
    parser.add_argument("--retry-from", metavar="LABEL:WATCHER_PID", help="retry one failed phase from another managed watcher")
    parser.add_argument("--browser-live", action="store_true", help="Run the browser and its owned graph door in the live checkout after recording a fresh digest")
    args = parser.parse_args()
    if args.browser_live and (args.phase != "browser-managed" or args.retry_from is None):
        parser.error("--browser-live requires a managed browser retry")
    if args.label is not None and not re.fullmatch(r"[a-z0-9-]+",args.label):parser.error("--label requires lowercase letters, digits or hyphens")
    prefix="cad-managed-after-warm"+("-"+args.label if args.label else "")
    if any(pid <= 0 for pid in args.wait_pid):
        parser.error("--wait-pid requires a positive process identifier")
    predecessor_ready = None
    launch_options = {}
    if args.retry_from is not None:
        previous = re.fullmatch(r"([a-z0-9-]+):([1-9][0-9]*)", args.retry_from)
        if previous is None or args.phase is None or not args.label or args.label == previous[1]:
            parser.error("--retry-from requires an explicit phase and a fresh label")
        previous_log = OUTPUT / f"cad-managed-after-warm-{previous[1]}-watch.log"
        def predecessor_ready():
            return failed_predecessor_ready(previous_log, int(previous[2]), args.phase, dict(PHASES)[args.phase])
        if args.phase == "browser-managed":
            snapshot_mode = "digest" if args.browser_live else "on"
            launch_options["environment"] = {**os.environ, "SEMIO_SOURCE_SNAPSHOT_MODE": snapshot_mode, "SEMIO_SOURCE_SNAPSHOT_FRESH": "1"}
    with (OUTPUT / f"{prefix}-watch.log").open("x", encoding="utf-8", buffering=1) as log:
        def say(line):
            print(line, file=log, flush=True)
        say(f"Managed watcher PID {os.getpid()}; awaiting {args.wait_pid}")
        if args.retry_from is not None:
            source = "the live release root" if args.phase == "hub-authenticated" else "a fresh source snapshot"
            say(f"Retry requires a failed {args.phase} terminal from {args.retry_from} and {source}.")
            if args.browser_live:
                say("Managed browser and its owned serve execute in the live checkout after recording the source digest.")
        query = ["repo", "tools", "exec", "--light", "bun", "--", "-e",
                 'const p=require("./🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts");process.stdout.write(p.hostWardenDirectoryV1())']
        try:
            warden = Path(subprocess.run(query, cwd=ROOT, capture_output=True, timeout=30, check=True, text=True).stdout.strip())
            schema = json.loads(GRAPH_POLICY.read_text(encoding="utf-8"))
            minimum = schema["definitions"]["OptionalQuota"]["definitions"]["DefaultPolicy"]["const"]["minimumAvailableBytes"]
        except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
            say(f"SKIPPED: graph or warden policy unavailable: {error}")
            return 2
        try:
            if not wait_ready(args.wait_pid, warden, minimum, time.monotonic()+28800, say, predecessor_ready):
                return 124
        except (OSError,ValueError) as error:
            say(f"REFUSED: {error}")
            return 2
        selected = PHASES if args.phase is None else ((args.phase, dict(PHASES)[args.phase]),)
        results = [execute(phase, command, say, prefix, **launch_options) for phase, command in selected]
        return 0 if all(code == 0 for code in results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
