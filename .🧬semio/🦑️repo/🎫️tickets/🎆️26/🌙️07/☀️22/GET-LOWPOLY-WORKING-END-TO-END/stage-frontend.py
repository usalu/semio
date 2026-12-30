"""🧱 Repairs what the sealed cut lacks in the page stage ~/.lp/stage: follows the graph of the lowpoly page and its preparation scripts and, for every file it reads that the stage does not hold, takes the newest version of the live tree or a fleet machine that is not newer than the cut (SEALED_TIME), so the repair fits the cut. Present files are never replaced; with NEWEST=1 present files are replaced too by the newest version that is not newer than the cut (closes replication gaps older than the cut), with REPLACE=1 without that limit (the live tree and the fleet compete by modification time, the live tree wins ties). Repeats until the graph is complete. Never writes the live tree and never touches Rust or Cargo files. Usage: stage-frontend.py <report.json> <origin> [<origin> ...]   Env: STAGE_ROOT, SEALED_CUT, CUTOFF=2026-12-28T21:00"""
import base64, datetime, hashlib, json, os, pathlib, shutil, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
LIVE = HERE.parents[6]
STAGE = pathlib.Path(os.environ.get("STAGE_ROOT", os.path.expanduser("~/.lp/stage")))
CUT = pathlib.Path(os.environ.get("SEALED_CUT", os.path.expanduser("~/.l/3f08/c/e1e3a83f005a")))
SEALED = datetime.datetime.fromisoformat(os.environ.get("SEALED_TIME", "2026-12-28T16:16")).timestamp() * 1000
REPLACE = os.environ.get("REPLACE") == "1"
NEWEST = REPLACE or os.environ.get("NEWEST") == "1"
CUTOFF = datetime.datetime.fromisoformat(os.environ.get("CUTOFF", "2026-12-28T21:00")).timestamp() * 1000
WORK = ("🌐️World3dHost/", "🏛️ShellHost/⌨️gesture-keys/", "✏️s/🔌️plugins/💠️lowpoly/")
FORBIDDEN = (".rs", "Cargo.toml", "Cargo.lock")
DEV = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
PLUGIN = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
VARIANT = "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly"
ROOTS = [
    f"{VARIANT}/🚀️entry/🟦️.ts", f"{VARIANT}/🏗️builder/🌐️vite/🟦️.ts", f"{VARIANT}/🏗️builder/🌐️vite/📦️release.ts", f"{VARIANT}/🌐️site/🔣️.json", f"{VARIANT}/🌐️site/icon.svg", f"{VARIANT}/🌐️site/lowpoly.svg",
    f"{DEV}/🚚️distribution/🔗️linkage/🟦️.ts", f"{DEV}/♻️activation/🟦️.ts", f"{DEV}/♻️activation/🔖️identity/🟦️.ts", f"{DEV}/🌐️site/📤️publication/🟦️.ts", f"{DEV}/🏗️builder/🌐️vite/🖥️renderer.ts",
    f"{PLUGIN}/📇️registry/📽️projection/🟦️.ts", "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts", "🧰️framework/🔨️modules/🖱️ui/🎨️styling/📽️projection/🟦️.ts", "🧰️framework/🔨️modules/🖼️canvas/🔌️runtime-assets/🚚️staging/🟦️.ts",
    f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🟦️.ts", f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🪢️host-shim-source/🟦️.ts", f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts",
    f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts", f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts", f"{PLUGIN}/🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts",
    f"{PLUGIN}/🌐️browser-bundle/🕸️imports/🟦️.ts", f"{PLUGIN}/🌐️browser-bundle/🛂️descriptor/🟦️.ts", f"{PLUGIN}/🖨️describe/🏷️component-receipt/🟦️.ts",
]
SCRIPTS = sorted(path.name for path in HERE.glob("stage-*.ts") if path.name not in ("stage-graph.ts",)) + ["lowpoly-catalog.ts", "lowpoly-styling.ts", "lowpoly-session.ts", "lowpoly-activate.ts", "lowpoly-assets.ts", "lowpoly-publish.ts", "lowpoly-linkage.ts"]


def bun():
    found = sorted(pathlib.Path.home().glob("Library/Caches/semio/runtimes/bun/*/bun"), key=lambda item: item.stat().st_mtime, reverse=True)
    return str(found[0])


