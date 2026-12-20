from pathlib import Path
import datetime, hashlib, json, os, secrets, stat, sys

ticket = Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS")
source = Path(os.environ.get("SEMIO_BACKUP_SOURCE", ".cache/f/lost"))
if sys.platform == "darwin":
    default_base = Path.home() / "Library/Application Support/semio/recovery"
elif os.name == "nt":
    default_base = Path(os.environ["LOCALAPPDATA"]) / "semio/recovery"
else:
    default_base = Path(os.environ.get("XDG_DATA_HOME", str(Path.home() / ".local/share"))) / "semio/recovery"
base = Path(os.environ.get("SEMIO_BACKUP_BASE", str(default_base)))
report = Path(os.environ.get("SEMIO_BACKUP_REPORT", str(ticket / "📝️durable-lost-backup.md")))
base.mkdir(parents=True, exist_ok=True, mode=0o700)
folder = base / ("g1-m18-lost-" + datetime.datetime.now(datetime.timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + secrets.token_hex(4))
folder.mkdir(mode=0o700)
files, directories = [], []
for current, dirs, names in os.walk(source, followlinks=False):
    for name in sorted(dirs):
        path = Path(current) / name
        if not stat.S_ISDIR(path.lstat().st_mode):
            raise SystemExit("Non-directory entry: " + str(path))
        directories.append(str(path.relative_to(source)))
    for name in sorted(names):
        path = Path(current) / name
        info = path.lstat()
        if not stat.S_ISREG(info.st_mode):
            raise SystemExit("Non-regular entry: " + str(path))
        files.append((path, info))
records, saved = [], {}
for index, (path, initial) in enumerate(files, 1):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(1024 * 1024):
            digest.update(chunk)
    sha = digest.hexdigest()
    current = path.stat()
    stamp = lambda value: (value.st_dev, value.st_ino, value.st_size, value.st_mtime_ns)
    if stamp(initial) != stamp(current):
        raise SystemExit("Source changed: " + str(path))
    target = folder / sha
    if sha not in saved:
        fd = os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        copied = hashlib.sha256()
        with path.open("rb") as reader, os.fdopen(fd, "wb") as writer:
            while chunk := reader.read(1024 * 1024):
                copied.update(chunk)
                writer.write(chunk)
            writer.flush()
            os.fsync(writer.fileno())
        if copied.hexdigest() != sha or stamp(initial) != stamp(path.stat()):
            raise SystemExit("Source changed during copy: " + str(path))
        saved[sha] = initial.st_size
    records.append({"path": str(path.relative_to(source)), "sha256": sha, "bytes": initial.st_size, "mode": stat.S_IMODE(initial.st_mode), "mtimeNs": initial.st_mtime_ns})
    if index % 100 == 0:
        print("Copied %d of %d recovery files" % (index, len(files)), flush=True)
manifest = {"version": 1, "source": str(source.resolve()), "directories": directories, "files": records}
fd = os.open(folder / "manifest.json", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
with os.fdopen(fd, "w", encoding="utf8") as writer:
    json.dump(manifest, writer, ensure_ascii=False, separators=(",", ":"))
    writer.write("\n")
    writer.flush()
    os.fsync(writer.fileno())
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
report.write_text("# Durable Lost-Area Backup\n\nCreated `%s` with %d file records, %d distinct content blobs and %d directory records. Files and manifest were fsynced; backup and parent directory fsync results: %s. Each source file was checked for changes while read. The live lost area can change after enumeration; compare it again. This local backup does not prove semantic reconciliation or protect against device failure.\n" % (folder, len(records), len(saved), len(directories), synced))
print("Backup %s: %d files, %d distinct blobs, %d directories" % (folder, len(records), len(saved), len(directories)), flush=True)
