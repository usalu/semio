"""🛰️ Runs a `repo fleet run` command for the agents of this ticket: at most two at a time, each on its own worker, and tries again on the next worker when a run was refused before it started.

Usage: python3 one-fleet-run.py [--minutes=<n>] [--seconds=<n>] test-file --json -- <files>
       python3 one-fleet-run.py [--minutes=<n>] [--seconds=<n>] cargo check --json -- <workspace folder>
       python3 one-fleet-run.py --self-test
Exit code: 0 or 1 only for a verdict of a worker (finished, or failed on the worker); 2 when no worker gave one within the time.
"""
import fcntl, json, os, re, subprocess, sys, tempfile, time

WORKERS = ("g1-m20", "g1-m11", "g1-m18", "g1-m13", "g1-m15", "g1-m07", "g1-m14", "g1-m06", "g1-m10", "g1-m08", "g1-m03", "g1-server")
SLOTS = 2
STORE = "/Volumes/semio-store"
FINISHED = re.compile(r"^(test-file|cargo check) finished on \S+ in \d+ s\.", re.M)
FAILED = re.compile(r"the operation .+ ended with status \d+:|Could not verify the test result")
USAGE = re.compile(r"usage: repo fleet run|refused-argument|refused-operation")
REASON = re.compile(r"no ready checkout candidate|no worker could take|HTTP 507|declined|infrastructure|no live replica cut|promotion-in-flight|does not answer|deadline")


def judge(code, output):
    """⚖️ A verdict only with positive evidence that the worker ended the operation; a crash of the front door (exit 1), a pending promotion (exit 75) or any refusal is none."""
    if (code == 0 and FINISHED.search(output)) or (code == 1 and FAILED.search(output)):
        return "verdict"
    return "usage" if USAGE.search(output) else "none"


def ready_workers(capability):
    """🩺️ The workers whose readiness record in the store is ready and does not withhold the capability; all of them when the store cannot say."""
    found = []
    for name in WORKERS:
        try:
            with open(os.path.join(STORE, "v1", "origins", name, "ready.json"), encoding="utf-8") as record:
                state = json.load(record)
        except (OSError, ValueError):
            continue
        if state.get("ready") and capability not in ((state.get("degraded") or {}).get("capabilitiesWithheld") or []) and time.time() - state.get("updatedMs", 0) / 1000 < 600:
            found.append(name)
    return found


if sys.argv[1:] == ["--self-test"]:
    cases = ((0, "cargo check finished on g1-m07 in 41 s.", "verdict"), (1, "the operation cargo check ended with status 101: error", "verdict"),
             (1, "error: [implementation] The pinned partition of this command holds no kernel", "none"), (75, "promotion-in-flight", "none"),
             (2, "Fleet execution infrastructure failed. 14 No other machine can take the action", "none"), (2, "no live replica cut for g1-m20", "none"),
             (1, "the operation cargo check ended with status lock: stale", "none"), (1, "error: usage: repo fleet run --on <worker|any>", "usage"), (0, "", "none"))
    wrong = [case for case in cases if judge(case[0], case[1]) != case[2]]
    print(f"{len(cases) - len(wrong)} passed, {len(wrong)} failed", *wrong, sep="\n")
    raise SystemExit(bool(wrong))

arguments, limits = sys.argv[1:], {"minutes": 90, "seconds": 1800}
while arguments and (option := re.fullmatch(r"--(minutes|seconds)=(\d+)", arguments[0])):
    limits[option[1]] = int(option[2])
    arguments.pop(0)
deadline = time.time() + 60 * limits["minutes"]


def take(names):
    while time.time() < deadline:
        for name in names:
            lock = open(os.path.join(tempfile.gettempdir(), f"semio-procedural-fleet-{name}.lock"), "w")
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                return name, lock
            except BlockingIOError:
                lock.close()
        time.sleep(5 + os.getpid() % 5)
    raise SystemExit(2)


_, slot = take([f"slot-{index}" for index in range(SLOTS)])
capability = "cargo" if arguments[0] == "cargo" else "test"
turn = os.getpid()
while time.time() < deadline:
    candidates = ready_workers(capability)
    if not candidates:
        print(f"[one-fleet-run] {time.strftime('%T')} no worker is ready with the capability {capability}, waiting", flush=True)
        time.sleep(60)
        continue
    turn += 1
    worker, held = take(candidates[turn % len(candidates):] + candidates[:turn % len(candidates)])
    run = subprocess.run(["repo", "fleet", "run", f"--on={worker}", f"--seconds={limits['seconds']}", *arguments], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace", env={**os.environ, "SEMIO_LANGUAGE": "en"})
    held.close()
    outcome = judge(run.returncode, run.stdout)
    if outcome != "none":
        print(run.stdout, flush=True)
        print(f"[one-fleet-run] {time.strftime('%T')} worker {worker} exit {run.returncode} {outcome}", flush=True)
        raise SystemExit(run.returncode if outcome == "verdict" else 2)
    reason = next((line for line in run.stdout.splitlines() if REASON.search(line)), run.stdout.strip().splitlines()[-1] if run.stdout.strip() else "no output")
    print(f"[one-fleet-run] {time.strftime('%T')} {worker} gave no verdict (exit {run.returncode}): {reason[:220]}", flush=True)
    time.sleep(60 if "HTTP 507" in run.stdout or turn % len(candidates) == 0 else 5)
print("[one-fleet-run] NO VERDICT within the time", flush=True)
raise SystemExit(2)
