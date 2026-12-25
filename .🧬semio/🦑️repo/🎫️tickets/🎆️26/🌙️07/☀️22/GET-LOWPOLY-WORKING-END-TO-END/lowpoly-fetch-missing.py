"""📥️ Completes the private page copy ~/.lp/src: finds relative TypeScript imports without a file, reads the file or its folder from another fleet machine with the read-only mesh verbs, and lays it into ~/.lp/overlay and the copy. Usage: lowpoly-fetch-missing.py [<origin> ...]"""
import base64, json, os, pathlib, re, subprocess, sys

COPY, OVERLAY = pathlib.Path.home() / ".lp/src", pathlib.Path.home() / ".lp/overlay"
ORIGINS = sys.argv[1:] or ["g1-m17", "g1-m01", "g1-m21", "g1-m02", "g1-m08"]
PARTS = ["🧰️framework/🔨️modules", "🧰️framework/📦️packages", "🧰️framework/🛍️products/💻️os", "✏️s/🧑‍💻dev/🎭️variants/💠️lowpoly", "✏️s/🔌️plugins/💠️lowpoly"]
SKIP = re.compile(r"node_modules|/dist/|/target/|tests|generated|oracles|vendor|bindings|\\u|flow_core|probe\.mjs|/🌉️mcp/")


def missing():
    found = {}
    for part in PARTS:
        for folder, folders, names in os.walk(COPY / part):
            folders[:] = [name for name in folders if not SKIP.search(name + "/")]
            for name in names:
                if not name.endswith((".ts", ".tsx")) or ".test." in name:
                    continue
                path = os.path.join(folder, name)
                for target in re.findall(r'(?:from|import)\s*\(?\s*"(\.{1,2}/[^"?]+)"', open(path, errors="ignore").read()):
                    full = os.path.normpath(os.path.join(folder, target))
                    if not SKIP.search(target) and not any(os.path.exists(full + end) for end in ("", ".ts", ".tsx", ".js", ".json")):
                        found[os.path.relpath(full, COPY)] = path
    return found


def call(origin, verb, request):
    run = subprocess.run(["perl", "-e", "alarm 40; exec @ARGV", "repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, cwd=pathlib.Path(__file__).resolve().parents[7])
    try:
        return json.JSONDecoder().raw_decode(run.stdout[run.stdout.index("{"):])[0].get("result", {}).get("rows", [])
    except ValueError:
        return []


def store(row):
    for root in (OVERLAY, COPY):
        path = root / row["path"]
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(base64.b64decode(row["base64"]))


def folder(origin, path):
    for row in call(origin, "listing", {"dirs": [path]}):
        entries = row.get("entries", [])
        files = [f"{path}/{entry[0]}" for entry in entries if entry[1] == "f"]
        for start in range(0, len(files), 6):
            for read in call(origin, "read", {"paths": files[start:start + 6]}):
                if "base64" in read:
                    store(read)
        for entry in entries:
            if entry[1] == "d" and "tests" not in entry[0]:
                folder(origin, f"{path}/{entry[0]}")


for _ in range(8):
    gaps = missing()
    if not gaps:
        break
    before = set(gaps)
    for path in sorted(before):
        for origin in ORIGINS:
            whole = not (COPY / os.path.dirname(path)).exists()
            for row in call(origin, "read", {"paths": [path]}):
                if "base64" in row:
                    store(row)
            if whole and (COPY / path).exists():
                folder(origin, os.path.dirname(path))
            if (COPY / path).exists():
                print("fetched", path, "from", origin)
                break
    if set(missing()) >= before:
        break
gaps = missing()
for path, importer in gaps.items():
    print("missing", path, "for", os.path.relpath(importer, COPY))
sys.exit(1 if gaps else 0)
