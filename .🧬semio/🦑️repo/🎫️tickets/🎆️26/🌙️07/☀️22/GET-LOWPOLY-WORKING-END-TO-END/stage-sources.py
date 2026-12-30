"""🧱 Lays the newest version of every compiled source of the lowpoly component over a stage folder: the live tree for the folders edited here (OWN, copied whole with their tests), the first named fleet machine for everything else that differs, and any machine for absent files, repeated until no module is missing. Never writes the live tree. Env OWN_ONLY=1 takes only the folders edited here and keeps the framework of the stage. Env HOLD=<prefix>[:<prefix>] keeps the stage version of those folders. Usage: CLOSURE_ROOT=<stage> stage-sources.py <drift.json> <origin> [<origin> ...]"""
import base64, hashlib, importlib.util, json, os, pathlib, shutil, subprocess, sys

here = pathlib.Path(__file__).resolve()
spec = importlib.util.spec_from_file_location("drift", here.with_name("closure-drift.py"))
drift = importlib.util.module_from_spec(spec)
spec.loader.exec_module(drift)
stage, live, origins = drift.ROOT, drift.REPO, sys.argv[2:]
fetched = {}
OWN = ("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj", "🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🫧️face-overlay-and-fit", "🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎬️Scene", "✏️s/🔌️plugins/💠️lowpoly", "🌎️hub/🧩️compositions/💠️lowpoly", "🧰️framework/🔨️modules/🧊️3d/🥽️mesh", "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost")
held = tuple(filter(None, os.environ.get("HOLD", "").split(":")))


def fetch(paths, sources=origins):
    wanted = [path for path in paths if path not in fetched]
    for origin in sources:
        for start in range(0, len(wanted), 24):
            for row in drift.call(origin, "read", {"paths": wanted[start:start + 24]})["rows"]:
                if "base64" in row and row["mtimeMs"] > fetched.get(row["path"], (0,))[0]:
                    body = base64.b64decode(row["base64"])
                    assert hashlib.sha256(body).hexdigest() == row["sha256"], row["path"]
                    fetched[row["path"]] = (row["mtimeMs"], body)
    return [path for path in wanted if path in fetched]


def lay():
    crates = drift.closure()
    files = drift.sources(crates)
    changed = 0
    for path in files:
        source, target = live / path, stage / path
        if (path.startswith(OWN) or not os.environ.get("OWN_ONLY")) and not path.startswith(held or ("\0",)) and path not in fetched and source.is_file() and source.read_bytes() != target.read_bytes():
            shutil.copy2(source, target)
            changed += 1
    return files, changed


def write(paths):
    for path in paths:
        stamp, body = fetched[path]
        target = stage / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(body)
        os.utime(target, (stamp / 1000, stamp / 1000))


for folder in OWN:
    if not folder.startswith(held or ("\0",)):
        (stage / folder).mkdir(parents=True, exist_ok=True)
        subprocess.run(["/usr/bin/rsync", "-a", "--checksum", "--exclude", "node_modules", "--exclude", "target", "--exclude", ".cache", "--exclude", "Cargo.lock", f"{live / folder}/", f"{stage / folder}/"], check=True)
rows = json.loads(pathlib.Path(sys.argv[1]).read_text())
led = [] if os.environ.get("OWN_ONLY") else [row["path"] for row in rows if row["peers"][origins[0]] and not row["path"].startswith(OWN)]
write(fetch(led, origins[:1]))
for turn in range(12):
    files, changed = lay()
    absent = [path for path in drift.ABSENT if not (stage / path).exists()]
    local = [path for path in absent if (live / path).is_file()]
    for path in local:
        (stage / path).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(live / path, stage / path)
    got = fetch([path for path in absent if path not in local])
    write(got)
    print("turn", turn, "files", len(files), "from live", changed, "absent", len(absent), "from here", len(local), "from fleet", len(got), flush=True)
    if not changed and not local and not got:
        break
print("still absent:", *[path for path in absent], sep="\n  ")
