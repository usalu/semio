"""🔍️ Compares files of this checkout with other fleet machines. Usage: store-replay-compare.py <out-dir> <dir>..."""
import base64, hashlib, json, os, subprocess, sys

out, roots = sys.argv[1], sys.argv[2:]

def call(origin, verb, request):
    run = subprocess.run(["repo", "fleet", "mesh", "call", origin, verb, "--input=-", "--json"], input=json.dumps(request), capture_output=True, text=True)
    line = next((l for l in run.stdout.splitlines() if l.startswith('{"ok"')), None)
    if line is None:
        raise RuntimeError(run.stdout[-300:] + run.stderr[-300:])
    return json.loads(line)["result"]

dirs, files = [], []
for root in roots:
    if os.path.isfile(root):
        files.append(root)
        continue
    for base, _, names in os.walk(root):
        dirs.append(base)
for origin in ["g1-server", "g1-m14", "g1-m15", "g1-m10"]:
    suspects, seen = list(files), 0
    pending = list(dirs)
    while pending:
        chunk, pending = pending[:100], pending[100:]
        result = call(origin, "listing", {"dirs": chunk})
        pending = result.get("rest", []) + pending
        for row in result["rows"]:
            for name, kind, size, mtime in row.get("entries", []):
                if kind != "f" or not name.endswith((".rs", ".json", ".ts")):
                    continue
                p = os.path.join(row["dir"], name)
                seen += 1
                if not os.path.exists(p) or os.path.getsize(p) != size or mtime / 1000 > os.path.getmtime(p) + 120:
                    suspects.append(p)
    differ = []
    for i in range(0, len(suspects), 20):
        for row in call(origin, "read", {"paths": suspects[i:i + 20]})["rows"]:
            p = row["path"]
            ours = hashlib.sha256(open(p, "rb").read()).hexdigest() if os.path.exists(p) else None
            if row.get("sha256") != ours and "base64" in row:
                differ.append((p, row.get("mtimeMs"), row.get("bytes")))
                target = os.path.join(out, origin, p)
                os.makedirs(os.path.dirname(target), exist_ok=True)
                open(target, "wb").write(base64.b64decode(row["base64"]))
    print(f"== {origin}: {seen} files listed, {len(suspects)} read, {len(differ)} differ", flush=True)
    for p, m, b in differ:
        st = os.stat(p) if os.path.exists(p) else None
        print(f"   {p}\n      theirs {b} B @ {int(m or 0)} | ours {st.st_size if st else '-'} B @ {int(st.st_mtime * 1000) if st else '-'}", flush=True)
