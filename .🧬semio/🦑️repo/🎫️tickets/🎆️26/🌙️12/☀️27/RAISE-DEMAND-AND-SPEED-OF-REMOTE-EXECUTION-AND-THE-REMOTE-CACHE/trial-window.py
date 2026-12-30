"""🧪️ The window for one trial job on one worker, step by step, run on the hub from the checkout root: `save <file>` keeps every drain mark; `close <keep>` closes every open worker but one for 20 minutes; `check <keep>` reads back from the scheduler that every other worker takes nothing; `lift` takes back the class mark `test-file` only; `hold` sets it again; `open <file>` takes back exactly the marks `close` set; `compare <file>` shows what differs from before; `jobs <worker> <HH:MM:SS>` names what the scheduler gave a worker since then."""
import glob, json, os, re, subprocess, sys, time, urllib.request
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"

MARKS = ".cache/f/sidecars/build-scheduler.drain.json"
ENTRY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts"
BUN = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
BY, WHY = "remote-cache-exec", "trial window of fast-landings, a few minutes"
rows = lambda: {row["origin"]: row for row in json.load(open(MARKS))["rows"] if row["untilMs"] > time.time() * 1000}


def drain(*words):
    out = subprocess.run([BUN, ENTRY, "drain", *words, "--language=en"], capture_output=True, text=True)
    print(time.strftime("%H:%M:%S"), " ".join(words)[:90], "->", (out.stdout + out.stderr).strip().split("\n")[0][:160])
    return out.returncode


def workers():
    status = json.loads(subprocess.run(["repo", "remote-execution", "status", "--language", "en"], capture_output=True, text=True).stdout)
    return {(row.get("origin") or row.get("name")): row for row in status["server"]["workers"]}


step, rest = sys.argv[1], sys.argv[2:]
if step == "save":
    json.dump(rows(), open(rest[0], "x"), ensure_ascii=False, indent=1)
    print(len(rows()), "marks kept;", "registered and open:", sorted(name for name in workers() if name not in rows()))
elif step == "close":
    for name in sorted(workers()):
        if name != rest[0] and name not in rows() and re.fullmatch(r"g1-(m\d+|server)", name):
            drain("set", name, f"--reason={WHY}", "--for=20m", f"--by={BY}")
elif step == "check":
    time.sleep(4)
    held = rows()
    found = workers()
    wrong = [name for name, row in found.items() if name != rest[0] and not (row.get("draining") is True or name in held)]
    print(time.strftime("%H:%M:%S"), {name: ("mark" if name in held else "") + (" draining" if row.get("draining") else "") for name, row in found.items()})
    print("ALL OTHERS CLOSED" if not wrong and rest[0] in found and rest[0] not in held else f"STOP: {wrong or 'the kept worker is missing or marked'}")
elif step == "lift":
    drain("clear", "all", "--only=test-file")
elif step == "hold":
    drain("set", "all", "--only=test-file", "--reason=a test copy published its tools on a worker; until test-copies-never-publish-stage is live and proven", f"--until={rest[0]}", f"--by={BY}")
    print("held:", sorted(name for name in rows() if name.startswith("class.")))
elif step == "open":
    before = json.load(open(rest[0]))
    for name, row in rows().items():
        if name not in before and row["reason"] == WHY and row["setBy"] == BY:
            drain("clear", name)
elif step == "compare":
    before, now = json.load(open(rest[0])), rows()
    print("differs:", {name: (before.get(name), now.get(name)) for name in sorted(set(before) | set(now)) if before.get(name) != now.get(name)})
elif step == "jobs":
    today = time.strftime("%Y-%m-%d ")
    since = time.gmtime(time.mktime(time.strptime(today + rest[1], "%Y-%m-%d %H:%M:%S")))
    mark = time.strftime("%Y-%m-%dT%H:%M:%S", since)
    for line in open(".cache/f/sidecars/build-scheduler.log", errors="replace"):
        if line[:19] >= mark and rest[0] in line:
            print(line.rstrip()[:260])
