"""👀️ Watches the ten tool pointers of workers while the class `test-file` is open: a pointer that moves to a digest the hub has published is a renewal and is only named. Any other new digest is suspicious: it is ordinary when `publication-proof.py explain` of fast-landings recomputes it from the hub's records and the files that changed on live (the digest contains the root folder, so that of a copy never comes out), or when the hub has it within ten minutes; otherwise the mark goes back. A worker that does not answer three times in a row ends the opening too. Usage, from the checkout root on the hub: python3 -I watch-publications.py <minutes> <seconds between readings> <until for the mark, ISO> <worker>... ; `once` instead of the minutes prints one reading and sets nothing."""
import base64, glob, json, subprocess, sys, tempfile, time
import os
os.environ["SEMIO_REPO_SELF_REINSTALL"] = "off"

ROOT = "/Users/ueli/Documents/semio/"
TOOLS = [path[len(ROOT):] for path in sorted(glob.glob(ROOT + ".🧬semio/🦑️repo/⚡️cache/implementation/*/current.json"))]
TICKET = __file__.rsplit("/", 1)[0]
PROOF = TICKET.rsplit("/", 1)[0] + "/FAST-LANDINGS-AND-TESTS/publication-proof.py"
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


def explained(worker):
    with tempfile.TemporaryDirectory() as folder:
        whole = subprocess.run(["python3", "-I", PROOF, "read", worker, folder + "/reading.json"], capture_output=True, text=True, cwd=ROOT, timeout=300)
        if whole.returncode:
            return False, "not read whole"
        told = subprocess.run(["python3", "-I", PROOF, "explain", folder + "/reading.json"], capture_output=True, text=True, cwd=ROOT, timeout=300)
        return told.returncode == 0, told.stdout.strip().split("\n")[-1][:200]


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
                right, words = explained(worker)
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
