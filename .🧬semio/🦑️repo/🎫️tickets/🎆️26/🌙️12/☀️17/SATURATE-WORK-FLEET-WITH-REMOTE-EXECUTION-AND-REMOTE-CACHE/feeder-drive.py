"""Second pass over the failed files of the wide test run, coordinated on fleet workers through `repo fleet run test-file --on=<worker>`.

`python3 -I feeder-drive.py [--detach]`. Resumable from `wide-run-c/results.jsonl`; SIGTERM cancels the submissions in flight and ends; every refusal goes to `day-1226/feeder/refusals.jsonl`."""
import collections, json, os, re, signal, subprocess, sys, threading, time

TICKET = os.path.dirname(os.path.abspath(__file__))
ROOT = TICKET.split("/.🧬semio/")[0]
PASS = os.path.join(TICKET, "🗑️generated", "wide-run-c")
OUT = os.path.join(TICKET, "🗑️generated", "day-1226", "feeder")
WORKERS = ["g1-m%02d" % n for n in (2, 3, 6, 7, 8, 10, 11, 14, 15, 16, 17, 18, 20, 21, 22)]
RESERVED_WHILE_LANDING = {"g1-m15", "g1-m16", "g1-m21"}
BATCH, FIRST, MOST, PER_WORKER, ATTEMPTS, MEMORY_LEVEL = 4, 3, 10, 3, 3, 15
MISSING_TOOL = "is not provisioned on this host"
BANNED = ("🚢️fleet-status/🧪️tests", "host-independent-fit.test", "🔒️lock/lock.test", "🔐️custody/🟦️.test", "🌐️remote-cache/🛰️fleet/🧪️tests", "🕸️mesh/🚨️emergency/🧪️tests", "🕸️mesh/🧹️build-outputs/🧪️tests", "🕸️mesh/🧪️tests", "🗺️topology/🧪️tests/🛠️service", "🥾️entry/🧪️tests", "🧾️ledger/🧪️tests/🔮️sqlite", "🪣️stage-sweep/🧪️tests", "🎭️stage-overlays", "🧹️cache-gc/🧪️tests/🟦️.ts")
finished = re.compile(r"^\[test-file\] \d+/\d+ (.+?): (passed|failed|timed out|cancelled)\b.*$", re.M)

os.makedirs(os.path.join(OUT, "batches"), exist_ok=True)


def detach():
    if os.fork():
        sys.exit(0)
    os.setsid()
    if os.fork():
        sys.exit(0)
    log_file = os.open(os.path.join(OUT, "drive.log"), os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o644)
    null = os.open(os.devnull, os.O_RDONLY)
    for source, target in ((null, 0), (log_file, 1), (log_file, 2)):
        os.dup2(source, target)


if "--detach" in sys.argv:
    detach()
pid_file = os.path.join(OUT, "drive.pid")
if os.path.exists(pid_file):
    other = open(pid_file).read().strip()
    if "feeder-drive" in subprocess.run(["ps", "-p", other, "-o", "command="], capture_output=True, text=True, errors="replace").stdout:
        sys.exit("already running as " + other)
with open(pid_file, "w") as handle:
    handle.write(str(os.getpid()))

lock, stop, children = threading.RLock(), threading.Event(), set()
uploading = threading.Lock()
results_path = os.path.join(PASS, "results.jsonl")
rows_before = [json.loads(line) for line in open(results_path)] if os.path.exists(results_path) else []
done = {row["file"] for row in rows_before}
queue = collections.deque(f for f in json.load(open(os.path.join(PASS, "selection.json")))["all"] if f not in done and not any(b in f for b in BANNED) and os.path.exists(os.path.join(ROOT, f)))
attempts, excluded, single = collections.Counter(), collections.defaultdict(set), set()
width, serial = FIRST, 0
busy, limit, cooling, streak = collections.Counter(), collections.defaultdict(lambda: 1), {}, collections.Counter()
count, landing, checked = collections.Counter(), False, 0.0
paused = 0.0
env = dict(os.environ, SEMIO_FLEET_RUN_FALLBACK="off", SEMIO_LANGUAGE="en", SEMIO_FLEET_RUN_WIRE="1", SEMIO_REPO_SELF_REINSTALL="off", PATH=os.path.expanduser("~/.local/bin") + ":" + os.environ.get("PATH", ""))


