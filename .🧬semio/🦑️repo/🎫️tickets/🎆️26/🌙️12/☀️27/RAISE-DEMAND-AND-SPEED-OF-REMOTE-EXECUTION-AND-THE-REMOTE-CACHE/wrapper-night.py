"""🌙️ The night run of the unit-cache test files that run the wrapper (room-is-judged-at-the-units-size-stage): at most four files per portion in the light line, red ones at once on live's text on the red-check stage, compared by test name and message. Writes `wrapper-night.tsv` and the section "Night run" of the papers beside this script; logs below `🗑️generated/wrapper-night`. It can be ended and started again: verdicts are kept in `state.json` there, and a file that was red on the stage without a live run gets only that run. No portion starts while `wrapper-night.pause` lies beside this script, below 28 GiB free, or (stop) above a load of 80 or below 25 GiB.
Usage: python3 -I wrapper-night.py [--list]"""
import glob, json, os, re, shutil, subprocess, sys, time

ROOT = os.path.expanduser("~/Documents/semio")
HERE = os.path.dirname(os.path.abspath(__file__))
TICKETS = os.path.dirname(HERE)
LIGHT = os.path.join(TICKETS, "FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/parallel-stage-test.sh")
SUM = os.path.join(TICKETS, "FAST-LANDINGS-AND-TESTS/stage-sum.py")
STAGE = "room-is-judged-at-the-units-size-stage"
LIVE = "room-is-judged-at-the-units-size-red-CHECK-ONLY-stage"
LIBRARY = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/"
CACHE = LIBRARY + "⚡️caching/🦀️cargo/🗃️unit-cache/"
SCHEDULER = os.path.normpath(LIBRARY + "🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts")
LOGS = os.path.join(HERE, "🗑️generated/wrapper-night")
TABLE = os.path.join(HERE, "wrapper-night.tsv")
PAPERS = os.path.join(HERE, "room-is-judged-papers-2026-12-30.md")
FIRST = ["📮️registry", "🆔️metadata", "📸️snapshot-roots", "🔭️cutoff", "🔁️churn"]
WRAPPER = re.compile(r"wrapRustcV1|UNIT_CACHE_SCRIPT_V1|unit-cache/📜️|\.\./📜️(?:script|core|local)\.ts|\.\./\.\./📜️(?:script|core)|🏁️entry|RUSTC_WRAPPER")


def say(*words):
    print(time.strftime("%H:%M:%S"), *words, flush=True)


def read(path):
    try:
        with open(path, encoding="utf8", errors="replace") as handle:
            return handle.read()
    except OSError:
        return ""


def short(path):
    return path.replace(CACHE, "").replace("/🟦️.ts", "")


def files():
    """The wrapper test files without a result on the present text (main and leaks passed in the slot, the offer test in the light line), the five old reds first."""
    found = []
    for folder, _, names in os.walk(os.path.join(ROOT, CACHE)):
        for name in names:
            path = os.path.relpath(os.path.join(folder, name), ROOT)
            if "🧪️tests" in path and (name == "🟦️.ts" or name.endswith(".test.ts")) and WRAPPER.search(read(os.path.join(ROOT, path))):
                found.append(path)
    done = (CACHE + "🧪️tests/🟦️.ts", CACHE + "🧪️tests/🕵️leaks/🟦️.ts", CACHE + "🧪️tests/🚪️offer/🟦️.ts")
    rank = lambda path: next((at for at, name in enumerate(FIRST) if name + "/" in path), len(FIRST))
    return sorted((path for path in found if path not in done), key=lambda path: (rank(path), path))


def reaches(path):
    """Whether the test file loads the scheduler through static imports: only such a file is owed again after the join."""
    seen, todo = {path}, [path]
    while todo:
        here = todo.pop()
        for target in re.findall(r"""(?:^\s*(?:import|export)\b[^;"'()]*?\bfrom\s*|^\s*import\s+)["'](\.{1,2}/[^"']+\.(?:ts|mjs|js))["']""", read(os.path.join(ROOT, here)), re.M):
            target = os.path.normpath(os.path.join(os.path.dirname(here), target))
            if target == SCHEDULER:
                return True
            if target not in seen:
                seen.add(target)
                todo.append(target)
    return False


