"""🚦️ Runs few local `repo` commands at a time for all agents of this ticket: takes one of two shared slots, waits for calm memory, then passes the command through. The second slot asks for more free memory. No run starts while a job of `one-local-cargo.py` compiles; between two jobs the tests get their turn, once `missing.txt` names no module that the `repo` tool itself loads.

No run starts while 🗑️generated/tests-paused exists: the main session sets it until a component build has its memory.

Usage: python3 one-local-run.py <arguments of repo...>
"""
import fcntl, json, os, re, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
RUN_MEGABYTES = 600
SLOTS = (("semio-procedural-local-run.lock", 45, 2800), ("semio-procedural-local-run-1.lock", 55, 2000))


def memory() -> tuple:
    if sys.platform != "darwin":
        return 100, 0
    swap = re.search(r"used = ([0-9]+)", subprocess.run(["sysctl", "-n", "vm.swapusage"], capture_output=True, text=True).stdout)
    free = re.search(r"percentage: ([0-9]+)%", subprocess.run(["memory_pressure"], capture_output=True, text=True).stdout)
    return int(free[1]), int(swap[1])


def compiling():
    if os.path.exists(os.path.join(HERE, "🗑️generated", "tests-paused")):
        return True
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "🗑️generated", "jobs", "compiling.lock")
    if not os.path.exists(path):
        return False
    with open(path) as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
        except BlockingIOError:
            return True
    return False


def tool_sources():
    """🧰️ The files the `repo` tool itself loads, from the newest sealed snapshot of its command runtime."""
    snapshots = os.path.join(ROOT, ".🧬semio", "🦑️repo", "⚡️cache", "implementation")
    manifests = [os.path.join(folder, name) for folder, _, names in os.walk(snapshots) for name in names if re.fullmatch(r"[0-9a-f]{64}\.json", name)]
    for path in sorted(manifests, key=os.path.getmtime, reverse=True):
        manifest = json.load(open(path, encoding="utf8"))
        if manifest.get("entry", "").endswith("⌨️command/⚙️runtime/🟦️.ts"):
            return {file["path"] for file in manifest["files"]}
    return set()


TOOL = tool_sources()


def modules_missing():
    """🧩️ Whether a module the `repo` tool loads is still on its way from another machine: every test start would only wait for it and hold memory."""
    path = os.path.join(HERE, "🗑️generated", "missing.txt")
    return os.path.exists(path) and any(line.split(" -> ")[0] in TOOL for line in open(path, encoding="utf8") if " -> " in line)


def spare_megabytes():
    """📏️ What the machine admission could still give a new run; a run started below its reservation only waits at the gate and holds memory there."""
    answer = subprocess.run(["repo", "capacity", "status"], cwd=ROOT, capture_output=True, text=True, env={**os.environ, "SEMIO_LANGUAGE": "en"}).stdout
    found = re.search(r"(-?[0-9]+) MB spare", answer)
    return int(found[1]) if found else 0


def take_slot():
    while True:
        free, swap = memory()
        for name, minimum_free, maximum_swap in reversed(SLOTS):
            if (compiling() and "ONE_LOCAL_BESIDE_COMPILE" not in os.environ) or modules_missing() or free < minimum_free or swap > maximum_swap:
                continue
            lock = open(os.path.join(tempfile.gettempdir(), name), "w")
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                while spare_megabytes() < RUN_MEGABYTES or compiling():
                    time.sleep(20)
                return lock
            except BlockingIOError:
                lock.close()
        time.sleep(5 + os.getpid() % 5)


slot = take_slot()
raise SystemExit(subprocess.run(["repo", *sys.argv[1:]]).returncode)