def log(text):
    print(time.strftime("%H:%M:%S"), text, flush=True)


def append(path, row):
    with open(path, "a") as handle:
        handle.write(json.dumps(row, ensure_ascii=False) + "\n")


def observe():
    """Refreshes, at most every 30 s, whether a landing runs on this machine."""
    global landing, checked
    if time.time() - checked > 30:
        checked = time.time()
        table = subprocess.run(["ps", "-axo", "command="], capture_output=True, text=True, errors="replace").stdout
        landing = any(re.match(r"\S*/repo land \S*stage", line) for line in table.splitlines())


def memory_level():
    answer = subprocess.run(["sysctl", "-n", "kern.memorystatus_level"], capture_output=True, text=True).stdout.strip()
    return int(answer) if answer.isdigit() else 100


def take():
    """Picks the least loaded free worker and up to BATCH files it may run, or None."""
    global serial
    observe()
    if time.time() < paused or sum(busy.values()) >= width or memory_level() < MEMORY_LEVEL:
        return None
    free = [w for w in WORKERS if busy[w] < limit[w] and cooling.get(w, 0) < time.time() and not (landing and w in RESERVED_WHILE_LANDING) and (not streak[w] or not busy[w])]
    for worker in sorted(free, key=lambda w: (busy[w], streak[w], cooling.get(w, 0))):
        batch = [f for f in queue if worker not in excluded[f]][:BATCH]
        if batch and batch[0] in single:
            batch = batch[:1]
        else:
            batch = [f for f in batch if f not in single]
        if batch:
            for f in batch:
                queue.remove(f)
            busy[worker] += 1
            serial += 1
            return serial, worker, batch
    return None


def parse(stem, batch):
    err, out = (open(stem + suffix, errors="replace").read() for suffix in (".err", ".out"))
    terminal = None
    for line in out.splitlines():
        if line.startswith("{"):
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("kind") in ("done", "fault"):
                terminal = row
    fault = (terminal or {}).get("fault") or {}
    ran = bool(terminal and terminal.get("worker") and (terminal["kind"] == "done" or fault.get("code") == "failed"))
    statuses, missing, start = {}, set(), 0
    if ran:
        for match in finished.finditer(err):
            name, status, block = match[1], match[2], err[start:match.start()]
            start = match.end()
            if name in batch:
                statuses[name] = status
                if status != "passed" and MISSING_TOOL in block:
                    missing.add(name)
        if len(batch) == 1 and batch[0] not in statuses:
            statuses[batch[0]] = "passed" if terminal["kind"] == "done" else "failed"
            if statuses[batch[0]] != "passed" and MISSING_TOOL in err + out:
                missing.add(batch[0])
        elif terminal["kind"] == "done":
            statuses.update({f: "passed" for f in batch if f not in statuses})
    message = fault.get("en") or "\n".join(err.strip().splitlines()[-3:])
    return ran, statuses, missing, fault.get("code", "no-answer"), message


