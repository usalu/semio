#!/usr/bin/env python3
"""🐜️ One real pool copy laid with the code of the stage `no-large-folder-is-cloned-at-once-stage`, watched and judged.

real-pool-copy.py [--checkout <folder>] [--seed <n>]   lays a cold pool copy of the checkout (default: live) into the new folder ~/.l/rc-<4 hex>, then compares a sample with the checkout and writes real-pool-copy.report.json beside this file. It removes nothing.
real-pool-copy.py --remove <~/.l/rc-xxxx>              clears that folder and nothing else, a few files at a time.

The code runs from the test copy bounded-mirrors/turn-6 (turn-mirror.py, own-leases.py, own-packages.py under no-write-to-live.sh). The copying program runs under a macOS sandbox that refuses every write outside the new folder, so live, the store, the pools and the lanes cannot be written whatever the code does.
It stops itself below 32 GiB free, when the sync's last beat is older than 10 s, after 25 minutes, and on SIGINT. Exit 0 all right, 1 faults found, 2 refused to start, 3 stopped before the copy was complete."""
import hashlib, importlib.util, json, os, random, re, secrets, shutil, signal, stat, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__)); HOME = os.path.expanduser("~")
SIBLING = os.path.join(os.path.dirname(HERE), "FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS")
LIVE = os.path.join(HOME, "Documents/semio"); BEAT = LIVE + "/.cache/f/boot/beat.json"
STAGE = os.path.join(HOME, ".local/share/semio/no-large-folder-is-cloned-at-once-stage")
COPY = os.path.join(HOME, ".local/share/semio/bounded-mirrors/turn-6")
LAYS = os.path.join(HOME, ".l"); NAME = re.compile(r"rc-[0-9a-f]{4}"); MARKER = "real-pool-copy.marker"
FLOOR = 32 * 2 ** 30; OLDEST_BEAT = 10.0; LONGEST = 25 * 60; FILES, FOLDERS, LINKS = 500, 100, 200
ENTRIES = ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/" + p for p in ("🚉️land/🎭️stage-run/🟦️.ts", "🚉️land/🎭️stage-run/🐑️clone/🟦️.ts", "🚉️land/🎭️stage-run/🎰️pool/🟦️.ts", "🧺️tree-copy-log/🟦️.ts", "🫥️omitted/🟦️.ts")]
SKIPPED = {"node_modules", ".cache"}

def say(line): print(time.strftime("%T"), line, flush=True)
def free(path): held = os.statvfs(path); return held.f_bavail * held.f_frsize
def beat_age():
    try:
        with open(BEAT, encoding="utf8") as file: return max(0.0, time.time() - json.load(file)["wallMs"] / 1000)
    except (OSError, ValueError, KeyError, TypeError): return None
def digest(path):
    held = hashlib.sha256()
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""): held.update(block)
    return held.hexdigest()

class Watch:
    """👀️ A small synced write every 100 ms, the beat every 250 ms, disk and load every second; says why the copy must stop."""
    def __init__(self, folder):
        self.stop_event = threading.Event(); self.gap = 0.0; self.oldest = 0.0; self.unread = 0; self.lowest = free(folder); self.loads = []; self.why = None; self.folder = folder; self.began = time.monotonic(); self.limit = False
        self.threads = [threading.Thread(target=loop, daemon=True) for loop in (self.writes, self.beats, self.host)]
        for thread in self.threads: thread.start()
    def writes(self):
        last = time.monotonic(); path = os.path.join(self.folder, "small")
        while not self.stop_event.is_set():
            with open(path, "w") as file: file.write("x"); file.flush(); os.fsync(file.fileno())
            now = time.monotonic(); self.gap = max(self.gap, now - last); last = now; time.sleep(.1)
        self.gap = max(self.gap, time.monotonic() - last)
    def beats(self):
        fresh = time.time()
        while not self.stop_event.is_set():
            age = beat_age()
            if age is None: self.unread += 1; age = time.time() - fresh
            else: fresh = time.time() - age
            self.oldest = max(self.oldest, age)
            if self.limit and age > OLDEST_BEAT: self.why = self.why or f"the last beat of the sync is {age:.0f} s old"
            time.sleep(.25)
    def host(self):
        while not self.stop_event.is_set():
            now = free(self.folder); self.lowest = min(self.lowest, now); self.loads.append(os.getloadavg()[0])
            if self.limit and now < FLOOR: self.why = self.why or f"only {now / 2 ** 30:.1f} GiB free"
            if self.limit and time.monotonic() - self.began > LONGEST: self.why = self.why or "25 minutes are over"
            time.sleep(1)
    def end(self):
        self.stop_event.set()
        for thread in self.threads: thread.join(5)

