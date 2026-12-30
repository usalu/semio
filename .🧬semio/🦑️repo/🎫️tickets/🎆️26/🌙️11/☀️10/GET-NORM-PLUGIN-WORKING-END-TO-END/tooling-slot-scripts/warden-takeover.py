"""🛡️ Replaces the warden that cannot hand over: ends exactly that process, starts one from the live source in observe mode, restores the mode after the watch. Without --go it only checks."""
import json, os, pathlib, signal, subprocess, sys, time

PID, STARTED, TAIL = 15030, "Sun Dec 20 14:55:16 2026", "--handover 12359"
WATCH_SECONDS, START_SECONDS, FRESH_SECONDS = 600, 20, 15
ROOT = pathlib.Path("/Users/ueli/Documents/semio")
CAPACITY = pathlib.Path.home() / "Library/Caches/semio/host-capacity"
WARDEN = CAPACITY / "warden"
MODE = WARDEN / "mode"
LOOP = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts"
ENSURE = 'const {ensureHostWardenV1}=await import(process.cwd()+"/' + LOOP + '");console.log(JSON.stringify(ensureHostWardenV1({memoise:false})));process.exit(0)'


def say(*parts):
    print(time.strftime("%H:%M:%S"), *parts, flush=True)


def read(path):
    try:
        return json.loads(path.read_text("utf-8"))
    except (OSError, ValueError):
        return None


def command(pid):
    return subprocess.run(["ps", "-ww", "-o", "command=", "-p", str(pid)], capture_output=True).stdout.decode("utf-8", "replace").strip()


def grants():
    rows = [read(path) for path in (CAPACITY / "grants").glob("*.json")]
    live = [row for row in rows if row and command(row["pid"])]
    return len(live), sum(row["reservedMegabytes"] for row in live)


def successor():
    lock, state = read(WARDEN / "lock.json"), read(WARDEN / "state.json")
    if not lock or not state or lock["pid"] == PID or state["pid"] != lock["pid"]:
        return None
    age = time.time() - state["atMs"] / 1000
    return state if age < FRESH_SECONDS and "host-capacity" in command(lock["pid"]) else None


def start():
    bun = next(pathlib.Path.home().glob("Library/Caches/semio/runtimes/bun/90987a*/bun"))
    result = subprocess.run([str(bun), "-e", ENSURE], cwd=ROOT, capture_output=True, timeout=60, env={key: value for key, value in os.environ.items() if not key.startswith("SEMIO_") and key != "NODE_ENV"})
    say("ensure:", result.stdout.decode("utf-8", "replace").strip() or result.stderr.decode("utf-8", "replace")[-800:])


def would_cancel(since):
    try:
        lines = (WARDEN / "alarms.jsonl").read_text("utf-8").splitlines()
    except OSError:
        return []
    rows = [json.loads(line) for line in lines if line.startswith("{") and line.endswith("}")]
    return [row for row in rows if row.get("atMs", 0) >= since and row.get("action") == "cancel"]


def main():
    lock, found = read(WARDEN / "lock.json"), command(PID)
    if not lock or lock["pid"] != PID or lock["start"] != STARTED or not found.endswith(TAIL) or "host-capacity" not in found:
        sys.exit(f"abort: warden {PID} is not the expected process (lock {lock}, command {found[-200:]!r})")
    before, previous = grants(), MODE.read_bytes() if MODE.exists() else None
    say("expected warden found; live grants", before, "mode file", previous)
    if "--go" not in sys.argv[1:]:
        return
    MODE.write_text("observe\n", "utf-8")
    since = int(time.time() * 1000)
    os.kill(PID, signal.SIGTERM)
    say("SIGTERM sent to", PID)
    deadline = time.time() + 10
    while command(PID) and time.time() < deadline:
        time.sleep(0.2)
    for attempt in (1, 2, 3):
        start()
        deadline = time.time() + START_SECONDS
        while not successor() and time.time() < deadline:
            time.sleep(1)
        if successor():
            break
        say(f"REPORT AT ONCE: no new warden with fresh state {START_SECONDS} s after start {attempt}")
    state = successor()
    if not state:
        sys.exit(f"FAILED: no warden runs; mode file left at observe, previous was {previous}")
    say("new warden pid", state["pid"], "code", state["code"], "mode", state["mode"], "grants in state", state.get("grants"), "live grants before", before, "now", grants())
    end = time.time() + WATCH_SECONDS
    while time.time() < end:
        time.sleep(15)
        if not successor():
            sys.exit("REPORT AT ONCE: the new warden stopped or its state is stale; mode file left at observe")
    cancels = would_cancel(since)
    if cancels:
        for row in cancels[:10]:
            say("would cancel:", json.dumps(row, ensure_ascii=False)[:600])
        sys.exit(f"REPORT: {len(cancels)} cancel decisions in observe mode; mode file left at observe")
    if previous is None:
        MODE.unlink(missing_ok=True)
    else:
        MODE.write_bytes(previous)
    time.sleep(20)
    state = successor()
    say("mode restored; warden", state and (state["pid"], state["mode"], state.get("grants")))


main()
