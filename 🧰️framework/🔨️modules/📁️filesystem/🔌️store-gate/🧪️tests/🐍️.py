#!/usr/bin/env python3
"""🔌️ Independent oracle of the store gate. It shares no code with `../🟦️.ts`: it classifies the root of every case of the language-agnostic fixture with the standard library only (`stat`, then a listing in a thread that is given up on after the deadline, as the probe thread does), replays the fake-clock timeline and checks that the consumer column follows from the access.

usage: python3 -I 🐍️.py   exit 0 when every vector agrees, 1 on any mismatch
Python 3.9 compatible."""
import json, os, sys, tempfile, threading

HERE = os.path.dirname(os.path.abspath(__file__))
FIXTURE = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf8"))
SCHEMA = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))
ACCESS = SCHEMA["definitions"]["Access"]["enum"]
TEXTS = SCHEMA["definitions"]["Texts"]["const"]
failures = []


def classify(root, listing_blocks, stat_blocks, deadline):
    """The access of a root: missing without a directory, ok when the listing returns, waiting-for-consent when the stat answered and the listing did not, stalled when not even the stat did."""
    state = {"statted": False, "done": None}

    def work():
        if stat_blocks:
            threading.Event().wait()
        if not os.path.isdir(root):
            state["done"] = "missing"
            return
        state["statted"] = True
        if listing_blocks:
            threading.Event().wait()
        try:
            os.listdir(root)
            state["done"] = "ok"
        except PermissionError:
            state["done"] = "denied"
        except OSError:
            state["done"] = "missing"

    thread = threading.Thread(target=work, daemon=True)
    thread.start()
    thread.join(deadline / 1000.0)
    if state["done"] is not None:
        return state["done"]
    return "waiting-for-consent" if state["statted"] else "stalled"


def expect(name, got, want):
    if got != want:
        failures.append("%s: got %r, want %r" % (name, got, want))


with open(os.path.join(HERE, "replicas.json"), encoding="utf8") as source:
    for case in json.load(source):
        candidates = [store for store in ("primary", "secondary") if case[store] == "ready"]
        expect("ready replica " + repr(case), next(iter(candidates), None), case["selected"])


def plan_observation(case):
    from queue import Empty, Queue
    from time import sleep
    steps = Queue()
    release = threading.Event()

    def plan():
        for _ in range(case["advances"]):
            sleep(0.03)
            steps.put("advanced")
        if case["blocked"]:
            release.wait()
        steps.put("finished")

    planner = threading.Thread(target=plan)
    planner.start()
    try:
        while steps.get(timeout=0.1) == "advanced":
            pass
        return True
    except Empty:
        return False
    finally:
        release.set()
        planner.join()


with open(os.path.join(HERE, "plan.json"), encoding="utf8") as source:
    for case in json.load(source):
        expect("read-only plan " + repr(case), plan_observation(case), case["completed"])


with tempfile.TemporaryDirectory() as directory:
    for row in FIXTURE["cases"]:
        root = directory if row["root"] == "directory" else os.path.join(directory, "none")
        got = classify(root, row["worker"] == "blocks-after-stat", row["worker"] == "blocks-at-stat", FIXTURE["probeDeadlineMilliseconds"])
        expect(row["name"] + " access", got, row["access"])
        expect(row["name"] + " access is declared", row["access"] in ACCESS, True)
        expect(row["name"] + " has a text", row["text"], row["access"] != "ok")
        if row["access"] != "ok":
            expect(row["name"] + " english text", len(TEXTS["en"][row["access"]]) > 0, True)
            expect(row["name"] + " german text", TEXTS["de"][row["access"]] != TEXTS["en"][row["access"]], True)
        expect(row["name"] + " claims", row["consumers"]["claims"], "store" if row["access"] == "ok" else "local")
        expect(row["name"] + " journal", row["consumers"]["journal"], row["access"] == "ok")
        expect(row["name"] + " write", row["consumers"]["write"], "through" if row["access"] == "ok" else "refused")

policy = FIXTURE["policy"]
verdict = {"access": "unknown", "at": None}
started = 0
now = 0
probe = "ok"


def fresh():
    return verdict["at"] is not None and now - verdict["at"] < policy["verdictMilliseconds"]


def renew():
    global started
    if verdict["at"] is None or now - verdict["at"] >= policy["verdictMilliseconds"] * policy["renewShare"]:
        started += 1
        return True
    return False


pending = None
for step in FIXTURE["timeline"]["steps"]:
    now = step["at"]
    if "probe" in step:
        probe = step["probe"]
    if pending is not None:
        verdict = {"access": pending, "at": pending_at}
        pending = None
    if step["do"] == "settle":
        if not fresh():
            started += 1
            verdict = {"access": probe, "at": now}
        got = verdict["access"]
    else:
        if renew():
            pending, pending_at = probe, now
        got = verdict["access"] if fresh() else "unknown"
        if step["do"] == "open":
            got = got == "ok"
    expect("timeline at %s %s" % (now, step["do"]), got, step["expect"])
    if "probesStarted" in step:
        expect("timeline probes at %s" % now, started, step["probesStarted"])

for line in failures:
    sys.stderr.write(line + "\n")
sys.exit(1 if failures else 0)
