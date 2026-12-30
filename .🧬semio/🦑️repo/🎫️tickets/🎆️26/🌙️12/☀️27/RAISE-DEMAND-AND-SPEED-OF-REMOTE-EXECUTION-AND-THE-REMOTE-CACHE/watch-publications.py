"""👀️ Watches the ten tool pointers of workers while the class `test-file` is open: a pointer that moves to a digest the hub has published is a renewal and is only named. Any other new digest is suspicious: it is ordinary when `publication-proof.py explain` of fast-landings recomputes it from the hub's records and the files that changed on live (the digest contains the root folder, so that of a copy never comes out), or when the hub has it within ten minutes; otherwise the mark goes back. A worker that does not answer three times in a row ends the opening too. Usage, from the checkout root on the hub: python3 -I watch-publications.py <minutes> <seconds between readings> <until for the mark, ISO> <worker>... ; `once` instead of the minutes prints one reading and sets nothing."""
import base64, glob, hashlib, itertools, json, re, subprocess, sys, tempfile, time
import os
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"

ROOT = "/Users/ueli/Documents/semio/"
TOOLS = [path[len(ROOT):] for path in sorted(glob.glob(ROOT + ".🧬semio/🦑️repo/⚡️cache/implementation/*/current.json"))]
TICKET = __file__.rsplit("/", 1)[0]
PROOF = TICKET.rsplit("/", 1)[0] + "/FAST-LANDINGS-AND-TESTS/publication-proof.py"
JOURNAL = PROOF.replace("publication-proof.py", "explain-by-journal.py")
GRACE = int(os.environ.get("WATCH_GRACE_SECONDS", "600"))


def read(worker):
    out = subprocess.run(["repo", "fleet", "mesh", "call", worker, "read", "--input=" + json.dumps({"paths": TOOLS}, ensure_ascii=False), "--json", "--language=en"], capture_output=True, text=True, errors="replace", cwd=ROOT, timeout=100).stdout
    body = json.loads(out[out.index("{"):])
    body = (body.get("data") or body).get("result") or body
    found = {}
    for row in body.get("files") or body.get("rows") or []:
        pointer = json.loads(base64.b64decode(row["base64"]))
        found[row["path"].split("/")[-2]] = (pointer["digest"], pointer["promotedAtMs"])
    if len(found) != len(TOOLS):
        raise ValueError(f"{len(found)} of {len(TOOLS)} pointers")
    return found


hub = lambda: {path.split("/")[-2]: json.load(open(ROOT + path))["digest"] for path in TOOLS}
known = lambda name, digest: os.path.isfile(f"{ROOT}.🧬semio/🦑️repo/⚡️cache/implementation/{name}/{digest}.seal.json")
clock = lambda ms: time.strftime("%H:%M:%S", time.localtime(ms / 1000))
say = lambda *words: print(time.strftime("%H:%M:%S"), *words, flush=True)

if sys.argv[1] == "once":
    own = hub()
    for worker in sys.argv[2:]:
        held = read(worker)
        say(worker, "newest", clock(max(at for _, at in held.values())), "equal to the hub", sum(held[name][0] == own[name] for name in held), "of", len(held))
    sys.exit()

minutes, pause, until, workers = float(sys.argv[1]), float(sys.argv[2]), sys.argv[3], sys.argv[4:]


def stop(reason):
    say("SETTING THE MARK BACK:", reason)
    print(subprocess.run(["python3", "-I", TICKET + "/trial-window.py", "hold", until], capture_output=True, text=True, cwd=ROOT).stdout, flush=True)
    sys.exit(3)