def call(origin, verb, request):
    for _ in range(4):
        run = subprocess.run(["perl", "-e", "alarm 90; exec @ARGV", "repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, cwd=LIVE)
        try:
            return json.JSONDecoder().raw_decode(run.stdout[run.stdout.index("{"):])[0]["result"]
        except (ValueError, KeyError):
            continue
    raise SystemExit(f"{origin} does not answer {verb}")


def graph(report):
    scripts = STAGE / ".lowpoly"
    scripts.mkdir(exist_ok=True)
    for name in SCRIPTS:
        shutil.copy2(HERE / name, scripts / name)
    subprocess.run([bun(), str(HERE / "stage-graph.ts"), str(STAGE), str(report), *ROOTS, *[f".lowpoly/{name}" for name in SCRIPTS]], check=True, cwd=STAGE)
    return json.loads(report.read_text())


def listing(origin, folders, cache):
    wanted = sorted(folder for folder in folders if folder not in cache[origin])
    parts = [wanted[start:start + 160] for start in range(0, len(wanted), 160)]
    for answer in map(lambda part: call(origin, "listing", {"dirs": part}), parts):
        for row in answer["rows"]:
            cache[origin][row["dir"]] = {name: (size, changed) for name, kind, size, changed, *_ in row.get("entries", []) if kind == "f"}
        for left in answer.get("rest", []):
            print(origin, "not listed", left, flush=True)
    for folder in wanted:
        cache[origin].setdefault(folder, {})


def names(path):
    suffixes = ["", ".ts", ".tsx", ".js", ".mjs", ".json"]
    return [path + suffix for suffix in suffixes] + [f"{path}/index{suffix}" for suffix in suffixes[1:4]]


def mtime(path):
    return path.stat().st_mtime * 1000 if path.is_file() else None


def work(path):
    return any(mark in path for mark in WORK)


FORCED = set(json.loads(pathlib.Path(os.environ["FORCE_FILE"]).read_text())) if os.environ.get("FORCE_FILE") else set()
ABSENT_NEWEST = os.environ.get("ABSENT_NEWEST") == "1"
NEWER = tuple(item for item in os.environ.get("NEWER_MARKS", "").split(",") if item)


def choose(path, cache, origins):
    live = LIVE / path
    here = mtime(live)
    if not NEWEST and (STAGE / path).is_file():
        return "present", None
    limit = float("inf") if REPLACE or path in FORCED or (ABSENT_NEWEST and not (STAGE / path).is_file()) else CUTOFF if any(mark in path for mark in NEWER) else SEALED
    if NEWEST and work(path) and here and here > CUTOFF:
        return ("cut", CUT / path) if (CUT / path).is_file() else ("skipped", None)
    if "/" not in path:
        return ("live", live) if here is not None else ("absent", None)
    if here is not None and here > limit:
        here = None
    folder, name = path.rsplit("/", 1)
    heard = [(entry[1], origin, entry[0]) for origin in origins if (entry := cache[origin].get(folder, {}).get(name)) and entry[1] <= limit]
    best = max(heard, default=None)
    best = best and (best[0], best[1], best[2])
    if here is not None and (best is None or here >= best[0]):
        return "live", live
    return (best[1], best[2]) if best else ("absent", None)


def place(target, body, stamp):
    target.parent.mkdir(parents=True, exist_ok=True)
    scratch = target.with_name(f".{target.name}.part")
    scratch.write_bytes(body)
    os.utime(scratch, (stamp, stamp))
    os.replace(scratch, target)


def fetch(origin, paths, log):
    rows, parts = {}, [paths[start:start + 8] for start in range(0, len(paths), 8)]
    print(origin, "reads", len(paths), "files in", len(parts), "calls", flush=True)
    with ThreadPoolExecutor(4) as pool:
        for done, answer in enumerate(pool.map(lambda part: call(origin, "read", {"paths": part}), parts), 1):
            for row in answer["rows"]:
                if "base64" in row:
                    body = base64.b64decode(row["base64"])
                    assert hashlib.sha256(body).hexdigest() == row["sha256"], row["path"]
                    target = STAGE / row["path"]
                    if not target.is_file() or target.read_bytes() != body:
                        place(target, body, row["mtimeMs"] / 1000)
                        log.append({"path": row["path"], "from": origin, "mtime": row["mtimeMs"]})
                        rows[row["path"]] = 1
            if done % 10 == 0:
                print(origin, "read", done, "of", len(parts), flush=True)
    return rows


def lay(files, absent, cache, origins, log):
    changed, wanted, same = 0, {}, 0
    for path in files:
        source, detail = choose(path, cache, origins)
        target = STAGE / path
        if source in ("live", "cut"):
            if not target.is_file() or target.read_bytes() != detail.read_bytes():
                place(target, detail.read_bytes(), detail.stat().st_mtime)
                log.append({"path": path, "from": source})
                changed += 1
        elif source == "skipped":
            log.append({"path": path, "from": "skipped: new work of another worker after the cutoff"})
        elif source not in ("absent", "present"):
            if target.is_file() and target.stat().st_size == detail:
                same += 1
                continue
            wanted.setdefault(source, []).append(path)
    print("equal size, not read:", same, flush=True)
    print("wanted from peers:", {origin: len(paths) for origin, paths in wanted.items()}, flush=True)
    for origin, paths in wanted.items():
        changed += len(fetch(origin, paths, log))
    return changed


if __name__ == "__main__":
    report, origins = pathlib.Path(sys.argv[1]).resolve(), sys.argv[2:]
    cache = {origin: {} for origin in origins}
    log = []
    for turn in range(14):
        found = graph(report.with_name("frontend-graph.json"))
        files = [path for path in found["files"] if not path.startswith(".lowpoly/") and not path.endswith(FORBIDDEN)]
        guesses = sorted({guess for path in found["absent"] for guess in names(path)})
        every = sorted(path for path in set(files) | set(guesses) if NEWEST or not (STAGE / path).is_file())
        folders = {path.rsplit("/", 1)[0] for path in every if "/" in path}
        with ThreadPoolExecutor(len(origins)) as pool:
            list(pool.map(lambda origin: listing(origin, folders, cache), origins))
        changed = lay(every, found["absent"], cache, origins, log)
        print("turn", turn, "files", len(files), "absent", len(found["absent"]), "changed", changed, flush=True)
        if not changed:
            break
    final = graph(report.with_name("frontend-graph.json"))
    report.write_text(json.dumps({"lay": log, "absent": final["absent"], "unresolved": final["unresolved"], "files": len(final["files"])}, ensure_ascii=False, indent=1))
    print("still absent:", *final["absent"], sep="\n  ")
