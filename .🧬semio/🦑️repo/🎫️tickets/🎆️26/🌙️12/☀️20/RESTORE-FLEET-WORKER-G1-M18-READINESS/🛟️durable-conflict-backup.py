from pathlib import Path
import datetime, hashlib, json, os, re, secrets, sys

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
rows = re.findall(r"\| `([^`]+)` \| `([0-9a-f]{64})` \| `([^`]+)` \|", (ticket / "📝️conflict-local-backup.md").read_text())
if not rows:
    raise SystemExit("No indexed conflict copies")
if sys.platform == "darwin":
    base = Path.home() / "Library/Application Support/semio/recovery"
elif os.name == "nt":
    base = Path(os.environ["LOCALAPPDATA"]) / "semio/recovery"
else:
    base = Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share"))) / "semio/recovery"
base.mkdir(parents=True, exist_ok=True, mode=0o700)
folder = base / ("g1-m18-conflicts-" + datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + secrets.token_hex(4))
folder.mkdir(mode=0o700)
unique = {sha: source for _, sha, source in rows}
completed = {}
for index, (sha, source) in enumerate(unique.items(), 1):
    data = Path(source).read_bytes()
    if hashlib.sha256(data).hexdigest() != sha:
        raise SystemExit("Source digest mismatch: " + sha)
    target = folder / sha
    fd = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "wb") as output:
        output.write(data)
        output.flush()
        os.fsync(output.fileno())
    if hashlib.sha256(target.read_bytes()).hexdigest() != sha:
        raise SystemExit("Backup digest mismatch: " + sha)
    completed[sha] = len(data)
    if index % 50 == 0:
        print("Durably copied %d of %d" % (index, len(unique)), flush=True)
manifest = {"version": 1, "origin": "g1-m18", "files": completed, "conflicts": [{"path": path, "sha256": sha} for path, sha, _ in rows]}
fd = os.open(folder / "manifest.json", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
with os.fdopen(fd, "w", encoding="utf8") as output:
    json.dump(manifest, output, ensure_ascii=False, separators=(",", ":"))
    output.write("\n")
    output.flush()
    os.fsync(output.fileno())
try:
    fd = os.open(folder, os.O_RDONLY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)
    directory_synced = True
except OSError:
    directory_synced = False
(ticket / "📝️durable-conflict-backup.md").write_text("# Durable Local Conflict Backup\n\nCreated `%s` with %d distinct SHA-256 verified copies, %d original path records and a manifest. File contents and the manifest were flushed with fsync; directory fsync succeeded: %s. This local backup is outside the replica cache. It does not cover the separately unlocated historical digests and does not prove semantic reconciliation.\n" % (folder, len(completed), len(rows), directory_synced))
print("Backup %s: %d copies, %d path records, directory fsync %s" % (folder, len(completed), len(rows), directory_synced), flush=True)
