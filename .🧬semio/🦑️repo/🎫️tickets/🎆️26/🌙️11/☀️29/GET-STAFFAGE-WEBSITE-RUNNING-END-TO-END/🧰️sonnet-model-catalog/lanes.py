"""Lanes of the model sweep: lanes.py <lanes> <first> <last>
A shared queue of shards; every lane takes the next shard with an atomic claim (mkdir), asks the capacity gate for the measured peak footprint of a shard plus 20 % (the gate decides how many lanes run at once), runs the same unit code as `repo test-file` directly (`direct.ts`), samples the peak footprint of the whole process tree (external oracle processes included) and writes one result per shard.
No run starts while the HOLD of the release trial or `sweep.stop` exists (after the shard in progress). A shard whose log shows a machine fault (no space, changed code, deadline) is repeated up to three times."""
import json, os, re, signal, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(HERE)
STATE = os.path.join(TICKET, "🗑️generated", "sonnet-model-catalog")
LANES = os.path.join(STATE, "lanes")
HOLD = os.path.join(TICKET, "🗑️generated", "release-trial", "HOLD")
STOP = os.path.join(STATE, "sweep.stop")
LEDGER = os.path.join(TICKET, "📒️model-catalog-ledger.jsonl")
sys.path.insert(0, HERE)
from footprint import tree  # noqa: E402

lock = threading.Lock()
peak_seen = [0.0]
FAULT = re.compile(r"needs about \d+ MB|changed while it ran|ENOSPC|no space left|out of memory|deadline", re.I)

def log(text):
    with lock:
        print(time.strftime("%H:%M:%S"), text, flush=True)

MAX_GRANT = 2000

SOLO_GRANT = 3600
UNIT_ONLY = "/bun/"
FLOOR = re.compile(r"([\d.]+) MB available of [\d.]+ MB \(floor ([\d.]+) MB")
active = [0]
idle = threading.Condition(lock)

def grant(attempt):
    """The limit of an attempt: the measured peak of the units seen plus 20 percent, then 2600 MB, then 3600 MB with the unit alone on the machine; no attempt repeats a limit."""
    base = max(800, int(peak_seen[0] * 1.2 + 0.999)) if peak_seen[0] else 1350
    return [min(MAX_GRANT, base), 2600, SOLO_GRANT][min(attempt, 3) - 1]

def below_floor():
    out = subprocess.run(["repo", "capacity", "status"], capture_output=True, text=True).stdout
    m = FLOOR.search(out)
    return m is not None and float(m.group(1)) < float(m.group(2))

def result_path(n): return os.path.join(LANES, f"result-{n}.json")

def finished(n):
    try:
        r = json.load(open(result_path(n)))
    except Exception:
        return False
    return r["exit"] == 0 or r["attempts"] >= 3 or not r["fault"]

def claim(n):
    try:
        os.mkdir(os.path.join(LANES, f"claim-{n}"))
    except FileExistsError:
        return False
    open(os.path.join(LANES, f"claim-{n}", "owner"), "w").write(str(os.getpid()))
    return True

def alive(pid):
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True

def release_stale():
    for name in os.listdir(LANES):
        if name.startswith("claim-"):
            n = int(name[6:])
            try:
                owner = int(open(os.path.join(LANES, name, "owner")).read())
            except Exception:
                owner = 0
            if not alive(owner) and not finished(n):
                subprocess.run(["rm", "-rf", os.path.join(LANES, name)])

def last_unit(text):
    started = [m for m in re.findall(r"^\[unit\] (\S+) start", text, re.M)]
    done = set(re.findall(r"^\[unit\] (\S+) (?:green|red|not-run)", text, re.M))
    return next((u for u in reversed(started) if u not in done), None)

