"""🚪️ Opens one worker for Cargo checks and compile units and guards it: every two seconds it reads the scheduler's operations on the hub; the first operation given to that worker that is neither a compile unit nor of the capability `cargo` closes the worker again. It also closes it at the given time and whenever this program ends, however it ends. Usage, from the checkout root: python3 -I open-for-cargo.py <worker> <until ISO local> <log>"""
import glob, json, os, signal, subprocess, sys, time

os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"
worker, until, log = sys.argv[1:4]
ENTRY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts"
BUN = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
OPERATIONS = ".cache/f/sidecars/build-scheduler.operations.json"


def say(*words):
    line = " ".join([time.strftime("%Y-%m-%dT%H:%M:%S"), *map(str, words)])
    print(line, flush=True)
    with open(log, "a") as out:
        out.write(line + "\n")


def drain(*words):
    run = subprocess.run([BUN, ENTRY, "drain", *words, "--language=en"], capture_output=True, text=True, timeout=60)
    say(run.returncode, (run.stdout + run.stderr).strip().split("\n")[-1][:220])
    return run.returncode == 0


def allowed(row):
    names = {(entry["name"], entry["value"]) for entry in row["platform"]}
    capability = {value for name, value in names if name == "semio-operation"}
    return "semio-need-class" not in {name for name, _ in names} and (capability == {"cargo"} or not capability and ("semio-checkout-test", "1") not in names)


def leave(number, _):
    raise SystemExit(f"signal {number}")


for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
    signal.signal(number, leave)
seen, why = set(), "the guard ended"
try:
    if not drain("clear", worker):
        raise SystemExit("not opened")
    while time.strftime("%Y-%m-%dT%H:%M") < until:
        try:
            rows = json.load(open(OPERATIONS))["operations"]
        except (OSError, ValueError):
            rows = []
        for row in rows:
            key = (row["id"], row["attempt"])
            if (row.get("worker") or {}).get("origin") == worker and key not in seen:
                seen.add(key)
                kind = {entry["name"]: entry["value"] for entry in row["platform"]}
                say("job", row["id"], "from", row.get("requester"), "operation", kind.get("semio-operation", "-"), "class", kind.get("semio-need-class", "-"), "MB", row.get("peakMegabytes"))
                if not allowed(row):
                    why = f"a job that is neither cargo nor a compile unit came: {row['id']} from {row.get('requester')}"
                    raise SystemExit(why)
        time.sleep(2)
    why = "the agreed end"
finally:
    for _ in range(5):
        if drain("set", worker, "--reason=open only for Cargo checks of norm; closed again: " + why, "--for=48h", "--by=remote-cache-exec"):
            say("CLOSED", worker, why)
            break
        time.sleep(3)
