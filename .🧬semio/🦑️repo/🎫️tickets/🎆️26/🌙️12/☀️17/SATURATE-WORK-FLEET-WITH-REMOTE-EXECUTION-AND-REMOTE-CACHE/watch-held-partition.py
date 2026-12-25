"""👀️ Waits until the named partition of a worker is no longer held, then runs the repository-partitions collector there once. Every ten minutes: a dry run; the real run follows as soon as the dry run lists the partition as rebuildable. Exits after that run, when the worker's free space falls below the alarm (code 3), or after the given hours. Usage: python3 watch-held-partition.py <worker> <partition> [alarm GiB] [hours]"""
import json
import subprocess
import sys
import time

WORKER, PARTITION = sys.argv[1], sys.argv[2]
ALARM, HOURS = float(sys.argv[3]) if len(sys.argv) > 3 else 5.0, float(sys.argv[4]) if len(sys.argv) > 4 else 12.0


def repo(*arguments):
    output = subprocess.run(["repo", *arguments, "--json", "--language=en"], capture_output=True, text=True, timeout=1200).stdout
    start = output.find("{")
    return json.JSONDecoder().raw_decode(output[start:])[0] if start >= 0 else {}


def walk(value):
    if isinstance(value, dict):
        yield value
        value = list(value.values())
    if isinstance(value, list):
        for item in value:
            yield from walk(item)


def free_gib():
    for row in walk(repo("fleet", "status", "--section=hosts")):
        if row.get("origin") == WORKER and row.get("diskFreeBytes") is not None:
            return row["diskFreeBytes"] / 2**30
    return None


def collect(*extra):
    return repo("fleet", "collect", WORKER, "--what=repository-partitions", "--wait=900", *extra)


end = time.time() + HOURS * 3600
while time.time() < end:
    try:
        free = free_gib()
        if free is not None and free < ALARM:
            print(f"ALARM {WORKER} has {free:.1f} GiB free", flush=True)
            sys.exit(3)
        listed = [row for row in walk(collect("--dry-run")) if row.get("path") == PARTITION and row.get("reason") == "partition-rebuildable"]
        print(time.strftime("%H:%M"), "free", None if free is None else round(free, 1), "rebuildable" if listed else "held or unanswered", flush=True)
        if listed:
            print(json.dumps([row for row in walk(collect()) if row.get("class") == "repository-partitions"], ensure_ascii=False)[:1500])
            print("free after", free_gib())
            sys.exit(0)
    except (subprocess.TimeoutExpired, ValueError, OSError) as error:
        print(time.strftime("%H:%M"), type(error).__name__, flush=True)
    time.sleep(600)
print("gave up: still held")
