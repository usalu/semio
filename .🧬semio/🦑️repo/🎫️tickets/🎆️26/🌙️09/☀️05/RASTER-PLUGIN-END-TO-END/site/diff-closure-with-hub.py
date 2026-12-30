"""🔬️ Reads every listed worktree file from the hub and stores the ones whose bytes differ (argv = list file, output folder); nothing in the worktree changes."""
import base64, hashlib, json, subprocess, sys
from pathlib import Path

workspace = Path.cwd().resolve()
files = [line for line in Path(sys.argv[1]).read_text().splitlines() if line]
out = Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
start_at = int(sys.argv[3]) if len(sys.argv) > 3 else 0
index = json.loads((out / "index.json").read_text()) if start_at else []
pending = files[start_at:]
while pending:
    batch, pending = pending[:200], pending[200:]
    process = subprocess.run(["repo", "fleet", "mesh", "call", "g1-server", "read", "--input=-", "--json"], input=json.dumps({"paths": batch}, ensure_ascii=False), capture_output=True, text=True, timeout=180)
    start = next((i for i in range(len(process.stdout)) if process.stdout.startswith('{"ok"', i)), -1)
    if start < 0:
        raise SystemExit(f"Fleet read returned {process.returncode}: {process.stdout[-400:]} {process.stderr[-400:]}")
    result = json.JSONDecoder().raw_decode(process.stdout[start:])[0]["result"]
    for position, row in enumerate(result["rows"]):
        if "\ufffd" in row["path"]:
            row["path"] = batch[position]
        if "base64" not in row:
            print("NO-CONTENT", row, flush=True)
            continue
        local = (workspace / row["path"]).read_bytes()
        if hashlib.sha256(local).hexdigest() == row["sha256"]:
            continue
        data = base64.b64decode(row["base64"], validate=True)
        key = hashlib.sha256(row["path"].encode()).hexdigest()[:12]
        (out / (key + ".hub")).write_bytes(data)
        hub_lines, local_lines = set(data.decode("utf-8", "replace").splitlines()), set(local.decode("utf-8", "replace").splitlines())
        entry = {"path": row["path"], "key": key, "hubNewer": row["mtimeMs"] > (workspace / row["path"]).stat().st_mtime * 1000, "hubOnlyLines": len(hub_lines - local_lines), "localOnlyLines": len(local_lines - hub_lines), "hubBytes": len(data), "localBytes": len(local), "localSha": hashlib.sha256(local).hexdigest(), "hubMtimeMs": row["mtimeMs"], "localMtimeMs": (workspace / row["path"]).stat().st_mtime * 1000}
        index.append(entry)
        print("DIFF", "hub-newer" if entry["hubNewer"] else "local-newer", entry["hubOnlyLines"], entry["localOnlyLines"], row["path"], flush=True)
    if result.get("rest"):
        pending = list(result["rest"]) + pending
    (out / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=1))
    print("PROGRESS", len(files) - len(pending), len(files), len(index), flush=True)
