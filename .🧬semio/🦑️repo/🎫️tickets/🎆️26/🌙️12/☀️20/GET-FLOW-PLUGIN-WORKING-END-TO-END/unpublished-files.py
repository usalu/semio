"""📬️ Lists (and with --fetch writes) files that a fleet worker holds and this checkout lacks, below the crates whose manifest never arrived: unpublished-files.py <worker> <folder>... [--since=<epoch-ms>] [--fetch], or unpublished-files.py <worker> --paths=<file with one path per line> --fetch; an existing file is never touched"""
import base64, hashlib, json, os, subprocess, sys

os.chdir("/Users/ueli/Documents/semio")
worker, *folders = [a for a in sys.argv[1:] if not a.startswith("--")]
since = next((float(a[8:]) for a in sys.argv if a.startswith("--since=")), 0)
SKIP = {"node_modules", "target", ".cache", ".git", "🤖️generated", "🗑️generated", "dist"}


def call(verb, request):
    run = subprocess.run(["repo", "fleet", "mesh", "call", worker, verb, "--input=-", "--json", "--language=en"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True)
    text = run.stdout[run.stdout.find("{"):]
    try:
        return json.JSONDecoder().raw_decode(text)[0]["result"]
    except (ValueError, KeyError):
        sys.exit(f"{verb} failed: {run.stdout[-600:]} {run.stderr[-600:]}")


queue, missing = list(folders), []
while queue:
    asked, queue = queue[:100], queue[100:]
    answer = call("listing", {"dirs": asked})
    queue += answer.get("rest", [])
    answer.get("truncated") and print("truncated:", answer["truncated"])
    for row in answer["rows"]:
        for name, kind, size, modified, *_ in row["entries"]:
            path = f'{row["dir"]}/{name}'
            if kind == "d" and name not in SKIP:
                queue.append(path)
            elif kind == "f" and not os.path.lexists(path) and modified >= since and not name.startswith("._") and name != ".DS_Store":
                missing.append((path, size, modified))
listed = next((a[8:] for a in sys.argv if a.startswith("--paths=")), None)
if listed:
    missing = [(p, 0, 0) for p in open(listed, encoding="utf-8").read().splitlines() if p and not os.path.lexists(p)]
for path, size, modified in sorted(missing):
    print(size, path)
print(len(missing), "files are on", worker, "and not here")
if "--fetch" in sys.argv:
    paths = [path for path, *_ in missing]
    while paths:
        answer = call("read", {"paths": paths[:40]})
        done = set()
        for row in answer["rows"]:
            body = base64.b64decode(row["base64"])
            assert hashlib.sha256(body).hexdigest() == row["sha256"], row["path"]
            done.add(row["path"])
            if not os.path.lexists(row["path"]):
                os.makedirs(os.path.dirname(row["path"]), exist_ok=True)
                with open(row["path"], "xb") as target:
                    target.write(body)
        if not done:
            sys.exit("nothing could be read")
        paths = [path for path in paths if path not in done]
