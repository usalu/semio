"""👁️ Wait for the guarded handoff receipt and invoke its one acceptance continuation."""
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import time
import uuid

HERE = Path(__file__).resolve().parent
GENERATED = HERE / "🗑️generated"
ROOT = Path.cwd().resolve()
LOG = GENERATED / "operational-handoff.log"
PID_FILE = GENERATED / "operational-handoff.pid"
PRIOR = GENERATED / "sourcing-dev-browser.json"

def parse_log(text):
    if len(text) > 1_000_000: raise ValueError("Handoff log exceeds bound")
    lines = text.splitlines()
    if text and not text.endswith("\n"): return None
    records = []
    markers = 0
    for line in lines:
        if line == "Handoff waiting": continue
        if line == "launched": markers += 1; continue
        if line.startswith("{"):
            try: records.append(json.loads(line))
            except ValueError: raise ValueError("Malformed handoff receipt") from None
        else: raise ValueError("Handoff failed or unexpected output")
    if len(records) > 1 or markers > 1: raise ValueError("Ambiguous handoff output")
    if markers == 0: return None
    if len(records) != 1 or not lines or lines[-1] != "launched": raise ValueError("Missing guarded launch receipt")
    return records[0]

def wait_for_launch(read, alive, now, wait, timeout):
    deadline = now() + timeout
    while now() < deadline:
        text = read()
        if parse_log(text) is not None: return text
        if not alive():
            text = read()
            if parse_log(text) is not None: return text
            raise ValueError("Handoff exited without guarded launch")
        wait()
    raise ValueError("Handoff wait timed out")

def validate(text, generated, ancestry):
    row = parse_log(text)
    if not isinstance(row, dict) or set(row) != {"prefix", "supervisor", "root", "exit", "wrapper"}: raise ValueError("Invalid handoff receipt")
    if any(type(row[k]) is not int or row[k] <= 1 for k in ("supervisor", "root", "wrapper")) or len({row[k] for k in ("supervisor", "root", "wrapper")}) != 3: raise ValueError("Invalid launcher identities")
    if not isinstance(row["prefix"], str) or not isinstance(row["exit"], str): raise ValueError("Invalid launcher paths")
    generated = generated.resolve()
    prefix = Path(row["prefix"])
    if not prefix.is_absolute() or prefix.parent != generated or not re.fullmatch(r"h-[0-9a-f]{16}", prefix.name): raise ValueError("Invalid generated prefix")
    if Path(row["exit"]) != prefix.with_suffix(".exit"): raise ValueError("Exit path differs")
    for path in (prefix.with_suffix(".launch.json"), prefix.with_suffix(".pid"), prefix.with_suffix(".root.pid")):
        if not path.is_file() or path.is_symlink(): raise ValueError("Missing or unsafe launch witness")
    if prefix.with_suffix(".exit").exists() or prefix.with_suffix(".exit").is_symlink(): raise ValueError("Replacement launcher exited")
    if list(generated.glob("h-*.launch.json")) != [prefix.with_suffix(".launch.json")]: raise ValueError("Ambiguous generated launch receipts")
    receipt = json.loads(prefix.with_suffix(".launch.json").read_text())
    if receipt != {"supervisor":row["supervisor"], "root":row["root"]}: raise ValueError("Launch receipt differs")
    if prefix.with_suffix(".pid").read_text() != f'{row["supervisor"]}\n' or prefix.with_suffix(".root.pid").read_text() != f'{row["root"]}\n': raise ValueError("Launch PID files differ")
    chain = ancestry(row["root"])
    if len(chain) < 2 or chain[0][0] != row["root"] or chain[1][0] != row["supervisor"] or row["wrapper"] not in [item[0] for item in chain[2:]] or not all(isinstance(item[1], str) and item[1] for item in chain): raise ValueError("Launcher ancestry differs")
    return row

def main():
    if sys.argv[1:] != ["--run"]: raise ValueError("Explicit --run required")
    if not (ROOT / "📜️script.ts").is_file() or ROOT not in HERE.parents: raise ValueError("Workspace root required")
    if PID_FILE.is_symlink() or PID_FILE.read_text() != "50520\n" or LOG.is_symlink(): raise ValueError("Handoff identity differs")
    spec = importlib.util.spec_from_file_location("handoff", HERE / "operational-handoff.py")
    handoff = importlib.util.module_from_spec(spec); spec.loader.exec_module(handoff)
    port = handoff.SystemPort()
    original = port.processes([50520]).get(50520)
    if not original or "operational-handoff.py" not in original["command"]: raise ValueError("Handoff process unavailable")
    def ancestry(pid):
        chain, seen = [], set()
        while pid > 1 and pid not in seen and len(chain) < 32:
            seen.add(pid); entry = port.processes([pid]).get(pid)
            if not entry: break
            chain.append((pid, entry["birth"]))
            pid = entry["parent"]
        return chain
    claim = GENERATED / "handoff-acceptance.claim"
    with claim.open("x") as handle:
        handle.write(f"{os.getpid()}\n"); handle.flush()
    def alive():
        current = port.processes([50520]).get(50520)
        return bool(current and current["birth"] == original["birth"] and "operational-handoff.py" in current["command"])
    text = wait_for_launch(LOG.read_text, alive, time.monotonic, lambda: time.sleep(2), 7200)
    checked = validate(text, GENERATED, ancestry)
    snapshot = ancestry(checked["root"])
    processes = port.processes([checked["supervisor"], checked["root"]])
    sup, root = processes.get(checked["supervisor"]), processes.get(checked["root"])
    if not sup or not root or root["parent"] != checked["supervisor"] or "serve-sourcing-current-broker.py" not in sup["command"] or checked["prefix"] not in sup["command"] or not all(part in root["command"] for part in ("📜️script.ts", "sourcing", "prototype")): raise ValueError("Launcher process identity differs")
    if validate(LOG.read_text(), GENERATED, ancestry) != checked or ancestry(checked["root"]) != snapshot: raise ValueError("Handoff evidence drifted")
    attempt = GENERATED / ("a-" + uuid.uuid4().hex[:16])
    args = ["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "supervised-launch.ts"), str(attempt), checked["exit"], str(checked["supervisor"]), str(checked["root"]), "a1f3bb0jk1n", "81747", "1796494085392", str(PRIOR)]
    print("Starting one guarded acceptance attempt:", attempt.name, flush=True)
    result = subprocess.run(args, cwd=ROOT, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=4*60*60+20*60)
    if result.returncode: raise ValueError("Acceptance continuation failed; inspect attempt evidence")
    print("Guarded acceptance completed:", attempt.name, flush=True)

if __name__ == "__main__":
    try: main()
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        print("Guarded acceptance refused or failed:", str(error) if isinstance(error, ValueError) else type(error).__name__, file=sys.stderr, flush=True)
        raise SystemExit(1)
