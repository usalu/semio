"""🛑 Controlled one-shot handoff for the specifically identified macOS sourcing process."""
import importlib.util
import json
import os
from pathlib import Path
import re
import shlex
import signal
import subprocess
import sys
import time
import uuid

HERE = Path(__file__).resolve().parent
ROOT = Path.cwd().resolve()
GENERATED = HERE / "🗑️generated"
LEASE_PATH = ROOT / ".cache/b/p/m/browser/prototype/instances/48764fda7a1480f4/sourcing/🔣️lease.json"
spec = importlib.util.spec_from_file_location("decision", HERE / "controlled-handoff.py")
decision = importlib.util.module_from_spec(spec)
spec.loader.exec_module(decision)


def orchestration(port, timeout=7200, drain_timeout=60):
    deadline = port.now() + timeout
    observed_running = False
    while port.now() < deadline:
        status = port.preparation()
        if status == "running": observed_running = True
        elif status == "reused":
            if not observed_running: return "preparation-unobserved"
            break
        else: return "preparation-refused"
        port.wait(2)
    else: return "preparation-timeout"
    first = port.observe()
    if not first or not decision.admissible(first): return "observation-refused"
    port.wait(2)
    second = port.observe()
    if not second or second != first or not decision.admissible(second): return "observation-changed"
    checked_at = port.now()
    if not port.identities() or port.now() - checked_at > 10: return "identity-refused"
    port.terminate()
    deadline = port.now() + drain_timeout
    while port.now() < deadline:
        if port.drained():
            port.launch()
            return "launched"
        port.wait(1)
    return "drain-exhausted"