def line_runs():
    """The runs waiting for a light turn: the line entry, how long its process lives and the stage it names."""
    found = []
    for entry in glob.glob(os.path.expanduser("~/.local/share/semio/light-turns/line/*")):
        name = os.path.basename(entry)
        answer = subprocess.run(["ps", "-o", "etime=", "-o", "command=", "-p", name.rsplit("-", 1)[-1]], capture_output=True, text=True, errors="replace").stdout.split(None, 1)
        if len(answer) < 2:
            continue
        parts = [int(value) for value in re.split("[-:]", answer[0])]
        seconds = sum(value * unit for value, unit in zip(reversed(parts), (1, 60, 3600, 86400)))
        stage = re.search(r"parallel-stage-test\.sh ([A-Za-z0-9._-]+)", answer[1])
        found.append((name, seconds, stage.group(1) if stage else ""))
    return found


def parsed(log):
    """The stage results of an earlier log of this script, from the folder it names."""
    folder = re.search(r"logs (\S+/parallel\.\w+)", read(log))
    results = {}
    for entry in glob.glob(folder.group(1) + "/*.line") if folder else []:
        head = re.match(r"\[check\] exit (\d+), (.*?)(🧰️\S+\.ts)", read(entry).split("\n")[0])
        if head:
            output = read(entry[:-5] + ".log")
            results[head.group(3)] = (int(head.group(1)), " ".join(head.group(2).split()), failures(entry[:-5] + ".log"), "confining sandbox" in output)
    return results


def clear_to_start():
    """Waits while the hub stage waits in the line or a run with a place in the order file has waited for over ten minutes; False on a load above 80 or under 20 GiB free."""
    told = 0
    while True:
        load, free = os.getloadavg()[0], shutil.disk_usage("/System/Volumes/Data").free / 2**30
        if load > 80 or free < 25:
            say(f"STOP: load {load:.0f}, {free:.0f} GiB free")
            return False
        runs = line_runs()
        ahead = [stage for _, _, stage in runs if stage.startswith("hub-executes-nothing-for-others")]
        ahead += [stage for name, seconds, stage in runs if name.startswith("00000-") and seconds > 600 and not stage.startswith("room-is-judged")]
        ahead += ["the pause file"] if os.path.exists(os.path.join(HERE, "wrapper-night.pause")) else []
        ahead += [f"28 GiB free ({free:.0f} now)"] if free < 28 else []
        if not ahead:
            return True
        if time.time() - told > 600:
            say("waiting for", ", ".join(sorted(set(ahead))))
            told = time.time()
        time.sleep(30)


def failures(log):
    found, block = {}, []
    for line in read(log).split("\n"):
        match = re.match(r"\(fail\) (.*?)(?: \[[\d.]+ms\])?$", line)
        if match:
            kept = [item.strip() for item in block if re.match(r"\s*(error:|[A-Za-z]*Error:|Expected|Received|\^ this test timed out|[-+]\s+\")", item)]
            found[match.group(1)] = [re.sub(r"/[^\s\"']+|\d{3,}", "#", item)[:170] for item in kept[-5:]]
            block = []
        else:
            block.append(line)
    return found


def run(stage, portion, label):
    """One run of the light line; per file (exit, counts, failures, needs a sandbox), and the OFFICIAL line."""
    environment = {**os.environ, "BOUNDED_MEMORY": "1536", "PARALLEL": "1"}
    log = os.path.join(LOGS, label + ".log")
    with open(log, "w", encoding="utf8") as handle:
        child = subprocess.Popen(["sh", LIGHT, stage, *portion], cwd=ROOT, env=environment, stdout=handle, stderr=subprocess.STDOUT)
        try:
            status = child.wait()
        except BaseException:
            child.terminate()
            raise
    text = read(log)
    official = next((line for line in reversed(text.split("\n")) if line.startswith("OFFICIAL")), f"no OFFICIAL line, exit {status}")
    folder = re.search(r"logs (\S+/parallel\.\w+)", text)
    results = {}
    for entry in glob.glob(folder.group(1) + "/*.line") if folder else []:
        head = re.match(r"\[check\] exit (\d+), (.*?)(🧰️\S+\.ts)", read(entry).split("\n")[0])
        if head:
            output = read(entry[:-5] + ".log")
            results[head.group(3)] = (int(head.group(1)), " ".join(head.group(2).split()), failures(entry[:-5] + ".log"), "confining sandbox" in output)
    return results, official


def keep(rows, red):
    with open(os.path.join(LOGS, "state.json"), "w", encoding="utf8") as handle:
        json.dump({"rows": rows, "red": red}, handle, ensure_ascii=False)


def record(rows):
    with open(TABLE, "w", encoding="utf8") as handle:
        handle.write("file\tloads scheduler\tstage\tlive\tverdict\n" + "".join("\t".join(row) + "\n" for row in rows.values()))