def walk(root):
    """🚶️ Every entry below `root` as (relative path, kind); links are never followed."""
    for base, folders, files in os.walk(root, followlinks=False):
        for name in folders + files:
            path = os.path.join(base, name)
            yield os.path.relpath(path, root), "link" if os.path.islink(path) else "folder" if name in folders else "file"

def compare(overlay, checkout, since_ns, seed, cloned, omitted):
    """⚖️ Holds a random sample of the copy against the checkout. What the checkout changed since the copy began is named apart."""
    say("comparing: listing the copy")
    every = list(walk(overlay)); counts = {kind: sum(1 for _, k in every if k == kind) for kind in ("file", "folder", "link")}
    own = [(p, k) for p, k in every if not SKIPPED & set(p.split(os.sep)) and not p.startswith(".land")]
    chance = random.Random(seed)
    def sample(kind, count):
        held = sorted(p for p, k in own if k == kind); return chance.sample(held, min(count, len(held)))
    files, folders, links = sample("file", FILES), sample("folder", FOLDERS), sample("link", LINKS)
    faults, changed, notes = [], [], {"filesAsLive": 0, "timesWithinOneMillisecond": 0, "foldersTimeKept": 0, "foldersTimeNotKeptByTheWalker": 0, "foldersWithMembersTheCopyAdds": [], "linksAsLive": 0, "linksIntoTheCopy": 0, "linksToLiveByDesign": 0, "leftOut": 0, "rootFilesTimeNotKept": []}
    def moved(path):
        try: return os.lstat(path).st_ctime_ns >= since_ns
        except FileNotFoundError:
            parent = os.path.dirname(path)
            try: return os.lstat(parent).st_ctime_ns >= since_ns
            except FileNotFoundError: return True
    for rel in files:
        a, b = os.path.join(checkout, rel), os.path.join(overlay, rel)
        if moved(a): changed.append(rel); continue
        if not os.path.lexists(a): faults.append(("only in the copy", rel)); continue
        x, y = os.lstat(a), os.lstat(b); wrong = []
        if not stat.S_ISREG(x.st_mode): wrong.append("kind")
        else:
            if digest(a) != digest(b): wrong.append("sum")
            if stat.S_IMODE(x.st_mode) != stat.S_IMODE(y.st_mode): wrong.append(f"rights {stat.S_IMODE(x.st_mode):o} {stat.S_IMODE(y.st_mode):o}")
            off = abs(x.st_mtime_ns - y.st_mtime_ns)
            if off > 1_000_000: wrong.append(f"time off by {off / 1e9:.3f} s")
            elif off: notes["timesWithinOneMillisecond"] += 1
        if moved(a): changed.append(rel)
        elif wrong and os.sep not in rel and all(w.startswith("time off") for w in wrong): notes["rootFilesTimeNotKept"].append(rel)
        elif wrong: faults.append((", ".join(wrong), rel))
        else: notes["filesAsLive"] += 1
    skip = {"node_modules", "target", ".git", "🗑️generated", ".cache"}
    for rel in folders:
        a, b = os.path.join(checkout, rel), os.path.join(overlay, rel)
        if moved(a): changed.append(rel + "/"); continue
        if not os.path.isdir(a) or os.path.islink(a): faults.append(("folder only in the copy", rel)); continue
        x, y = os.lstat(a), os.lstat(b); here, there = set(os.listdir(b)), set(os.listdir(a))
        lost = [n for n in there - here if n not in skip and not any((rel + "/" + n) == o or rel == o or rel.startswith(o + "/") for o in omitted)]
        added = [n for n in here - there if n not in skip]
        notes["leftOut"] += len(there - here) - len(lost)
        if stat.S_IMODE(x.st_mode) != stat.S_IMODE(y.st_mode): faults.append((f"rights {stat.S_IMODE(x.st_mode):o} {stat.S_IMODE(y.st_mode):o}", rel + "/"))
        if lost: faults.append(("members missing: " + ", ".join(sorted(lost)[:5]), rel + "/"))
        if added or here != there: notes["foldersWithMembersTheCopyAdds"].append(rel)
        kept = abs(x.st_mtime_ns - y.st_mtime_ns) <= 1_000_000
        if kept: notes["foldersTimeKept"] += 1
        elif here == there and any(os.path.join(overlay, rel) == t or os.path.join(overlay, rel).startswith(t + os.sep) for t in cloned): faults.append((f"folder time off by {abs(x.st_mtime_ns - y.st_mtime_ns) / 1e9:.3f} s", rel + "/"))
        else: notes["foldersTimeNotKeptByTheWalker"] += 1
    near = [os.path.join(rel, n) for rel in folders for n in os.listdir(os.path.join(overlay, rel)) if os.path.islink(os.path.join(overlay, rel, n)) and n not in SKIPPED]
    checked = sorted(set(links) | set(near))
    for rel in checked:
        a, b = os.path.join(checkout, rel), os.path.join(overlay, rel); aim = os.readlink(b)
        if moved(a): changed.append(rel); continue
        if os.path.islink(a) and os.readlink(a) == aim: notes["linksAsLive"] += 1
        elif os.path.islink(a) and os.readlink(a).replace(checkout, overlay) == aim: notes["linksIntoTheCopy"] += 1
        elif os.path.lexists(a) and os.path.realpath(b) == os.path.realpath(a): notes["linksToLiveByDesign"] += 1
        else: faults.append((f"link aims at {aim}, live {os.readlink(a) if os.path.islink(a) else 'is no link'}", rel))
    notes["foldersWithMembersTheCopyAdds"] = notes["foldersWithMembersTheCopyAdds"][:10]
    return {"seed": seed, "sampled": {"files": len(files), "folders": len(folders), "links": len(checked)}, "faults": faults, "changedOnLiveMeanwhile": changed, **notes}, counts

