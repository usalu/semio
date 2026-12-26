"""🧫️ Runs the unit tests of the merged plugins that need no unknown package, from one copy of .cache/fleet-view-tests, the closed view with seven refreshed plugin lock files (unit.digest): python3 fleet-unit-run.py <lanes> [plan]. Reads unit-tests.json of fleet-unit-tests.py, groups the crates by workspace in the order of the plugins, at most 20 a request, and appends one line a crate to unit-results.tsv. Workspaces named in unit-skip.txt are left out. Cargo stops at the first failing test program, so the crates behind it are sent again without it."""
import json, os, queue, re, subprocess, sys, threading, time

T = os.path.dirname(os.path.abspath(__file__))
G = f"{T}/🗑️generated/fleet"
R = os.path.abspath(T + "/../../../../../../..")
OUT = f"{G}/unit-results.tsv"
SKIP = open(f"{G}/unit-skip.txt", encoding="utf8").read().split("\n") if os.path.exists(f"{G}/unit-skip.txt") else []
ORDER = ["forms", "lowpoly", "playbook", "trinity", "layout", "cad", "wfc", "remodel", "raster", "gis", "shooting"]
rows = [row for row in json.load(open(f"{G}/unit-tests.json", encoding="utf8")) if (row["shared"] and not row["dev"]) or row["news"] == []]
rows.sort(key=lambda row: ORDER.index(row["plugin"]))
done = {line.split("\t")[1] for line in open(OUT, encoding="utf8")} if os.path.exists(OUT) else set()
groups = {}
for row in rows:
    if row["crate"] not in done:
        home = ("🌎️hub" if "hub" in row["shared"] else ".") if row["shared"] and not row["dev"] else row["own"]
        if home in SKIP:
            continue
        groups.setdefault((row["plugin"], home), []).append(row["crate"])
plan = [(plugin, home, crates[at : at + 20]) for (plugin, home), crates in groups.items() for at in range(0, len(crates), 20)]
if "plan" in sys.argv:
    count = {row["crate"]: row["tests"] for row in rows}
    for plugin, home, crates in plan:
        print(f"{plugin:9} {len(crates):3} crates {sum(count[name] for name in crates):5} tests  {home[-70:]}")
    print(len(plan), "requests,", sum(len(crates) for *_, crates in plan), "crates")
    sys.exit()
FOLDER = ".cache/fleet-view-tests"
work, lock = queue.Queue(), threading.Lock()
for entry in plan:
    work.put(entry)


def note(plugin, crate, verdict, detail, worker):
    with lock, open(OUT, "a", encoding="utf8") as file:
        file.write("\t".join([plugin, crate, verdict, detail, worker, time.strftime("%H:%M")]) + "\n")


def source():
    kept = f"{G}/unit.digest"
    return open(kept).read().strip() if os.path.exists(kept) else FOLDER


def judged(text):
    names = [hit[1] or hit[2] for hit in re.finditer(r"(?m)^ +(?:Running .*?/([a-z0-9_]+)-[0-9a-f]+\)|Doc-tests ([a-z0-9_]+))$", text)]
    blocks = re.split(r"(?m)^running \d+ tests?$", text)[1:]
    seen = {}
    for name, block in zip(names, blocks):
        sums = re.search(r"test result: \w+\. (\d+) passed; (\d+) failed", block)
        before = seen.get(name, [0, 0, []])
        if sums:
            seen[name] = [before[0] + int(sums[1]), before[1] + int(sums[2]), before[2] + re.findall(r"(?m)^test (\S+) .*FAILED$", block)]
    return seen


def run(plugin, home, crates):
    while crates:
        name = f"unit-{plugin}-{time.strftime('%H%M%S')}"
        log, folder = f"{G}/{name}.log", f".cache/f/remote-operations/day/{name}"
        words = ["cargo", "carried", f"--source={source()}", "--action=test", "--configuration=prototype", "--parallelism=4", f"--packages={','.join(crates)}", f"--output={folder}", home]
        subprocess.run([sys.executable, T + "/fleet-try.py", log, "150", *words], cwd=R, stdout=subprocess.DEVNULL)
        sent = re.findall(r"source: sent.*--source=([0-9a-f]{64})", open(log, encoding="utf8", errors="replace").read()) if os.path.exists(log) else []
        if sent:
            open(f"{G}/unit.digest", "w").write(sent[-1])
        path = f"{R}/{folder}/cargo.log"
        if not os.path.exists(path):
            for crate in crates:
                note(plugin, crate, "NO RESULT", name, "-")
            return
        text = open(path, encoding="utf8", errors="replace").read()
        worker = (re.findall(r"finished on (g1-\S+)", open(log, encoding="utf8", errors="replace").read()) or ["-"])[-1]
        seen = judged(text)
        broken = set(re.findall(r"could not compile `(\S+?)`", text))
        left, own = [], {crate.replace("-", "_") for crate in crates}
        for program, (good, bad, failed) in seen.items():
            if program not in own:
                note(plugin, f"{program} (test program)", "FAILED" if bad else "passed", f"{good} passed, {bad} failed {' '.join(failed)}".strip(), worker)
        for crate in crates:
            found = seen.get(crate.replace("-", "_"))
            if found:
                note(plugin, crate, "passed" if not found[1] else "FAILED", f"{found[0]} passed, {found[1]} failed {' '.join(found[2])}".strip(), worker)
            elif broken:
                note(plugin, crate, "DOES NOT COMPILE" if crate in broken else "BLOCKED", f"{name}: {' '.join(sorted(broken))}", worker)
            else:
                left.append(crate)
        if left == crates:
            for crate in crates:
                note(plugin, crate, "REFUSED", name, worker)
            return
        crates = left


def lane():
    while True:
        try:
            entry = work.get_nowait()
        except queue.Empty:
            return
        run(*entry)
        time.sleep(1)


lanes = [threading.Thread(target=lane) for _ in range(int(sys.argv[1]))]
for one in lanes:
    one.start()
    time.sleep(20)
for one in lanes:
    one.join()