def publish(rows, state):
    count = lambda word: [short(path) for path, row in rows.items() if row[4].startswith(word)]
    body = [f"## Night run of the wrapper files ({state}, {time.strftime('%H:%M')})", "", "Table with one line per file: `wrapper-night.tsv` (column `loads scheduler`: owed again after the join).", ""]
    for word, title in (("pass", "Pass on the stage"), ("same", "Red on stage and live with the same words"), ("STAGE ONLY", "Red on the stage alone or in other words"), ("sandbox", "Need a sandbox of their own (not judged)"), ("none", "No result")):
        found = count(word)
        body.append(f"- {title}: {len(found)}" + ("" if word == "pass" or not found else " (" + ", ".join(f"`{name}`" for name in found) + ")"))
    text = read(PAPERS)
    text = text.split("\n## Night run")[0].rstrip("\n")
    with open(PAPERS, "w", encoding="utf8") as handle:
        handle.write(text + "\n\n" + "\n".join(body) + "\n")


def main():
    every = files()
    reach = {path: "yes" if reaches(path) else "no" for path in every}
    if "--list" in sys.argv:
        for path in every:
            print(reach[path], short(path))
        print(len(every), "files,", sum(value == "yes" for value in reach.values()), "load the scheduler")
        return
    os.makedirs(LOGS, exist_ok=True)
    state = os.path.join(LOGS, "state.json")
    kept = json.loads(read(state) or '{"rows": {}, "red": {}}')
    rows, pending, again = {path: tuple(row) for path, row in kept["rows"].items()}, kept["red"], []
    logs = [log for log in glob.glob(os.path.join(LOGS, "p*.log")) if not log.endswith("-live.log")]
    number = max((int(os.path.basename(log)[1:3]) for log in logs), default=0)
    if not rows:
        for log in logs:
            for path, (status, counts, failed, sandbox) in parsed(log).items():
                rows[path] = (path, reach[path], counts, "", "pass" if status == 0 else "sandbox" if sandbox else "STAGE ONLY, live not run yet")
                if status != 0 and not sandbox:
                    pending[path] = [status, counts, failed]
    owed = list(pending)
    todo = [path for path in every if path not in rows]
    queue = [todo[at:at + 4] for at in range(0, len(todo), 4)]
    if owed:
        queue.insert(0, [])
    while queue:
        portion = queue.pop(0)
        if not clear_to_start():
            publish(rows, "STOPPED: load or disk")
            return
        number += bool(portion)
        total = subprocess.run(["python3", "-I", SUM, STAGE], capture_output=True, text=True).stdout.split(" ")[0][:12]
        say(f"portion {number}, {len(queue)} left, stage {total}:", ", ".join(map(short, portion or owed)))
        results, official = run(STAGE, portion, f"p{number:02d}") if portion else ({}, "live runs owed from before")
        say(official)
        red = []
        if not portion:
            red = owed
            results = {path: (*pending[path], False) for path in owed}
        for path in portion:
            if path not in results:
                if path in again or len(portion) == 1:
                    rows[path] = (path, reach[path], "no result", "", "none: " + official[:120])
                else:
                    again.append(path)
                    queue.append([path])
                continue
            status, counts, failed, sandbox = results[path]
            if status == 0:
                rows[path] = (path, reach[path], counts, "", "pass")
            elif sandbox:
                rows[path] = (path, reach[path], counts, "", "sandbox")
            else:
                red.append(path)
                pending[path] = [status, counts, failed]
                rows[path] = (path, reach[path], counts, "", "STAGE ONLY, live not run yet")
        keep(rows, pending)
        record(rows)
        publish(rows, "running")
        if red:
            if not clear_to_start():
                publish(rows, "STOPPED: load or disk")
                return
            live, official = run(LIVE, red, f"p{number:02d}-live")
            say(official)
            for path in red:
                status, counts, failed, _ = results[path]
                pending.pop(path, None)
                if path not in live:
                    rows[path] = (path, reach[path], counts, "no result", "STAGE ONLY, live gave no result")
                    say("RED, no live result:", short(path))
                    continue
                same = status != 0 and live[path][0] != 0 and failed == live[path][2] and bool(failed)
                rows[path] = (path, reach[path], counts, live[path][1], "same" if same else "STAGE ONLY or other words: " + "; ".join(sorted(failed))[:300])
                say("same on live:" if same else "RED ON THE STAGE ALONE OR IN OTHER WORDS:", short(path))
            keep(rows, pending)
            record(rows)
            publish(rows, "running")
    publish(rows, "ended")
    say("ALL PORTIONS DONE", {word: sum(row[4].startswith(word) for row in rows.values()) for word in ("pass", "same", "STAGE ONLY", "sandbox", "none")})


main()
