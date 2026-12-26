"""Run the selected test files on fleet workers with `repo fleet run --on=any`, resumable from results.jsonl; `width` lanes start, one more per batch that ran, one less per refusal, at most 8; records every batch and writes a ten-minute table next to the ticket results."""
import json, os, re, subprocess, sys, threading, time, collections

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


MOST = 8
allowed = [width]
record = os.path.join(folder, "batches.jsonl")
table = os.path.join(folder, "..", "..", f"wide-run-demand-2026-12-25{os.path.basename(folder).removeprefix('wide-run')}.md")
sealed = re.compile(r"^(PASSED|FAILED|TIMED OUT|CANCELLED)\s{2,}\S+\s{2,}.*?\s{2,}(\S.*)$", re.M)
finished = re.compile(r"^\[test-file\] \d+/\d+ (.+?): (passed|failed|timed out|cancelled)\b", re.M)
declined = re.compile(r"^test-file: (g1-m\d+): declined \((.*)\)\.?$|^(g1-m\d+): declined \((.*)\)\.?$", re.M)


def parse(stem):
    texts = [open(stem + suffix, errors="replace").read() for suffix in (".err", ".out")]
    worker, terminal, tail = None, None, ""
    for line in texts[1].splitlines():
        if line.startswith("{"):
            row = json.loads(line)
            if row.get("kind") in ("done", "fault"):
                terminal = row
    if terminal and terminal.get("worker") and (terminal.get("kind") == "done" or terminal.get("fault", {}).get("code") == "failed"):
        worker, tail = terminal.get("worker"), "\n".join((terminal.get("result", {}).get("tail") or {}).get(k) or "" for k in ("stdout", "stderr"))
    rows = {name: status for name, status in finished.findall(texts[0] + "\n" + tail)} if worker else {}
    rows.update({name: status.lower() for status, name in sealed.findall(tail)} if worker else {})
    reasons = []
    for match in declined.findall(texts[0]):
        name, why = (match[0], match[1]) if match[0] else (match[2], match[3])
        reasons.append(name + " " + why.split("execution: ")[-1].split(", ", 1)[-1][:80])
    return worker, terminal, [{"file": name, "status": status} for name, status in rows.items()], reasons


def tabulate():
    spans = collections.OrderedDict()
    for line in open(record):
        row = json.loads(line)
        span = spans.setdefault(row["at"][:4] + "0", {"batches": 0, "files": 0, "workers": collections.Counter(), "refused": collections.Counter()})
        span["batches"] += 1
        span["files"] += row["ran"]
        if row["ran"]:
            span["workers"][row["worker"][3:]] += row["ran"]
        for reason in row["refused"]:
            span["refused"][reason.split(" ", 1)[1]] += 1
    with open(table, "w") as out:
        out.write("# Wide test run: demand per 10 minutes\n\nDriver: `cache-hits-wide-run-drive.py`, `--on=any`, 1536 MB, 4 files a batch. Files without a verdict are not counted.\n\n| from | batches | files run remotely | by worker | refused, most often |\n| --- | --- | --- | --- | --- |\n")
        for at, span in spans.items():
            out.write(f"| {at} | {span['batches']} | {span['files']} | {', '.join(f'{k} {v}' for k, v in span['workers'].most_common())} | {'; '.join(f'{v}x {k}' for k, v in span['refused'].most_common(4))} |\n")

        rows = {r["file"]: r for r in map(json.loads, open(results))} if os.path.exists(results) else {}
        count = collections.Counter(r["status"] for r in rows.values())
        out.write(f"\n## Files\n\n{len(rows)} of {len(files)} with a result: {', '.join(f'{v} {k}' for k, v in count.most_common())}.\n\nNot passed:\n\n")
        out.writelines(f"- {r['status']}: `{f}` ({r.get('worker')})\n" for f, r in sorted(rows.items()) if r["status"] != "passed")

def lane(index):
    while time.time() < deadline:
        if index >= allowed[0]:
            with lock:
                if not queue and not busy:
                    return
            time.sleep(20)
            continue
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
            code = subprocess.run(["repo", "fleet", "run", "--on=" + (worker if worker.startswith("g1-") else "any"), "--memory=1024", "--seconds=1800", "test-file", "--", *batch], stdout=out, stderr=err, env=env).returncode
        seconds = int(time.time() - began)
        ran_on, terminal, rows, reasons = parse(stem)
        with lock:
            busy.discard(worker)
            if rows:
                with open(results, "a") as handle:
                    for row in rows:
                        handle.write(json.dumps(dict(row, worker=ran_on, batch=os.path.basename(stem))) + "\n")
                missing = [f for f in batch if f not in {r.get("file") for r in rows}]
                if missing:
                    queue.append(missing)
                cooling[worker] = 0
                allowed[0] = min(MOST, allowed[0] + 1)
            elif seconds < 120 and code == 2:
                queue.appendleft(batch)
                cooling[worker] = time.time() + 240
                allowed[0] = max(width, allowed[0] - 1)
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
        with lock:
            with open(record, "a") as handle:
                handle.write(json.dumps({"at": time.strftime("%H:%M"), "worker": ran_on, "ran": len(rows), "exit": code, "refused": reasons}) + "\n")
            tabulate()
        log(f"{ran_on or worker} width {allowed[0]} batch {number} files {len(batch)} exit {code} rows {len(rows)} {seconds}s {fault.get('code', '')} queue {len(queue)}")


threads = [threading.Thread(target=lane, args=(i,)) for i in range(MOST)]
for t in threads:
    t.start()
    time.sleep(5)
for t in threads:
    t.join()
log(f"end: batches left {len(queue)} files left {sum(map(len, queue))}")
