"""📦 Capture the actual framework workspace in a private, independently verifiable source view."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile

root = Path.cwd().resolve()
source = Path(sys.argv[1])
receipt = Path(sys.argv[2])
ticket = Path(__file__).resolve().parent
staging = source.with_name(source.name + ".stage")
maximum = 2 * 1024**3
watermark = Path.home() / "Library/Caches/semio/host-capacity/warden/disk-watermark.json"


def authored_paths():
    def paths(flags):
        output = subprocess.run(["/usr/bin/git", "ls-files", "-z", *flags], cwd=root,
                                capture_output=True, check=True, timeout=60).stdout
        return {os.fsdecode(name) for name in output.split(b"\0") if name}

    top = {name for name in paths(["-c"]) if "/" not in name}
    sources = paths(["-c", "-o", "--exclude-standard", "--", "🧰️framework", "✏️s", ".cargo", ".devcontainer", ".storybook"])
    return sorted((name for name in top | sources if os.path.lexists(root / name)), key=os.fsencode)


def mark(facts):
    return (facts.st_dev, facts.st_ino, facts.st_mode, facts.st_nlink, facts.st_size,
            facts.st_mtime_ns, facts.st_ctime_ns)


def take(name, before, previous):
    origin = root / name
    target = staging / name
    if (".." in Path(name).parts or Path(name).is_absolute() or len(str(target)) > 256
            or origin.parent.resolve() != origin.parent or target.parent.resolve() != target.parent):
        raise ValueError(f"Unbounded Source path {name}")
    target.parent.mkdir(parents=True, exist_ok=True)
    if stat.S_ISLNK(before.st_mode):
        link = os.readlink(origin)
        if mark(origin.lstat()) != mark(before):
            return None
        if not (target.is_symlink() and os.readlink(target) == link):
            if os.path.lexists(target):
                target.unlink()
            target.symlink_to(link)
        return {"path": name, "link": link}
    if not stat.S_ISREG(before.st_mode) or before.st_size > maximum:
        raise ValueError(f"Nonordinary Source path {name}")
    if previous is not None and previous.get("bytes") == before.st_size and previous.get("mode") == stat.S_IMODE(before.st_mode):
        digest = hashlib.sha256()
        with os.fdopen(os.open(origin, os.O_RDONLY | os.O_NOFOLLOW), "rb") as descriptor:
            if mark(os.fstat(descriptor.fileno())) != mark(before):
                return None
            while block := descriptor.read(256 * 1024):
                digest.update(block)
            if mark(os.fstat(descriptor.fileno())) != mark(before) or mark(origin.lstat()) != mark(before):
                return None
        if digest.hexdigest() == previous.get("sha256"):
            return previous
    with tempfile.NamedTemporaryFile(dir=target.parent, prefix=".capture-", delete=False) as output:
        staged = Path(output.name)
        digest = hashlib.sha256()
        try:
            with os.fdopen(os.open(origin, os.O_RDONLY | os.O_NOFOLLOW), "rb") as descriptor:
                if mark(os.fstat(descriptor.fileno())) != mark(before):
                    return None
                while block := descriptor.read(256 * 1024):
                    digest.update(block)
                    output.write(block)
                if mark(os.fstat(descriptor.fileno())) != mark(before) or mark(origin.lstat()) != mark(before):
                    return None
            output.flush()
            perm = stat.S_IMODE(before.st_mode)
            os.fchmod(output.fileno(), perm)
            os.replace(staged, target)
        finally:
            staged.unlink(missing_ok=True)
    return {"path": name, "bytes": before.st_size, "sha256": digest.hexdigest(), "mode": perm}



def seal(files):
    size = sum(record.get("bytes", 0) for record in files)
    names = {row["path"] for row in files}
    assert size <= maximum and len(names) == len(files) <= 200000
    assert {"AGENTS.md", "package.json", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml",
            "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts"} <= names
    revision = json.dumps({"version": 1, "files": files}, ensure_ascii=False, separators=(",", ":")).encode()
    staging.rename(source)
    with receipt.open("xb") as file:
        file.write(revision)
    print(f"Verified Source view {hashlib.sha256(revision).hexdigest()} has {len(files)} paths / {size} bytes")


def observed_stage():
    files = []
    for path in sorted(staging.rglob("*"), key=os.fsencode):
        facts = path.lstat()
        if stat.S_ISDIR(facts.st_mode):
            continue
        name = path.relative_to(staging).as_posix()
        assert len(str(path)) <= 256 and not path.name.startswith(".capture-")
        if stat.S_ISLNK(facts.st_mode):
            record = {"path": name, "link": os.readlink(path)}
        else:
            assert stat.S_ISREG(facts.st_mode) and facts.st_size <= maximum
            with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW), "rb") as descriptor:
                assert mark(os.fstat(descriptor.fileno())) == mark(facts)
                digest = hashlib.file_digest(descriptor, "sha256").hexdigest()
                assert mark(os.fstat(descriptor.fileno())) == mark(facts)
            record = {"path": name, "bytes": facts.st_size, "sha256": digest, "mode": stat.S_IMODE(facts.st_mode)}
        assert mark(path.lstat()) == mark(facts)
        files.append(record)
    return files


assert source.is_absolute() and source.parent == Path("/Volumes/semio-input-proof")
assert receipt.parent == ticket / "🗑️generated"
assert not source.exists() and not receipt.exists()
if sys.argv[3:] == ["--seal-staged"]:
    assert staging.is_dir() and not staging.is_symlink()
    seal(observed_stage())
    sys.exit(0)
staging.mkdir()
saved = {}
if len(sys.argv) > 3:
    baseline, baseline_receipt = map(Path, sys.argv[3:5])
    assert len(sys.argv) == 5 and baseline.parent == source.parent and baseline_receipt.parent == receipt.parent
    assert baseline.is_dir() and not baseline.is_symlink()
    original = json.loads(baseline_receipt.read_bytes())
    assert original["version"] == 1 and len(original["files"]) <= 200000
    assert all(not Path(row["path"]).is_absolute() and ".." not in Path(row["path"]).parts for row in original["files"])
    subprocess.run(["/bin/cp", "-cRp", str(baseline)+"/.", str(staging)], check=True, timeout=300)
    saved = {record["path"]: (None, record) for record in original["files"]}
for attempt in range(1, 7):
    names = authored_paths()
    current = set(names)
    for removed in saved.keys() - current:
        (staging / removed).unlink()
        del saved[removed]
    changed = False
    floor = json.loads(watermark.read_bytes())["thresholds"]["hardBytes"]
    for index, name in enumerate(names):
        if index % 256 == 0 and shutil.disk_usage(receipt.parent).free < floor:
            raise SystemExit("Host physical disk floor reached during Source capture")
        try:
            before = (root / name).lstat()
            if name in saved and saved[name][0] == mark(before):
                continue
            record = take(name, before, saved[name][1] if name in saved else None)
            if record is None:
                changed = True
            else:
                saved[name] = (mark(before), record)
        except FileNotFoundError:
            changed = True
    for name in names:
        try:
            if name not in saved or mark((root / name).lstat()) != saved[name][0]:
                changed = True
        except FileNotFoundError:
            changed = True
    if not changed and names == authored_paths():
        break
    print(f"Source membership or bytes moved during capture {attempt}; rechecking", flush=True)
else:
    raise SystemExit("No coherent private Source revision was available")

seal([saved[name][1] for name in names])
