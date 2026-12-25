"""🛰️ Brings the TypeScript page sources of the private copy ~/.lp/src to the state of another fleet machine while this machine's replica is behind; reads only, over the fleet mesh, and never writes the live tree. Usage: lowpoly-mesh-sync.py <origin> <folder> [<folder> ...]"""
import base64, json, os, pathlib, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

COPY, ROOT = pathlib.Path.home() / ".lp/src", pathlib.Path(__file__).resolve().parents[7]
KIND, SKIP = re.compile(r"\.(ts|tsx|css|json|mjs|js|svg|html)$"), re.compile(r"node_modules|tests|generated|oracles|^target$|^dist$|wgpu|🦀️rust")
origin, folders = sys.argv[1], sys.argv[2:]


def call(verb, request):
    for _ in range(3):
        run = subprocess.run(["perl", "-e", "alarm 60; exec @ARGV", "repo", "--language=en", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, cwd=ROOT)
        try:
            return json.JSONDecoder().raw_decode(run.stdout[run.stdout.index("{"):])[0]["result"]
        except (ValueError, KeyError):
            continue
    raise SystemExit(f"{origin} does not answer {verb}")


def chunks(items, size):
    return [items[start:start + size] for start in range(0, len(items), size)]


wanted, level = [], folders
with ThreadPoolExecutor(3) as pool:
    while level:
        below = []
        for answer in pool.map(lambda part: call("listing", {"dirs": part}), chunks(level, 24)):
            below += answer.get("rest", [])
            for row in answer["rows"]:
                for name, kind, size, changed, *_ in row.get("entries", []):
                    path = f"{row['dir']}/{name}"
                    if kind == "d" and not SKIP.search(name):
                        below.append(path)
                    elif kind == "f" and KIND.search(name) and ".test." not in name:
                        local = COPY / path
                        if not local.exists() or local.stat().st_size != size or (changed / 1000 > local.stat().st_mtime + 2):
                            wanted.append(path)
        level = below
    print(len(wanted), "candidates")
    changed = 0
    for answer in pool.map(lambda part: call("read", {"paths": part}), chunks(wanted, 8)):
        for row in answer["rows"]:
            if "base64" not in row:
                print("not read", row)
                continue
            body, local = base64.b64decode(row["base64"]), COPY / row["path"]
            if not local.exists() or local.read_bytes() != body:
                local.parent.mkdir(parents=True, exist_ok=True)
                local.write_bytes(body)
                os.utime(local, (row["mtimeMs"] / 1000, row["mtimeMs"] / 1000))
                changed += 1
print(changed, "files brought over from", origin)