def machine_lock():
    """🔒️ The one lock for copies on this machine (gentle-copy.py), in the line under the stage's name; held until the copy is laid."""
    spec = importlib.util.spec_from_file_location("gentle_copy", os.path.join(SIBLING, "gentle-copy.py")); gentle = importlib.util.module_from_spec(spec); spec.loader.exec_module(gentle)
    return gentle.laying(names=[os.path.basename(STAGE)])

def build_copy():
    lock = os.path.join(SIBLING, "no-write-to-live.sh")
    for program, args in (("turn-mirror.py", [STAGE, COPY, *ENTRIES]), ("own-leases.py", [COPY]), ("own-packages.py", [COPY])):
        subprocess.run([lock, "python3", "-I", os.path.join(SIBLING, program), *args], check=True)

def run(checkout, seed):
    checkout = os.path.realpath(checkout); age = beat_age(); room = free(LAYS)
    if age is None or age > 2: say(f"refused: the sync does not beat steadily (last beat: {age})"); return 2
    if room < FLOOR + 2 ** 29: say(f"refused: {room / 2 ** 30:.1f} GiB free, needed {(FLOOR + 2 ** 29) / 2 ** 30:.1f}"); return 2
    say("stage sum: " + subprocess.run([sys.executable, "-I", os.path.join(HERE, "stage-sum.py"), os.path.basename(STAGE)], capture_output=True, text=True).stdout.strip())
    say("building the code copy " + COPY); build_copy()
    work = os.path.join(LAYS, "rc-" + secrets.token_hex(2)); os.makedirs(LAYS, exist_ok=True); os.mkdir(work)
    with open(os.path.join(work, MARKER), "w") as file: file.write(work + "\n")
    for part in ("stage/tree", "out", "tmp", "beside", "p"): os.makedirs(os.path.join(work, part))
    with open(os.path.join(work, "stage/stage.json"), "w") as file: json.dump({"version": 1, "id": "real-pool-copy", "lane": "agent", "title": "Empty / Leer", "after": [], "bases": {}, "deletes": []}, file)
    say("work folder " + work)
    with machine_lock():
        quiet = Watch(os.path.join(work, "beside")); time.sleep(10); quiet.end()
        profile = f'(version 1)(allow default)(deny file-write* (subpath "/"))(allow file-write* (subpath "{work}") (subpath "/dev"))'
        env = dict(os.environ, TMPDIR=work + "/tmp", BUN_RUNTIME_TRANSPILER_CACHE_PATH="0", SEMIO_REPO_CHANGES="off", SEMIO_LAND_REMOTE="never", SEMIO_REPO_SELF_REINSTALL="off", GIT_CONFIG_COUNT="1", GIT_CONFIG_KEY_0="core.fsmonitor", GIT_CONFIG_VALUE_0="false", GIT_OPTIONAL_LOCKS="0")
        before = free(work); since = time.time_ns() - 1_000_000_000; watch = Watch(os.path.join(work, "beside")); watch.limit = True; asked = []
        def interrupted(*_, watch=watch): watch.why = watch.why or "interrupted"
        signal.signal(signal.SIGINT, interrupted); signal.signal(signal.SIGTERM, interrupted)
        child = subprocess.Popen(["/usr/bin/sandbox-exec", "-p", profile, shutil.which("bun"), os.path.join(HERE, "real-pool-copy.ts"), COPY, checkout, STAGE, work], cwd=COPY, env=env, start_new_session=True)
        while child.poll() is None:
            if watch.why and not asked: say("stopping: " + watch.why); os.killpg(child.pid, signal.SIGINT); asked.append(time.monotonic())
            if asked and time.monotonic() - asked[0] > 60: say("the copy did not stop within 60 s, ended"); os.killpg(child.pid, signal.SIGKILL)
            time.sleep(.2)
        watch.limit = False; watch.end(); after = free(work)
    signal.signal(signal.SIGINT, signal.default_int_handler)
    try:
        with open(work + "/out/runner.json", encoding="utf8") as file: held = json.load(file)
    except (OSError, ValueError): held = {"completed": False, "error": f"the runner ended with {child.returncode} and left no result"}
    traces = []
    try:
        with open(work + "/out/trace/exit.log", encoding="utf8") as file: traces = [json.loads(line) for line in file if line.strip()]
    except OSError: pass
    report = {"checkout": checkout, "work": work, "stoppedBecause": watch.why, "completed": held.get("completed", False), "error": held.get("error"), "proof": held.get("proof"),
              "seconds": held.get("seconds"), "freeBefore": before, "freeLowest": watch.lowest, "freeAfter": after,
              "longestWriteGapSeconds": watch.gap, "longestWriteGapWithoutTheCopy": quiet.gap, "oldestBeatSeconds": watch.oldest, "oldestBeatWithoutTheCopy": quiet.oldest, "beatUnread": watch.unread,
              "load": {"mean": sum(watch.loads) / max(1, len(watch.loads)), "highest": max(watch.loads, default=0)},
              "calls": {k: v for k, v in (held.get("calls") or {}).items() if k != "targets"}, "refusedAndCopiedByCp": held.get("refused", []),
              "longestSingleStepMilliseconds": max((r.get("longestStepMilliseconds", 0) for r in traces), default=None),
              "startedWithoutEnd": sorted({r["source"] for r in traces if r["event"] == "started"} - {r["source"] for r in traces if r["event"] != "started"})}
    overlay = held.get("overlay")
    if report["completed"] and overlay:
        report["sample"], counts = compare(overlay, checkout, since, seed, held.get("calls", {}).get("targets", []), held.get("omitted", []))
        report["entries"] = {"files": counts["file"], "folders": counts["folder"], "links": counts["link"]}
    with open(os.path.join(HERE, "real-pool-copy.report.json"), "w", encoding="utf8") as file: json.dump(report, file, ensure_ascii=False, indent=1)
    sample = report.get("sample", {})
    gib = lambda n: f"{n / 2 ** 30:.2f} GiB"
    say("----- report -----")
    say(f"{'complete' if report['completed'] else 'NOT complete'}" + (f", stopped: {watch.why}" if watch.why else "") + (f", error: {str(report['error'])[:600]}" if report["error"] else ""))
    if "entries" in report: say("entries: {files} files, {folders} folders, {links} links".format(**report["entries"]))
    say(f"seconds: {report['seconds']}; longest single step {report['longestSingleStepMilliseconds']} ms")
    say(f"free disk: before {gib(before)}, lowest {gib(watch.lowest)}, after {gib(after)}")
    say(f"longest write gap: {watch.gap:.2f} s (without the copy {quiet.gap:.2f} s); oldest beat {watch.oldest:.1f} s (without {quiet.oldest:.1f} s); load mean {report['load']['mean']:.0f}, highest {report['load']['highest']:.0f}")
    if report["refusedAndCopiedByCp"]: say(f"FAULT: {len(report['refusedAndCopiedByCp'])} folder(s) went to cp instead of the stage's copy")
    if sample:
        say(f"sample (seed {seed}): {sample['sampled']['files']} files, {sample['sampled']['folders']} folders, {sample['sampled']['links']} links; {len(sample['faults'])} fault(s), {len(sample['changedOnLiveMeanwhile'])} changed on live meanwhile")
        if sample["rootFilesTimeNotKept"]: say(f"  {len(sample['rootFilesTimeNotKept'])} file(s) at the root of the checkout have a new time: the linker copies them, not the stage's helper")
        say(f"  folders: {sample['foldersTimeKept']} with their time, {sample['foldersTimeNotKeptByTheWalker']} walked (time not kept, as today)")
        for why, path in sample["faults"][:20]: say(f"  fault: {why}: {path}")
        for path in sample["changedOnLiveMeanwhile"][:10]: say(f"  changed meanwhile: {path}")
    say(f"report: {HERE}/real-pool-copy.report.json")
    say(f"clear the copy with: sh '{HERE}/real-pool-copy.sh' --remove {work}")
    if not report["completed"]: return 3
    return 1 if sample.get("faults") or report["refusedAndCopiedByCp"] else 0

