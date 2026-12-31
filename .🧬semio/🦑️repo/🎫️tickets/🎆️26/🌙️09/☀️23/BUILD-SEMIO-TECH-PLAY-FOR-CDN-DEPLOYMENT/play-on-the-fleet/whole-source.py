"""🧳️ Lays ONE source folder for all components of play and the describing tool, so that every carried job of the release uses the same bytes: for each workspace of play's passes the files that `crate-folder.py` (change-sets) would lay for its component crates (the describing tool, then the hub, then four extensions at a time, reading only; a crate that an earlier one read whole is not read again), then all of them once into one new folder with `gentle-copy.py`, which holds the hub's copy lock and keeps its order. Starts no compiler. Lays nothing when one workspace is not whole; refuses below 28 GiB free, stops at 25. Afterwards names every file that live changed while the folder was laid.
Usage: python3 -I whole-source.py <new folder> [--list: only tells the workspaces and crates] [--read: reads everything, writes <new folder>.json, lays nothing] [--only=<text in the workspace path>]"""
import concurrent.futures, importlib.util, json, os, re, subprocess, sys, tempfile, time

R = "/Users/ueli/Documents/semio/"
GENTLE = R + ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/gentle-copy.py"
LAY = R + ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/crate-folder.py"
out = os.path.abspath(sys.argv[1])
only = next((word[7:] for word in sys.argv if word.startswith("--only=")), "")
free = lambda: (lambda s: s.f_bavail * s.f_frsize / 2**30)(os.statvfs("/System/Volumes/Data"))
say = lambda *words: print(time.strftime("%H:%M:%S"), *words, flush=True)
name = lambda path: (re.search(r'(?ms)^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', open(path, encoding="utf8").read()) or [0, None])[1]
os.chdir(R)


def crates(workspace, components):
    """🔎️ The component crates of one workspace: of the hub every member named semio-hub-*-component, else the package at the two places an extension has."""
    if len(components) == 1:
        for place in (workspace + "/🧩️component/📦️packages/🦀️rust", workspace):
            if os.path.isfile(place + "/Cargo.toml") and name(place + "/Cargo.toml"):
                return [name(place + "/Cargo.toml")]
        return []
    text = open(workspace + "/Cargo.toml", encoding="utf8").read()
    members = re.findall(r'"([^"]+)"', re.search(r"(?m)^members\s*=\s*\[(.*?)\]", text, re.S)[1])
    found = [name(os.path.join(workspace, member, "Cargo.toml")) for member in members if os.path.isfile(os.path.join(workspace, member, "Cargo.toml"))]
    return sorted(crate for crate in found if crate and re.fullmatch(r"semio-hub-.+(?<!-owner)(?<!-prototype)-component", crate))


release = json.load(open("🏢️semio-tech/🎡️play/📋️project.json", encoding="utf8"))["targets"]["build"]["metadata"]["semio"]["release"]
plan = [(".", ["semio-plugin-describe"])]
for row in release["passes"]:
    workspace = os.path.dirname(row["workspace"])
    asked = crates(workspace, row["components"])
    if not asked:
        say("NO CRATE for", workspace, row["components"])
    if len(row["components"]) > 1:
        say("in the release, no crate of that name:", [c for c in row["components"] if f"semio-hub-{c}-component" not in asked])
        say("crates beyond the release:", [c for c in asked if c[10:-10] not in row["components"]])
    plan.append((workspace, asked))
if not any("semio-hub-forms-component" in row[1] for row in plan):
    plan.append(("🌎️hub/🧩️compositions/📋️forms", ["semio-hub-forms-component"]))
plan = [row for row in plan if only in row[0] and row[1]]
say(len(plan), "workspaces,", sum(len(row[1]) for row in plan), "crates")
if "--list" in sys.argv:
    for workspace, asked in plan:
        print(f"{len(asked):3} {workspace}: {asked[0]}{' …' if asked[1:] else ''}")
    sys.exit(0)