def divergent(worker, digests):
    """🔀 Whether every digest comes out of one of the hub's last records when files that this worker is known to hold in another version (`divergent.json`, each found by hand) take the place of the hub's."""
    rows = [row for row in json.load(open(TICKET + "/divergent.json")) if row["worker"] == worker] if os.path.isfile(TICKET + "/divergent.json") else []
    for name, digest in digests.items():
        records = sorted((path for path in glob.glob(f"{ROOT}.🧬semio/🦑️repo/⚡️cache/implementation/{name}/*.json") if re.fullmatch("[0-9a-f]{64}[.]json", os.path.basename(path))), key=os.path.getmtime)[-4:]
        texts = (json.load(open(path)) for path in reversed(records))
        ways = [{row["path"]: row for row in pick} for count in range(1, len(rows) + 1) for pick in itertools.combinations(rows, count)]
        if not any(hashlib.sha256(json.dumps({**record, "files": [{**file, "sha256": way[file["path"]]["sha256"], "size": way[file["path"]]["size"]} if file["path"] in way else file for file in record["files"]]}, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest() == digest for record in texts for way in ways):
            return False
    return bool(rows)


def explained(worker):
    with tempfile.TemporaryDirectory() as folder:
        whole = subprocess.run(["python3", "-I", PROOF, "read", worker, folder + "/reading.json"], capture_output=True, text=True, cwd=ROOT, timeout=300)
        if whole.returncode:
            return False, "not read whole"
        try:
            told = subprocess.run(["python3", "-I", PROOF, "explain", folder + "/reading.json"], capture_output=True, text=True, cwd=ROOT, timeout=120)
            if told.returncode == 0:
                return True, told.stdout.strip().split("\n")[-1][:200]
        except subprocess.TimeoutExpired:
            pass
        since = time.strftime("%H%M", time.localtime(max(time.time() - 7 * 3600, time.mktime(time.localtime()[:3] + (0, 0, 0, 0, 0, -1)))))
        rows = json.load(open(TICKET + "/divergent.json")) if os.path.isfile(TICKET + "/divergent.json") else []
        own = ",".join(row["path"] + "=" + row["sha256"][:12] for row in rows if row["worker"] == worker)
        words = "nothing answered in time"
        for near in ("240", "420", "720"):
            try:
                told = subprocess.run(["python3", "-I", JOURNAL, folder + "/reading.json", since], capture_output=True, text=True, cwd=ROOT, timeout=200, env={**os.environ, "NEAR_SECONDS": near, "OWN_TEXTS": own})
            except subprocess.TimeoutExpired:
                continue
            words = told.stdout.strip().split("\n")[-1][:180]
            if told.returncode == 0:
                return True, f"by the journal ({near} s): {words}"
        return False, "by the journal: " + words


before = {worker: read(worker) for worker in workers}
suspicious = {worker: {name: (digest, at, time.time()) for name, (digest, at) in held.items() if not known(name, digest)} for worker, held in before.items()}
silent = dict.fromkeys(workers, 0)
say("first reading", {worker: clock(max(at for _, at in held.values())) for worker, held in before.items()})
end = time.time() + minutes * 60
while time.time() < end:
    time.sleep(pause)
    for worker in workers:
        try:
            now = read(worker)
            silent[worker] = 0
        except Exception as error:
            silent[worker] += 1
            say(worker, "no reading", type(error).__name__, silent[worker])
            if silent[worker] >= 3:
                stop(f"{worker} did not answer three times")
            continue
        for name, (digest, at) in now.items():
            if before[worker].get(name) != (digest, at):
                suspicious[worker].pop(name, None)
                if known(name, digest):
                    say("renewal", worker, name[:8], digest[:12], clock(at))
                else:
                    suspicious[worker][name] = (digest, at, time.time())
        doubt = suspicious[worker] = {name: row for name, row in suspicious[worker].items() if not known(name, row[0])}
        if doubt:
            try:
                right, words = (True, "known divergent files") if divergent(worker, {name: row[0] for name, row in doubt.items()}) else explained(worker)
            except Exception as error:
                right, words = False, type(error).__name__
            say("suspicious", worker, len(doubt), "digests the hub lacks;", "recomputed:" if right else "not recomputed:", words)
            if right:
                suspicious[worker] = {}
            elif time.time() - min(row[2] for row in doubt.values()) > GRACE:
                stop(f"{worker}: {', '.join(f'{name[:8]} {digest[:12]} at {clock(at)}' for name, (digest, at, _) in doubt.items())} neither recomputed nor at the hub after {GRACE // 60} minutes")
        before[worker] = now
    say("quiet", {worker: clock(max(at for _, at in held.values())) for worker, held in before.items()})
say("end of the watch, no publication seen")