def remove(folder):
    """🧹️ Clears one work folder of this program: a few files at a time with rests, waiting while the beat is older than 2 s, never through a link; anything else is refused."""
    path = os.path.abspath(folder)
    if os.path.dirname(path) != LAYS or not NAME.fullmatch(os.path.basename(path)) or os.path.realpath(path) != path: say("refused: not a work folder of this program: " + path); return 2
    try:
        with open(os.path.join(path, MARKER), encoding="utf8") as file: marked = file.read().strip()
    except OSError: marked = None
    if marked != path: say("refused: the folder lacks the marker of this program: " + path); return 2
    if os.environ.get("REAL_POOL_COPY_LOCKED") != path:
        profile = f'(version 1)(allow default)(deny file-write* (subpath "/"))(allow file-write* (subpath "{path}") (literal "{path}") (subpath "/dev"))'
        os.execve("/usr/bin/sandbox-exec", ["sandbox-exec", "-p", profile, sys.executable, "-I", "-B", os.path.abspath(__file__), "--remove", path], dict(os.environ, REAL_POOL_COPY_LOCKED=path))
    done = [0]; began = time.time()
    def calm():
        since = time.monotonic()
        while (beat_age() is None or beat_age() > 2):
            if time.monotonic() - since > 1200: say("no fresh beat for 20 minutes, gave up; run again to go on"); raise SystemExit(75)
            time.sleep(1)
    def step(action, target):
        if done[0] % 200 == 0: time.sleep(.1); calm()
        done[0] += 1
        if done[0] % 20000 == 0: say(f"removed {done[0]} entries")
        try: action(target)
        except PermissionError: os.chmod(os.path.dirname(target), 0o700); action(target)
    for base, folders, files in os.walk(path, topdown=False, followlinks=False):
        if os.path.realpath(base) != base: say("refused: a folder leads elsewhere: " + base); return 2
        for name in files:
            if not (base == path and name == MARKER): step(os.unlink, os.path.join(base, name))
        for name in folders:
            target = os.path.join(base, name); step(os.unlink if os.path.islink(target) else os.rmdir, target)
    os.unlink(os.path.join(path, MARKER))
    say(f"removed {done[0]} entries in {time.time() - began:.0f} s")
    try: os.rmdir(path)
    except OSError as error: say(f"the empty folder {path} stays: {error}; remove it with rmdir")
    return 0

def main(argv):
    if argv[:1] == ["--remove"] and len(argv) == 2: return remove(argv[1])
    checkout, seed = LIVE, random.randrange(1 << 32)
    while argv:
        if argv[0] == "--checkout" and len(argv) > 1: checkout, argv = argv[1], argv[2:]
        elif argv[0] == "--seed" and len(argv) > 1: seed, argv = int(argv[1]), argv[2:]
        else: print(__doc__); return 2
    return run(checkout, seed)

if __name__ == "__main__": sys.exit(main(sys.argv[1:]))