if os.path.exists(out) or os.path.realpath(out).startswith(R):
    raise SystemExit("the folder exists already or lies in the checkout")
text = open(LAY, encoding="utf8").read()
cut = "import concurrent.futures,ctypes\n"
assert text.count(cut) == 1
text = text[: text.index(cut)] + "json.dump({'files':L,'lost':sorted(gone),'gap':sorted(yes-set(L)),'crates':sorted(name(d) for d in seen),'folders':sorted(seen)},open(OUT+'.json','w'))\n"
for old, fresh in (("seen=set();todo=[d for d in members", "PRE=set(json.load(open(os.environ['WHOLE_SOURCE_READ'])));seen=set(PRE);todo=[d for d in members"), ('print(len(seen),"crates with their dependencies"', 'seen-=PRE;print(len(seen),"crates with their dependencies"'), ("roots=sorted(seen,key=len", "roots=sorted(seen|PRE,key=len")):
    assert text.count(old) == 1, old
    text = text.replace(old, fresh)
if free() <= 28:
    raise SystemExit(f"not started: {free():.1f} GiB free")
began = time.time()


def listed(row, read=()):
    """📃️ The files one workspace needs, or what crate-folder.py said when it refused."""
    workspace, asked = row
    since = time.time()
    with tempfile.TemporaryDirectory() as place:
        json.dump(sorted(read), open(place + "/read.json", "w"))
        done = subprocess.run([sys.executable, "-I", "-c", f"__file__={LAY!r}\n" + text, workspace, ",".join(asked), place + "/list"], capture_output=True, text=True, env={**os.environ, "WHOLE_SOURCE_READ": place + "/read.json"})
        found = json.load(open(place + "/list.json")) if done.returncode == 0 else None
    say(workspace, f"exit {done.returncode}, {time.time() - since:.0f} s |", f"{len(found['crates'])} crates, {len(found['files'])} files, not found {len(found['lost'])}, macro files missing {len(found['gap'])}" if found else (done.stdout.strip()[-700:], done.stderr.strip()[-700:]))
    return found


plan.sort(key=lambda row: (row[0] != ".", row[0] != "🌎️hub"))
lists, read = [], set()
for row in plan[:2]:
    lists.append(listed(row, read))
    if lists[-1] is None:
        raise SystemExit("nothing is laid")
    read |= set(lists[-1]["folders"])
with concurrent.futures.ThreadPoolExecutor(4) as pool:
    lists += pool.map(lambda row: listed(row, read), plan[2:])
bad = [row[0] for row, found in zip(plan, lists) if found is None or found["gap"]]
if bad:
    say("nothing is laid, not whole:", bad)
    sys.exit(1)
files = sorted({path for found in lists for path in found["files"]})
say(len({crate for found in lists for crate in found["crates"]}), "crates,", len(files), "files,", sum(os.path.getsize(path) for path in files) >> 20, "MiB; laying")
json.dump({"plan": plan, "crates": sorted({crate for found in lists for crate in found["crates"]}), "lost": {row[0]: found["lost"] for row, found in zip(plan, lists)}}, open(out + ".json", "w", encoding="utf8"), ensure_ascii=False)
if "--read" in sys.argv:
    sys.exit(0)
spec = importlib.util.spec_from_file_location("gentle_copy", GENTLE)
gentle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gentle)
with gentle.laying() as lay:
    os.makedirs(out)
    for count, path in enumerate(files):
        if count % 2000 == 0 and free() <= 25:
            raise SystemExit(f"stopped: {free():.1f} GiB free")
        os.makedirs(os.path.dirname(os.path.join(out, path)), exist_ok=True)
        lay.file(os.path.join(R, path), os.path.join(out, path))
moved = [path for path in files if not os.path.isfile(path) or os.path.getmtime(path) > began and open(path, "rb").read() != open(os.path.join(out, path), "rb").read()]
say("laid,", f"{time.time() - began:.0f} s, {free():.1f} GiB free; changed on live since the laying:", len(moved), moved[:20])