def run_shard(n, lane):
    try:
        attempt = json.load(open(result_path(n)))["attempts"] + 1
    except Exception:
        attempt = 1
    memory = grant(attempt)
    if attempt >= 3:
        with idle:
            while active[0] > 0: idle.wait()
            active[0] = -1
    else:
        with idle:
            while active[0] < 0: idle.wait()
            active[0] += 1
    started = time.time()
    path = os.path.join(STATE, f"shard-{n}.log")
    env = dict(os.environ, SEMIO_STAFFAGE_MODEL_LEDGER=LEDGER, SEMIO_STAFFAGE_MODEL_ROUTE="direct")
    with open(path, "w") as out:
        proc = subprocess.Popen([os.path.join(HERE, "run.sh"), str(memory), "direct.ts", str(n)], stdout=out, stderr=subprocess.STDOUT, env=env, cwd="/Users/ueli/Documents/semio")
        top = procs = ticks = 0
        over = starved = False
        while proc.poll() is None:
            mb, count, pids = tree(proc.pid, True, UNIT_ONLY)
            top, procs = max(top, mb), max(procs, count)
            ticks += 1
            if ticks % 10 == 0 and mb > 300 and not (over or starved) and below_floor():
                starved = True
            if (mb > memory * 1.2 and not over) or (starved and mb > 0):
                over = over or mb > memory * 1.2
                for pid in reversed(pids):
                    try: os.kill(pid, signal.SIGTERM)
                    except ProcessLookupError: pass
                break
            time.sleep(1)
        proc.wait()
    with idle:
        active[0] = 0 if active[0] < 0 else active[0] - 1
        idle.notify_all()
    text = open(path, errors="replace").read()
    fault = bool(FAULT.search(text)) or over or starved
    if over or starved:
        unit = last_unit(text)
        if unit is not None:
            open(LEDGER, "a").write(json.dumps({"unit": unit, "asset": unit.split("#")[0], "verdict": "not-run", "seconds": round(time.time() - started), "at": time.strftime("%FT%TZ", time.gmtime()), "route": "direct", "message": (f"memory: unit processes {top:.0f} MB passed the limit {memory * 1.2:.0f} MB (grant {memory} MB), attempt {attempt}" if over else f"machine: free memory fell below the capacity floor with the unit at {top:.0f} MB, attempt {attempt}")}) + "\n")
    attempts = attempt
    result = {"shard": n, "lane": lane, "route": "direct", "exit": proc.returncode, "seconds": round(time.time() - started), "peakMB": round(top), "processes": procs, "grantMB": memory, "attempts": attempts, "fault": fault, "memory": over, "starved": starved, "at": time.strftime("%FT%TZ", time.gmtime())}
    with lock:
        peak_seen[0] = max(peak_seen[0], top)
        json.dump(result, open(result_path(n), "w"))
        open(os.path.join(STATE, "shards.jsonl"), "a").write(json.dumps(result) + "\n")
    log(f"lane {lane}: shard {n} exit {proc.returncode} {result['seconds']} s peak {result['peakMB']} MB ({procs} processes, grant {memory})")
    return result

def lane(index, first, last):
    while True:
        if os.path.exists(STOP):
            log(f"lane {index}: sweep.stop")
            return
        if os.path.exists(HOLD):
            time.sleep(30)
            continue
        picked = None
        with lock:
            for n in range(first, last + 1):
                if finished(n) or os.path.exists(os.path.join(LANES, f"claim-{n}")) and not os.path.exists(result_path(n)):
                    continue
                if os.path.exists(os.path.join(LANES, f"claim-{n}")):
                    subprocess.run(["rm", "-rf", os.path.join(LANES, f"claim-{n}")])
                if claim(n):
                    picked = n
                    break
        if picked is None:
            log(f"lane {index}: queue empty")
            return
        run_shard(picked, index)

if __name__ == "__main__":
    count, first, last = map(int, sys.argv[1:4])
    os.makedirs(LANES, exist_ok=True)
    release_stale()
    for name in os.listdir(LANES):
        if name.startswith("result-"):
            r = json.load(open(os.path.join(LANES, name)))
            peak_seen[0] = max(peak_seen[0], r["peakMB"])
    threads = [threading.Thread(target=lane, args=(i + 1, first, last)) for i in range(count)]
    for i, t in enumerate(threads):
        t.start()
        time.sleep(20)
    for t in threads: t.join()
    log("lanes done")
