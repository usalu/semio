"""🧪️ The one metadata check after both sessions' round two has landed, on the live tree, through the cargo gate at priority 0: check-both.py plan | run.
Crates are derived from the files the note session's sets and wave 5 change (the package whose source folder holds each file), plus the PDF and plugin test crates named for this check. Phase a checks the libraries the wasm builds need, phase b all targets with tests; --keep-going, errors sorted per crate and author into 🗑️generated/cargo/both-errors.txt."""
import glob, hashlib, json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7))
OUT = os.path.join(T, "🗑️generated", "cargo"); LOCK = os.path.join(OUT, "lock"); QUEUE = os.path.join(OUT, "queue"); FLOOR = 10
SCRATCH = "/private/tmp/claude-501/s/656587199753/scratchpad"; SETS = {"note: round 2 set": SCRATCH + "/round2/set", "note: hydrate-loop": SCRATCH + "/round2/hydrate-loop", "note: proof rows": SCRATCH + "/note-proof-rows"}
AUTHORS = {"A/2 a404a8986f3a0011c": ["large-pages/2-*", "large-pages/3a-v2-*"], "B a0eedd71c66ebc9b4": ["large-pages/3b-*"], "C a145f350104a3ffd9": ["large-pages/3c-after-3b-*"], "raw route aa63f6c3a257be2a6": ["large-edits/raw-*"]}
PDF_CRATES = ["semio-s-artifact-stdio-pdf", "semio-s-artifact-stdio-pdf-page-editor-tests", "semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests", "semio-s-artifact-stdio-pdf-native-save-original-tests"]
NAMED = ["semio-os-store-initialization-replay", "semio-os-store-tests-05", "semio-plugin-store-lifecycle", "semio-plugin-tests-14-2", "semio-plugin-tests-07-3", "semio-plugin-tests-17", "semio-plugin-tests-07-2", "semio-plugin-tests-15", "semio-plugin-tests-02", "semio-plugin-document-media"]
MEMORY = os.environ.get("BOTH_MEGABYTES", "3072")

def patch_files(path):
    return {m.group(1).strip().strip('"') for m in (re.match(r"^\+\+\+ (?:b/)?([^\t\n]+)", l) for l in open(path, encoding="utf8", errors="replace")) if m and m.group(1) != "/dev/null"}

def changed():
    owners = {}
    for label, folder in SETS.items():
        for d, _, fs in os.walk(folder):
            for f in fs:
                n = os.path.relpath(os.path.join(d, f), folder)
                if n.split(os.sep)[0] != "base" and not f.endswith((".md", ".orig")) and f != "apply.py" and not n.startswith(".🧬semio"): owners.setdefault(n, []).append(label)
    landed = os.path.join(HERE, "note-set-lines.json")
    if not any(k.startswith("note") for v in owners.values() for k in v) and os.path.isfile(landed):
        for n in json.load(open(landed, encoding="utf8"))["files"]: owners.setdefault(n, []).append("note: round 2 set")
    for author, patterns in AUTHORS.items():
        for pattern in patterns:
            for p in glob.glob(os.path.join(T, "WAVE-4", pattern + ".patch" if not pattern.endswith("*") else pattern)):
                if p.endswith(".patch"):
                    for n in patch_files(p): owners.setdefault(n, []).append(author)
    for n in patch_files(os.path.join(HERE, "pdf-displaced-states.patch")): owners.setdefault(n, []).append("PDF integration")
    return owners

def packages():
    found = {}
    listing = subprocess.run(["git", "-C", ROOT, "ls-files", "-co", "--exclude-standard", "-z", "--", "*Cargo.toml"], capture_output=True).stdout.decode().split("\0")
    for manifest in filter(None, listing):
        path = os.path.join(ROOT, manifest)
        if not os.path.isfile(path): continue
        text = open(path, encoding="utf8", errors="replace").read()
        section = lambda title: next(iter(re.findall(r"^\[" + title + r"\][^\n]*\n(.*?)(?=^\[|\Z)", text, re.M | re.S)), "")
        name = re.search(r'^name = "([^"]+)"', section("package"), re.M)
        if not name: continue
        lib = re.search(r'^path = "([^"]+)"', section("lib"), re.M)
        source = os.path.dirname(os.path.normpath(os.path.join(os.path.dirname(manifest), lib.group(1) if lib else "src/lib.rs")))
        if os.path.dirname(manifest).endswith("📦️packages/🦀️rust"): source = os.path.dirname(os.path.dirname(os.path.dirname(manifest)))
        own = re.search(r'^workspace = "([^"]+)"', text, re.M); folder = os.path.dirname(manifest)
        if own: workspace = os.path.normpath(os.path.join(folder, own.group(1)))
        else:
            workspace = folder
            while workspace and not (os.path.isfile(os.path.join(ROOT, workspace, "Cargo.toml")) and re.search(r"^\[workspace\]", open(os.path.join(ROOT, workspace, "Cargo.toml"), encoding="utf8").read(), re.M)): workspace = os.path.dirname(workspace)
        found[name.group(1)] = {"manifest": manifest, "source": source, "workspace": os.path.normpath(os.path.join(workspace or ".", "Cargo.toml"))}
    return found