class SystemPort:
    def __init__(self, prefix=None):
        self.next_progress = time.monotonic() + 60
        self.prefix = prefix
        self.preparation_binding = None
    def now(self): return time.monotonic()
    def wait(self, seconds):
        time.sleep(seconds)
        if self.now() >= self.next_progress:
            print("Handoff waiting", flush=True)
            self.next_progress = self.now() + 60

    def processes(self, pids):
        result = subprocess.run(["ps", "-o", "pid=,ppid=,lstart=,command=", "-p", ",".join(map(str, pids))], capture_output=True, text=True, timeout=5, env=dict(os.environ, LC_ALL="en_US.UTF-8"))
        if result.returncode not in (0, 1): raise RuntimeError("process census failed")
        rows = {}
        for line in result.stdout.splitlines():
            match = re.fullmatch(r"\s*(\d+)\s+(\d+)\s+(\w{3}\s+\w{3}\s+\d+\s+\d\d:\d\d:\d\d\s+\d{4})\s+(.+)", line)
            if not match: raise RuntimeError("process census malformed")
            pid, parent, birth, command = match.groups()
            rows[int(pid)] = {"parent": int(parent), "birth": " ".join(birth.split()), "command": command}
        return rows

    def listeners(self):
        result = subprocess.run(["lsof", "-nP", "-iTCP:58785", "-sTCP:LISTEN", "-t"], capture_output=True, text=True, timeout=10)
        if result.returncode not in (0, 1): raise RuntimeError("listener census failed")
        if result.stderr.strip(): raise RuntimeError("listener census incomplete")
        lines = result.stdout.splitlines()
        if result.returncode == 1 and lines: raise RuntimeError("listener census incomplete")
        if result.returncode == 0 and not lines: raise RuntimeError("listener census incomplete")
        if any(not re.fullmatch(r"[1-9][0-9]*", line) for line in lines): raise RuntimeError("listener census malformed")
        return {int(line) for line in lines}

    def preparation(self):
        if self.prefix is None: return "refused"
        paths = {suffix: self.prefix.with_suffix(suffix) for suffix in (".pid", ".root.pid", ".launch.json", ".exit", ".log")}
        if any(path.is_symlink() for path in paths.values()): return "refused"
        try:
            receipt = json.loads(paths[".launch.json"].read_text())
            if not isinstance(receipt, dict) or set(receipt) != {"supervisor", "root"} or not all(type(v) is int and v > 1 for v in receipt.values()): return "refused"
            supervisor, root = receipt["supervisor"], receipt["root"]
            if supervisor == root or {supervisor, root} & {81747, 63030}: return "refused"
            if paths[".pid"].read_text() != f"{supervisor}\n" or paths[".root.pid"].read_text() != f"{root}\n": return "refused"
        except (OSError, ValueError): return "refused"
        if self.preparation_binding is not None and (supervisor, root) != self.preparation_binding[:2]: return "refused"
        exit_path = paths[".exit"]
        if exit_path.exists():
            if self.preparation_binding is None or exit_path.read_text() != "0\n": return "refused"
            with paths[".log"].open() as log:
                markers = [line.rstrip("\n") for line in log if "is already served for agent" in line]
            return "reused" if markers == [decision.MARKER] else "refused"
        rows = self.processes([supervisor, root])
        sup, child = rows.get(supervisor), rows.get(root)
        if not sup or not child or child["parent"] != supervisor: return "refused"
        try: sup_args, root_args = shlex.split(sup["command"]), shlex.split(child["command"])
        except ValueError: return "refused"
        if not any(arg.endswith("/serve-sourcing-current-broker.py") for arg in sup_args) or str(self.prefix) not in sup_args: return "refused"
        if not any(arg.endswith("/📜️script.ts") or arg == "📜️script.ts" for arg in root_args): return "refused"
        if not any(root_args[i:i+5] == ["dev", "playground", "sourcing", "react", "prototype"] for i in range(len(root_args))): return "refused"
        binding = (supervisor, root, sup["birth"], child["birth"])
        if self.preparation_binding is not None and self.preparation_binding != binding: return "refused"
        self.preparation_binding = binding
        return "running"

    def identities(self):
        if json.loads(LEASE_PATH.read_text()) != decision.LEASE: return False
        rows = self.processes([81747, 35254, 34595, 34590, 63030])
        if set(rows) != {81747, 35254, 34595, 34590, 63030}: return False
        if [rows[pid]["parent"] for pid in (81747, 35254, 34595, 63030)] != [35254, 34595, 34590, 81747]: return False
        if rows[81747]["birth"] != "Sat Dec 5 15:50:31 2026" or rows[63030]["birth"] != "Sat Dec 5 19:08:12 2026": return False
        if not all(s in rows[81747]["command"] for s in ("📜️script.ts", "sourcing", "prototype")) or "vite" not in rows[63030]["command"]: return False
        return self.listeners() == {63030}

    def observe(self):
        if self.preparation() != "reused" or not self.identities(): return None
        result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(HERE / "observe-sourcing-artifacts.ts")], cwd=ROOT, capture_output=True, text=True, timeout=90)
        if result.returncode or len(result.stdout) > 16000: return None
        try: artifact = json.loads(result.stdout.strip().splitlines()[-1])
        except (ValueError, IndexError): return None
        if artifact.get("verified") is not True or artifact.get("fresh") is not True: return None
        if not self.identities() or self.preparation() != "reused": return None
        return {"exit": "0\n", "marker_lines": [decision.MARKER], "lease": decision.LEASE, "birth": decision.BIRTH, "child_verified": True, **{key: artifact[key] for key in ("baseline", "current", "receipt", "support")}, "ingress": artifact.get("ingress")}

    def terminate(self): os.kill(81747, signal.SIGTERM)

    def drained(self):
        return not self.processes([81747, 63030]) and not LEASE_PATH.exists() and not self.listeners()

    def launch(self):
        prefix = GENERATED / ("h-" + uuid.uuid4().hex[:16])
        if any(path.exists() for path in (prefix.with_suffix(".exit"), prefix.with_suffix(".launch.json"), prefix.with_suffix(".pid"), prefix.with_suffix(".root.pid"))): raise RuntimeError("replacement prefix already exists")
        with prefix.with_suffix(".log").open("x") as log:
            wrapper = subprocess.Popen(["repo", "tools", "exec", "--light", "python", "--", "-B", str(HERE / "serve-sourcing-current-broker.py"), str(prefix)], cwd=ROOT, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        deadline = self.now() + 30
        receipt = prefix.with_suffix(".launch.json")
        while self.now() < deadline:
            if receipt.exists():
                try: row = json.loads(receipt.read_text())
                except ValueError: self.wait(.1); continue
                if set(row) != {"supervisor", "root"} or not all(type(v) is int and v > 1 for v in row.values()): raise RuntimeError("replacement receipt invalid")
                supervisor, root = row["supervisor"], row["root"]
                rows = self.processes([supervisor, root])
                if supervisor not in rows or root not in rows or rows[root]["parent"] != supervisor or not all(s in rows[supervisor]["command"] for s in ("serve-sourcing-current-broker.py", str(prefix))) or not all(s in rows[root]["command"] for s in ("📜️script.ts", "sourcing", "prototype")):
                    self.wait(.1)
                    continue
                with prefix.with_suffix(".pid").open("x") as out: out.write(f"{supervisor}\n")
                with prefix.with_suffix(".root.pid").open("x") as out: out.write(f"{root}\n")
                print(json.dumps({"prefix": str(prefix), "supervisor": supervisor, "root": root, "exit": str(prefix.with_suffix(".exit")), "wrapper": wrapper.pid}), flush=True)
                return
            if wrapper.poll() is not None: raise RuntimeError("replacement wrapper exited before receipt")
            self.wait(.1)
        raise RuntimeError("replacement receipt timeout")


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] != "--run": raise SystemExit("Explicit --run and preparation prefix required")
    if sys.platform != "darwin" or ROOT not in HERE.parents or not (ROOT / "📜️script.ts").is_file(): raise SystemExit("Expected macOS workspace root required")
    prefix = Path(sys.argv[2]).absolute()
    if prefix.parent.resolve() != GENERATED.resolve() or not re.fullmatch(r"[A-Za-z0-9_-]{1,80}", prefix.name): raise SystemExit("Direct generated preparation prefix required")
    try:
        lock = GENERATED / "sourcing-handoff.lock"
        with lock.open("x") as owner:
            try:
                owner.write(f"{os.getpid()}\n"); owner.flush()
                result = orchestration(SystemPort(prefix))
            finally:
                lock.unlink()
        print(result, flush=True)
        raise SystemExit(0 if result == "launched" else 1)
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        print("Handoff refused or failed:", type(error).__name__, file=sys.stderr, flush=True)
        raise SystemExit(1)