def run(number, worker, batch):
    global width, paused
    stem = os.path.join(OUT, "batches", "%d-%04d-%s" % (time.time(), number, worker))
    began = time.time()
    with open(stem + ".out", "w") as out, open(stem + ".err", "w") as err:
        child = subprocess.Popen(["nice", "repo", "fleet", "run", "--on=" + ("any" if number % 2 else worker), "--memory=1024", "--seconds=1800", "test-file", "--", *batch], cwd=ROOT, stdout=out, stderr=err, env=env, start_new_session=True)
        with lock:
            children.add(child)
        while child.poll() is None and not stop.is_set():
            with open(stem + ".err", errors="replace") as seen:
                text = seen.read()
            if "waiting for a worker" in text or " accepted by " in text:
                break
            time.sleep(1)
        uploading.release()
        try:
            code = child.wait(timeout=2700)
        except subprocess.TimeoutExpired:
            os.killpg(child.pid, signal.SIGTERM)
            code = child.wait()
    seconds = int(time.time() - began)
    ran, statuses, missing, fault, message = parse(stem, batch)
    with lock:
        children.discard(child)
        busy[worker] -= 1
        if stop.is_set() and not ran:
            queue.extendleft(reversed(batch))
            return
        for f in batch:
            if f in statuses and f not in missing:
                append(results_path, {"file": f, "status": statuses[f], "worker": worker, "batch": os.path.basename(stem)})
                count[statuses[f]] += 1
                continue
            if f in missing:
                excluded[f].add(worker)
            if ran and len(batch) > 1 and f not in statuses:
                single.add(f)
            elif ran:
                attempts[f] += 1
            if attempts[f] < ATTEMPTS:
                queue.append(f)
            else:
                append(results_path, {"file": f, "status": "no-result", "exit": code, "worker": worker, "batch": os.path.basename(stem)})
                count["no-result"] += 1
        if ran:
            streak[worker], cooling[worker] = 0, 0
            limit[worker] = min(PER_WORKER, limit[worker] + 1)
            width = min(MOST, width + 1)
        else:
            streak[worker] += fault != "upload-timeout"
            limit[worker] = 1
            cooling[worker] = time.time() + min(600, 90 * 2 ** max(0, streak[worker] - 1))
            width = max(FIRST, width - (1 if streak[worker] == 1 else 0))
            if fault == "upload-timeout":
                paused = time.time() + 300
            append(os.path.join(OUT, "refusals.jsonl"), {"at": time.strftime("%H:%M:%S"), "worker": worker, "operation": "test-file", "exit": code, "code": fault, "message": message[:900]})
        append(os.path.join(OUT, "batches.jsonl"), {"at": time.strftime("%H:%M:%S"), "worker": worker, "files": len(batch), "rows": len(statuses), "ran": ran, "seconds": seconds, "code": "" if ran else fault})
        log(f"{worker} batch {number} files {len(batch)} rows {len(statuses)} missing-tool {len(missing)} {seconds}s {'ran' if ran else 'refused ' + fault + ': ' + message[:140]} | width {width} queue {len(queue)}")


def terminate(*_):
    stop.set()


signal.signal(signal.SIGTERM, terminate)
signal.signal(signal.SIGINT, terminate)
log(f"start pid {os.getpid()} files {len(queue)} already {len(done)}")
threads, reported = [], 0.0
while not stop.is_set():
    with lock:
        threads = [t for t in threads if t.is_alive()]
        picked = take() if queue and not uploading.locked() else None
        if not queue and not threads:
            break
    if picked:
        uploading.acquire()
        thread = threading.Thread(target=run, args=picked)
        thread.start()
        threads.append(thread)
        stop.wait(1)
    else:
        stop.wait(5)
    if time.time() - reported > 120:
        reported = time.time()
        with lock:
            log(f"status queue {len(queue)} verdicts {dict(count)} in flight {dict(+busy)} width {width} landing {landing} memory {memory_level()}")
if stop.is_set():
    log("stopping: cancelling %d submissions" % len(children))
    with lock:
        for child in children:
            os.killpg(child.pid, signal.SIGTERM)
    deadline = time.time() + 45
    for thread in threads:
        thread.join(max(0, deadline - time.time()))
    with lock:
        for child in children:
            os.killpg(child.pid, signal.SIGKILL)
for thread in threads:
    thread.join()
log(f"end verdicts {dict(count)} left {len(queue)}")
os.remove(pid_file)
