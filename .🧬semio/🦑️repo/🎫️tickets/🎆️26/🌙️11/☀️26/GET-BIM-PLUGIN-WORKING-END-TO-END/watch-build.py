"""👀️ Watches a long run of ours: the process exists, its log grows or its compilers use the processor, and our requests stand in the capacity gate.
Also ends when the log shows a lock mismatch or a retried snapshot (exit 4) and when the unit counter of the build stands for STANDING seconds (exit 3).
Prioritizes our own waiting requests at once (`repo scheduler prioritize <key>`), never another's. Ends with the run (exit 0), or when nothing progressed for STALL seconds (exit 2).
usage: python3 -I watch-build.py PID LOG_GLOB WATCH_LOG [STALL] [STANDING]"""
import glob, os, re, subprocess, sys, time

pid, pattern, record = int(sys.argv[1]), sys.argv[2], sys.argv[3]
stall = int(sys.argv[4]) if len(sys.argv) > 4 else 600
repository = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))

def table():
    rows = {}
    for line in subprocess.run(["ps", "-axo", "pid=,ppid=,time=,command="], capture_output=True, text=True, errors="replace").stdout.splitlines():
        fields = line.split(None, 3)
        if len(fields) == 4:
            minutes, _, seconds = fields[2].rpartition(":")
            rows[int(fields[0])] = (int(fields[1]), int(minutes or 0) * 60 + float(seconds), fields[3])
    return rows

def family(rows):
    found = {pid} if pid in rows else set()
    while True:
        more = {child for child, row in rows.items() if row[0] in found} - found
        if not more:
            return found
        found |= more

def say(text):
    with open(record, "a", encoding="utf-8") as handle:
        handle.write(time.strftime("%T ") + text + "\n")

standing = int(sys.argv[5]) if len(sys.argv) > 5 else 900
bad = re.compile(r"Captured Cargo lock mismatch|Retrying the snapshot|cannot update the lock file|compiler broker admission failed|broker closed")
# What earlier runs left in their logs is not news.
read, units, counted = {path: os.path.getsize(path) for path in glob.glob(pattern)}, None, time.time()

def news(log):
    """📰️ What the log has gained since the last look."""
    with open(log, "rb") as handle:
        handle.seek(read.get(log, 0))
        data = handle.read()
    read[log] = read.get(log, 0) + len(data)
    return data.decode("utf-8", "replace")

seen, moved, raised = None, time.time(), set()
while True:
    rows = table()
    ours = family(rows)
    if not ours:
        say("the process is gone")
        sys.exit(0)
    gate = subprocess.run(["repo", "capacity", "status"], cwd=repository, capture_output=True, text=True, errors="replace")
    waiting = [(key, int(age), int(owner)) for key, age, owner in re.findall(r"\[capacity\]\s+waiting (\S+) .*?since (\d+)s, pid (\d+)", gate.stdout + gate.stderr) if int(owner) in ours]
    for key, age, owner in waiting:
        if key not in raised:
            done = subprocess.run(["repo", "scheduler", "prioritize", key], cwd=repository, capture_output=True, text=True, errors="replace")
            say(f"prioritized {key} (pid {owner}, waiting {age} s): exit {done.returncode}")
            raised.add(key)
    logs = glob.glob(pattern)
    log = max(logs, key=os.path.getmtime) if logs else None
    size = os.path.getsize(log) if log else 0
    busy = sum(rows[each][1] for each in ours if any(tool in rows[each][2] for tool in ("rustc", "wasm-component-ld", "rust-lld", "snapshot-take", "bun ", "python")))
    state = (log, size, int(busy // 5))
    text = news(log) if log else ""
    found = bad.search(text)
    if found:
        line = text[text.rfind("\n", 0, found.start()) + 1:].split("\n")[0]
        say("BAD LOG LINE: " + line[:300])
        sys.exit(4)
    counter = re.findall(r"\[native-build\] (\d+) unit\(s\) processed, (\d+) reused, (\d+) running", text)
    if counter and counter[-1][:2] != (units or (None, None))[:2]:
        counted = time.time()
    if counter:
        units = counter[-1]
    if units:
        say(f"units {units[0]} processed, {units[1]} reused, {units[2]} running, standing {int(time.time() - counted)} s")
        if time.time() - counted > standing:
            say("UNIT COUNT STANDING")
            sys.exit(3)
    if state != seen:
        seen, moved = state, time.time()
    say(f"processes {len(ours)}, log {os.path.basename(log) if log else 'none'} {size} bytes, processor {busy:.0f} s, waiting in the gate {[(key[:8], age) for key, age, _ in waiting]}, still {int(time.time() - moved)} s")
    if time.time() - moved > stall:
        say("STALLED")
        sys.exit(2)
    time.sleep(60)
