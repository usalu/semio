"""🛰️ Compares a list of worktree files with the hub replica (argv = list file, optional --apply) and replaces the ones that are older here by the exact hub bytes."""
import base64, hashlib, json, os, subprocess, sys
from pathlib import Path

workspace = Path.cwd().resolve()
ticket = Path(__file__).resolve().parent.parent
apply = "--apply" in sys.argv
files = [line for line in Path(sys.argv[1]).read_text().splitlines() if line]


def call(verb, request):
    process = subprocess.run(["repo", "fleet", "mesh", "call", "g1-server", verb, "--input=-", "--json"], input=json.dumps(request, ensure_ascii=False), capture_output=True, text=True, timeout=180)
    start = next((i for i in range(len(process.stdout)) if process.stdout.startswith('{"ok"', i)), -1)
    if start < 0:
        raise SystemExit(f"Fleet {verb} returned {process.returncode}: {process.stdout[-400:]} {process.stderr[-400:]}")
    answer = json.JSONDecoder().raw_decode(process.stdout[start:])[0]
    if not answer.get("ok"):
        raise SystemExit(f"Fleet {verb} refused: {json.dumps(answer, ensure_ascii=False)[:800]}")
    return answer["result"]


wanted = set(files)
pending = sorted({os.path.dirname(name) for name in files})
hub = {}
while pending:
    batch, pending = pending[:200], pending[200:]
    result = call("listing", {"dirs": batch})
    for row in result["rows"]:
        for name, kind, size, mtime in row["entries"]:
            path = f"{row['dir']}/{name}" if row["dir"] else name
            if path in wanted and kind == "f":
                hub[path] = (size, mtime)
    if result["rest"]:
        pending = list(result["rest"]) + pending
    if result.get("truncated"):
        print("TRUNCATED", result["truncated"][:5])

older, newer, absent = [], [], []
for name in files:
    local = (workspace / name).stat()
    if name not in hub:
        absent.append(name)
        continue
    size, mtime = hub[name]
    delta = mtime - local.st_mtime * 1000
    if size == local.st_size and abs(delta) < 2000:
        continue
    (older if delta > 0 else newer).append(name)
print(f"files {len(files)}; hub-listed {len(hub)}; hub-newer candidates {len(older)}; local-newer-and-different {len(newer)}; not on hub {len(absent)}")

replaced, same = [], 0
backups = ticket / "🗑️generated" / "replica-backups"
for offset in range(0, len(older), 40):
    result = call("read", {"paths": older[offset:offset + 40]})
    queue = older[offset:offset + 40]
    rows = list(result["rows"])
    while result.get("rest"):
        result = call("read", {"paths": list(result["rest"])})
        rows += result["rows"]
    for row in rows:
        target = workspace / row["path"]
        data = base64.b64decode(row["base64"], validate=True)
        if hashlib.sha256(data).hexdigest() != row["sha256"]:
            raise SystemExit(f"Hub content differs from its inventory: {row['path']}")
        current = target.read_bytes()
        if current == data:
            same += 1
            continue
        replaced.append(row["path"])
        if apply:
            backups.mkdir(parents=True, exist_ok=True)
            (backups / (hashlib.sha256(row["path"].encode()).hexdigest()[:12] + ".local")).write_bytes(current)
            if target.read_bytes() == current:
                target.write_bytes(data)
print(f"{'replaced' if apply else 'differ and older here'} {len(replaced)}; same content {same}")
for name in replaced:
    print("OLDER", name)
for name in newer:
    print("LOCAL-NEWER", name)
for name in absent[:40]:
    print("ABSENT", name)
