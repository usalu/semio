from pathlib import Path
import datetime, hashlib, json, os, re, secrets, sys

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
audit = Path(os.environ.get("SEMIO_AUDIT_NOTE", str(ticket / "📝️ledger-durable-audit.md")))
report = Path(os.environ.get("SEMIO_BACKUP_REPORT", str(ticket / "📝️durable-ledger-backup.md")))
label = os.environ.get("SEMIO_BACKUP_LABEL", "g1-m18-ledger")
if not re.fullmatch(r"[a-z0-9-]+", label):
    raise SystemExit("Invalid backup label")
rows = re.findall(r"- `([^`]+)` — `([0-9a-f]{64})` — store `([^`]+)`", audit.read_text())
if not rows:
    raise SystemExit("No ledger versions to back up")
if sys.platform == "darwin":
    base = Path.home() / "Library/Application Support/semio/recovery"
elif os.name == "nt":
    base = Path(os.environ["LOCALAPPDATA"]) / "semio/recovery"
else:
    base = Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share"))) / "semio/recovery"
base.mkdir(parents=True, exist_ok=True, mode=0o700)
folder = base / (label + "-" + datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + secrets.token_hex(4))
folder.mkdir(mode=0o700)
files = {}
for path, sha, source in rows:
    data = Path(source).read_bytes()
    if hashlib.sha256(data).hexdigest() != sha:
        raise SystemExit("Source digest mismatch: " + sha)
    if sha in files:
        continue
    target = folder / sha
    fd = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
    with os.fdopen(fd, "wb") as output:
        output.write(data)
        output.flush()
        os.fsync(output.fileno())
    if hashlib.sha256(target.read_bytes()).hexdigest() != sha:
        raise SystemExit("Backup digest mismatch: " + sha)
    files[sha] = len(data)
manifest = {"version": 1, "origin": "g1-m18", "files": files, "entries": [{"path": path, "sha256": sha} for path, sha, _ in rows]}
fd = os.open(folder / "manifest.json", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
with os.fdopen(fd, "w", encoding="utf8") as output:
    json.dump(manifest, output, ensure_ascii=False, separators=(",", ":"))
    output.write("\n")
    output.flush()
    os.fsync(output.fileno())
synced = []
for path in (folder, base):
    try:
        fd = os.open(path, os.O_RDONLY)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)
        synced.append(True)
    except OSError:
        synced.append(False)
report.write_text("# Durable Ledger Backup\n\nCreated `%s` with %d SHA-256 verified blobs for %d recorded paths. Blob files and manifest were fsynced; backup and parent directory fsync results: %s. This is a local copy outside the replica cache; it does not recover the 17 separately unlocated versions or establish semantic reconciliation.\n" % (folder, len(files), len(rows), synced))
print("Backup %s: %d blobs, %d paths" % (folder, len(files), len(rows)))