def plan():
    known = packages(); owners = changed(); touched = {}; unmatched = []
    by_source = sorted(((v["source"], k) for k, v in known.items()), key=lambda x: -len(x[0]))
    for n in owners:
        if not n.endswith(".rs"): continue
        holders = [name for source, name in by_source if source not in ("", ".") and n.startswith(source + "/")]
        if holders: touched.setdefault(holders[0], []).append(n)
        else: unmatched.append(n)
    tests = lambda name: bool(re.search(r"-tests(-[\d-]+)?$|-test-|testkit", name))
    wanted = set(PDF_CRATES + NAMED) | set(touched); missing = sorted(wanted - set(known)); wanted &= set(known)
    libraries = sorted(name for name in wanted if not tests(name))
    phases = [("a-libraries", libraries, ["--lib"]), ("b-all-targets", sorted(wanted), ["--all-targets"])]
    jobs = []
    for phase, crates, flags in phases:
        groups = {}
        for name in crates: groups.setdefault(known[name]["workspace"], []).append(name)
        for number, (workspace, names) in enumerate(sorted(groups.items(), key=lambda g: (-len(g[1]), g[0])), 1):
            jobs.append({"name": f"both-{phase}-{number}", "workspace": workspace, "crates": names, "flags": flags})
    return jobs, owners, known, missing, unmatched

def free():
    s = os.statvfs(os.path.expanduser("~")); return s.f_bavail * s.f_frsize / 1024 ** 3

def alive(pid):
    try: os.kill(pid, 0); return True
    except (OSError, ValueError): return False

def acquire():
    os.makedirs(QUEUE, exist_ok=True); turn = f"0-{int(time.time())}-{os.getpid()}"
    open(os.path.join(QUEUE, turn), "w").write("check-both")
    while True:
        for waiting in os.listdir(QUEUE):
            if not alive(int(waiting.rsplit("-", 1)[-1])): os.remove(os.path.join(QUEUE, waiting))
        try:
            holder = open(os.path.join(LOCK, "pid")).read().strip()
            if holder and not alive(int(holder)): subprocess.run(["rm", "-rf", LOCK])
        except OSError: pass
        if sorted(os.listdir(QUEUE))[0] == turn:
            try:
                os.mkdir(LOCK); open(os.path.join(LOCK, "pid"), "w").write(str(os.getpid())); os.remove(os.path.join(QUEUE, turn)); return
            except FileExistsError: pass
        time.sleep(2)

def claim(lane, crates):
    for ledger in glob.glob(os.path.join(lane, "t-*", "lane.ledger")):
        row = json.load(open(ledger))
        open(ledger, "w", encoding="utf8").write(json.dumps({"version": 1, "targetDirectory": os.path.realpath(os.path.dirname(ledger)), "sharedBuild": row["sharedBuild"]}, separators=(",", ":"), ensure_ascii=False) + "\n")
    path = os.path.join(lane, "lane.json"); record = json.load(open(path))
    record.update(version=1, id="p0df17", createdMs=record.get("createdMs", int(time.time() * 1000)), usedMs=int(time.time() * 1000), flavour="prototype", workspace=record.get("workspace", "3f08bbea4d32"), crateKey=hashlib.sha256(json.dumps(sorted(set(crates)), separators=(",", ":")).encode()).hexdigest()[:12], crates=sorted(set(crates)))
    record.pop("session", None); record.pop("agent", None); json.dump(record, open(path, "w"), separators=(",", ":"))

def kill(process):
    for child in subprocess.run(["pgrep", "-P", str(process)], capture_output=True, text=True).stdout.split(): kill(int(child))
    try: os.kill(process, 15)
    except OSError: pass

