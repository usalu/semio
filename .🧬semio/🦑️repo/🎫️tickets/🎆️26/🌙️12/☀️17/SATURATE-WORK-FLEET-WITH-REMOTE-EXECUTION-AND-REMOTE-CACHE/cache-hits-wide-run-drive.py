"""Run the selected test files on fleet workers, one pinned `repo fleet run` per lane, resumable from results.jsonl."""
import json, os, subprocess, sys, threading, time, collections

folder = sys.argv[1]
width, size, hours = int(sys.argv[2]), int(sys.argv[3]), float(sys.argv[4])
workers = sys.argv[5].split(",")
files = json.load(open(os.path.join(folder, "selection.json")))["all"]
declared = set(json.load(open(os.path.join(folder, "selection.json")))["declared"])
files.sort(key=lambda f: (f not in declared, f))
results = os.path.join(folder, "results.jsonl")
done = set()
if os.path.exists(results):
    for line in open(results):
        done.add(json.loads(line)["file"])
queue = collections.deque()
todo = [f for f in files if f not in done]
for i in range(0, len(todo), size):
    queue.append(todo[i:i + size])
lock, busy, cooling = threading.Lock(), set(), {}
deadline = time.time() + hours * 3600
serial = [0]
env = dict(os.environ, SEMIO_FLEET_RUN_FALLBACK="off", SEMIO_LANGUAGE="en", SEMIO_FLEET_RUN_WIRE="1")


def log(text):
    with lock:
        print(time.strftime("%H:%M:%S"), text, flush=True)


def lane():
    while time.time() < deadline:
        with lock:
            if not queue and not busy:
                return
            free = [w for w in workers if w not in busy and cooling.get(w, 0) < time.time()]
            batch = queue.popleft() if queue and free else None
            worker = None
            if batch:
                worker = min(free, key=lambda w: cooling.get(w, 0))
                busy.add(worker)
                serial[0] += 1
                number = serial[0]
        if not batch:
            time.sleep(10)
            continue
        began = time.time()
        stem = os.path.join(folder, f"batch-{int(began)}-{number:04d}-{worker}")
        with open(stem + ".out", "w") as out, open(stem + ".err", "w") as err:
            code = subprocess.run(["repo", "fleet", "run", f"--on={worker}", "--memory=3072", "--headroom=1536", "--seconds=1800", "test-file", "--", *batch], stdout=out, stderr=err, env=env).returncode
        terminal = None
        for line in open(stem + ".out"):
            if line.startswith("{"):
                row = json.loads(line)
                if row.get("kind") in ("done", "fault"):
                    terminal = row
        seconds = int(time.time() - began)
        rows = []
        if terminal and terminal.get("kind") == "done":
            result = terminal.get("result", {}).get("result") or {}
            rows = result.get("results") or result.get("files") or []
        with lock:
            busy.discard(worker)
            if rows:
                with open(results, "a") as handle:
                    for row in rows:
                        handle.write(json.dumps(dict(row, worker=worker, batch=os.path.basename(stem))) + "\n")
                missing = [f for f in batch if f not in {r.get("file") for r in rows}]
                if missing:
                    queue.append(missing)
                cooling[worker] = 0
            elif seconds < 120 and code == 2:
                queue.appendleft(batch)
                cooling[worker] = time.time() + 240
            else:
                cooling[worker] = time.time() + 60
                if len(batch) > 1:
                    half = len(batch) // 2
                    queue.append(batch[:half])
                    queue.append(batch[half:])
                else:
                    with open(results, "a") as handle:
                        handle.write(json.dumps({"file": batch[0], "status": "no-result", "exit": code, "worker": worker, "batch": os.path.basename(stem)}) + "\n")
        fault = (terminal or {}).get("fault", {})
        log(f"{worker} batch {number} files {len(batch)} exit {code} rows {len(rows)} {seconds}s {fault.get('code', '')} queue {len(queue)}")


threads = [threading.Thread(target=lane) for _ in range(width)]
for t in threads:
    t.start()
    time.sleep(5)
for t in threads:
    t.join()
log(f"end: batches left {len(queue)} files left {sum(map(len, queue))}")
