"""👁️ Reports outcomes of the xlsx-laws scripts and keeps its own waiting memory request at the front of the capacity queue."""
import json, pathlib, re, subprocess, time

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[6]
OUT = HERE / "🗑️generated"
EVENT = re.compile(r"^SUITE|^error\[|test result:|\.\.\. FAILED|cannot update the lock|could not compile .*due to")


def output(*command):
    return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=90).stdout


def runner_pids():
    rows = [line.split(None, 2) for line in output("ps", "-axo", "pid=,ppid=,command=").splitlines()]
    members, size = {pid for pid, _, command in rows if re.search(r"xlsx-laws-(serial|frozen|pinned)\.sh", command)}, -1
    while size != len(members):
        size = len(members)
        members |= {pid for pid, parent, _ in rows if parent in members}
    return {int(pid) for pid in members}


def seconds(clock):
    days, _, rest = clock.rpartition("-")
    total = 0.0
    for part in rest.split(":"):
        total = total * 60 + float(part)
    return total + 86400 * int(days or 0)


def stalled(told):
    """🧊️ Yields compiler processes of the runner that are old, have used no CPU and are asleep, while no log grew."""
    logs = [path.stat().st_mtime for path in OUT.glob("laws-*.log")]
    if not logs or time.time() - max(logs) < 480:
        return
    pids = runner_pids()
    for line in output("ps", "-axo", "pid=,etime=,time=,command=").splitlines():
        pid, elapsed, used, command = line.split(None, 3)
        unit = re.search(r"--crate-name (\S+)", command)
        if unit and int(pid) in pids and pid not in told and seconds(elapsed) > 480 and seconds(used) < 1:
            told.add(pid)
            yield f"STALL pid {pid} {unit[1]} idle for {elapsed}"


def prioritize(done):
    text = output("repo", "capacity", "status", "--json")
    status = json.JSONDecoder().raw_decode(text[text.index("{"):])[0]
    pids = runner_pids()
    for request in status.get("data", status)["queue"]:
        if request.get("pid") in pids and request.get("operation") == "cargo" and request["id"] not in done:
            output("repo", "scheduler", "prioritize", request["id"], "--language=en")
            done.add(request["id"])


seen, done, told, turn = {}, set(), set(), 0
while True:
    for path in [OUT / "laws-status.txt", *sorted(OUT.glob("laws-*.log"))]:
        start = seen.get(path, 0)
        data = path.read_bytes() if path.exists() else b""
        start = 0 if len(data) < start else start
        end = data.rfind(b"\n") + 1
        seen[path] = max(end, start)
        for line in data[start:end].decode(errors="replace").splitlines():
            if EVENT.search(line):
                print(line[:240], flush=True)
                if line.startswith("SUITES DONE"):
                    raise SystemExit(0)
    if turn % 6 == 0:
        try:
            prioritize(done)
            for line in stalled(told):
                print(line, flush=True)
        except (subprocess.TimeoutExpired, ValueError, KeyError):
            pass
    turn += 1
    time.sleep(5)