def report(results, owners):
    seen = {}
    for job, log in results:
        for l in open(log, encoding="utf8", errors="replace"):
            if not l.startswith('{"reason":"compiler-message"'): continue
            try: record = json.loads(l)
            except ValueError: continue
            message = record["message"]
            if message["level"] not in ("error", "error: internal compiler error"): continue
            span = next((s for s in message["spans"] if s["is_primary"]), None); crate = record["target"]["name"].replace("_", "-"); where = "?"; who = ["unattributed"]
            if span:
                path = span["file_name"]; path = path if os.path.isabs(path) else os.path.join(ROOT, os.path.dirname(job["workspace"]), path)
                where = os.path.relpath(os.path.normpath(path), ROOT); who = sorted(set(owners.get(where, ["unattributed: no round-two patch touches the file"])))
                where = f"{where}:{span['line_start']}"
            seen.setdefault((", ".join(who), crate), {})[(where, message["message"])] = message.get("rendered") or message["message"]
    text = [f"{sum(len(v) for v in seen.values())} distinct errors"]
    for (who, crate), errors in sorted(seen.items()):
        text.append(f"\n######## {who} | {crate} | {len(errors)}")
        for (where, _), rendered in errors.items(): text.append(f"--- {where}\n{rendered}")
    open(os.path.join(OUT, "both-errors.txt"), "w", encoding="utf8").write("\n".join(text))
    print(text[0]); [print(f"  {len(v):3d}  {who} | {crate}") for (who, crate), v in sorted(seen.items())]
    print("full text:", os.path.join(OUT, "both-errors.txt"))

def run():
    os.environ.update(SEMIO_REPO_SELF_REINSTALL="off", SEMIO_LANGUAGE="en", SEMIO_OFFLOAD="never", SEMIO_BUILD_BUDGET_MS="0", CARGO_BUILD_JOBS="3", LC_ALL="en_US.UTF-8")
    os.environ.setdefault("SEMIO_MACHINE_STATE_DIRECTORY", os.path.expanduser("~/Library/Caches/semio/state/3f08bbea"))
    jobs, owners, _, missing, _ = plan(); acquire(); child = None; results = []
    def note(*words): print(time.strftime("%H:%M:%S"), *words, flush=True)
    try:
        if free() < FLOOR: note(f"only {free():.1f} GB free, the check needs {FLOOR}"); return 9
        store = os.path.join(os.environ["SEMIO_MACHINE_STATE_DIRECTORY"], "b", "r", "m"); lane = os.path.join(store, "u", "l", "p0df17")
        if not os.path.isdir(lane):
            source = next((d for d in (os.path.join(store, n) for n in ("note-lane-keep", "u/l/p1a359", "pdf-lane-keep")) if os.path.isdir(d)), None)
            if source: subprocess.run(["cp", "-cRp", source, lane], check=True); note("own lane p0df17 cloned from", source)
            else: os.makedirs(lane); open(os.path.join(lane, "lane.json"), "w").write('{"version":1}'); note("no lane to clone: own lane starts empty")
        if missing: note("not found in the tree:", ", ".join(missing))
        for job in jobs:
            log = os.path.join(OUT, job["name"] + ".log"); open(os.path.join(LOCK, "name"), "w").write(job["name"]); claim(lane, job["crates"])
            command = ["repo", "capacity", "run", "--memory=" + MEMORY, "--cpu=3", "--jobs=3", "--", "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=3", "--", "check", "--manifest-path", job["workspace"], *[a for c in job["crates"] for a in ("-p", c)], *job["flags"], "--keep-going", "--message-format=json"]
            note(job["name"], job["workspace"], len(job["crates"]), "crates")
            with open(log, "w") as sink: child = subprocess.Popen(command, cwd=ROOT, stdout=sink, stderr=subprocess.STDOUT)
            while child.poll() is None:
                chosen = re.search(r"building in lane (\S+)", open(log, encoding="utf8", errors="replace").read())
                if chosen and chosen.group(1) != "p0df17": kill(child.pid); note("STOPPED: the tool chose lane", chosen.group(1)); return 9
                if free() < FLOOR: kill(child.pid); note(f"STOPPED: less than {FLOOR} GB free, log", log); return 9
                time.sleep(4)
            note(job["name"], "EXIT", child.returncode, "log", log)
            if child.returncode: print("\n".join([l[:300] for l in open(log, encoding="utf8", errors="replace") if l.startswith("error") or l.startswith("First failure")][:12]))
            results.append((job, log)); child = None; report(results, owners)
        return 0
    finally:
        if child is not None and child.poll() is None: kill(child.pid)
        subprocess.run(["rm", "-rf", LOCK]); note("turn ended")

if sys.argv[1:] == ["run"]: sys.exit(run())
jobs, owners, known, missing, unmatched = plan()
for job in jobs: print(job["name"], "|", job["workspace"], "|", len(job["crates"]), "crates:", ", ".join(c.replace("semio-", "") for c in job["crates"]))
print("changed files:", len(owners), "| rust files in no package's source folder:", len(unmatched), "| not found:", missing)
for n in unmatched: print("   no package:", n.split("🔨️modules/")[-1][-110:])
