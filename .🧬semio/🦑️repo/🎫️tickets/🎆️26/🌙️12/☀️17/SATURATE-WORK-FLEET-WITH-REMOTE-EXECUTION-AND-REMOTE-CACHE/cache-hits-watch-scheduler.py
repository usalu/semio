"""👀️ Watches the hub's scheduler for a given time: its process, the unfinished operations of its journal and which workers serve recovery work only. Prints every restart, how many executing operations survive it, every operation that newly starts on a recovery-only worker, and as WRONG any of those that carries a mark of work that runs from a checkout. Run from the checkout root: python3 -I <this file> <seconds>"""
import json
import subprocess
import sys
import time

SIDECARS = ".cache/f/sidecars/"
SEALED = {"semio-checkout-test", "semio-operation", "semio-retained-rust-worker"}
RECOVERY = {"tools", "doctor"}


def load(path):
    try:
        with open(path, encoding="utf-8") as handle:
            return json.load(handle)
    except (OSError, ValueError):
        return None


def recovery_workers():
    run = subprocess.run(["repo", "remote-execution", "status", "--language=en"], capture_output=True, text=True, timeout=60)
    try:
        workers = json.loads(run.stdout)["server"]["workers"]
    except (ValueError, KeyError):
        return None
    return {worker["origin"] for worker in workers if any(row["name"] == "semio-serving" and row["value"] == "recovery" for row in worker["properties"])}


end = time.time() + int(sys.argv[1])
pid, executing, seen, recovering, totals = None, {}, set(), set(), {"plain": 0, "recovery": 0, "wrong": 0}
while time.time() < end:
    stamp = time.strftime("%H:%M:%S")
    record = load(SIDECARS + "build-scheduler.json")
    journal = load(SIDECARS + "build-scheduler.operations.json")
    found = recovery_workers()
    if found is None:
        print(stamp, "scheduler status unreadable", flush=True)
    before, recovering = recovering, found if found is not None else recovering
    rows = {row["id"]: row for row in (journal or {}).get("operations", []) if row.get("stage") == "EXECUTING" and row.get("worker")}
    restarted = record and pid is not None and record["pid"] != pid
    if restarted:
        print(stamp, f"scheduler restarted: pid {pid} -> {record['pid']}; executing before {len(executing)}, still in its journal {len(set(executing) & {row['id'] for row in journal['operations']})}", flush=True)
    for key, row in rows.items():
        worker = row["worker"]["origin"]
        if key in seen or (pid is not None and worker in before and worker in recovering):
            marks = {entry["name"]: entry["value"] for entry in row["platform"]}
            if key not in seen:
                plain = marks.get("semio-offload-format") in ("argv-1", "command-1") and not SEALED & set(marks)
                kind = "plain" if plain else "recovery" if marks.get("semio-operation") in RECOVERY else "wrong"
                totals[kind] += 1
                if kind == "wrong" or totals[kind] <= 3:
                    print(stamp, "WRONG" if kind == "wrong" else kind, "operation on recovery-only worker", worker, json.dumps(marks), flush=True)
        seen.add(key)
    if record:
        pid = record["pid"]
    executing = rows
    time.sleep(10)
print(time.strftime("%H:%M:%S"), "watch ended; recovery-only workers", len(recovering), "new operations on them:", totals, flush=True)
