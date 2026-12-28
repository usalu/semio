"""🧹️ Archive verified, inactive Block stage entries before reclaiming compiler space."""

from datetime import datetime, timezone
from hashlib import file_digest
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import tarfile


STAGES = Path.home() / ".l/3f08/x/p-16c1dec9/m/components/stages"
OLD_ENTRIES = (
    "transpile/052094d6c628a1b1dc372febd411fe8fc81b28481e89abaa0409e4151f59417a",
    "optimize/3807c79ca4e87e25f43c6e2dbaabe204b9a05e63782d02dc9922d52fbde7fda7",
    "transpile/352fd345e6ef1a51b84e3df483cb2ce7d253728d5a278ccb306fabab024d0e28",
    "optimize/c14cb86b89f7c0db6aa871c84112b3a682e291a476069b782ba33eca26520dfe",
)
CUTOFF = datetime(2026, 12, 27, 18, tzinfo=timezone.utc).timestamp()
FREE_TARGET = 4 * 1024**3 + 64 * 1024**2
MANIFEST = "🧾️entry.json"


def no_readers(entry):
    """🔒️ Verify that a stage has no open directory or file handles."""
    probe = subprocess.run(["/usr/sbin/lsof", "-Fn", "+D", str(entry)], capture_output=True)
    if probe.returncode != 1 or probe.stdout or probe.stderr:
        raise RuntimeError(f"Stage is open or could not be checked: {entry}")


def digest(path):
    """🧾️ Return the SHA-256 of a file without retaining its bytes."""
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def roster(entry):
    """📇️ Check immutable entry metadata and its exact recorded files."""
    if entry.resolve() != entry:
        raise ValueError(f"Unexpected symlink in {entry}")
    marker = entry / MANIFEST
    manifest = json.loads(marker.read_bytes())
    if manifest["version"] != 1 or manifest["digest"] != entry.name or manifest["key"]["stage"] != entry.parent.name:
        raise ValueError(f"Stage receipt identity differs: {entry}")
    checksums = {row["path"]: (row["bytes"], row["sha256"]) for row in manifest["files"]}
    if len(checksums) != len(manifest["files"]) or MANIFEST in checksums:
        raise ValueError(f"Invalid stage roster: {entry}")
    checksums[MANIFEST] = (marker.stat().st_size, digest(marker))
    identities = {}
    for path in entry.rglob("*"):
        info = path.lstat()
        if stat.S_ISDIR(info.st_mode):
            continue
        name = path.relative_to(entry).as_posix()
        if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1 or info.st_mtime >= CUTOFF:
            raise ValueError(f"Stage file is linked, unusual or recent: {path}")
        if (info.st_size, digest(path)) != checksums[name]:
            raise ValueError(f"Stage receipt differs for {path}")
        identities[name] = (info.st_ino, info.st_size, info.st_ctime_ns, info.st_mtime_ns)
    if identities.keys() != checksums.keys():
        raise ValueError(f"Stage file roster differs: {entry}")
    return checksums, identities


def main():
    """📦️ Archive and recheck stale entries before detaching them individually."""
    before = shutil.disk_usage(STAGES).free
    if before >= FREE_TARGET:
        print(f"Compiler volume already has adequate free space: {before} bytes")
        return
    archive = Path(__file__).parent / "🗑️generated/cache-recovery/block-stage-cache-20261227.tar.gz"
    archive.parent.mkdir(parents=True, exist_ok=True)
    if archive.exists() or archive.parent.stat().st_dev == STAGES.stat().st_dev:
        raise RuntimeError(f"Archive already exists or would be stored on the compiler volume: {archive}")
    entries = {}
    for relative in OLD_ENTRIES:
        entry = STAGES / relative
        no_readers(entry)
        entries[relative] = roster(entry)
    temporary = archive.with_suffix(".partial")
    with tarfile.open(temporary, "x:gz", compresslevel=1) as output:
        for relative in entries:
            output.add(STAGES / relative, arcname=relative)
    expected = {f"{entry}/{name}": detail for entry, (files, _) in entries.items() for name, detail in files.items()}
    with tarfile.open(temporary, "r:gz") as proof:
        for member in proof:
            if member.isdir():
                continue
            if not member.isfile():
                raise RuntimeError(f"Unexpected stage archive entry: {member.name}")
            size, checksum = expected.pop(member.name)
            with proof.extractfile(member) as content:
                if member.size != size or file_digest(content, "sha256").hexdigest() != checksum:
                    raise RuntimeError(f"Archive verification failed: {member.name}")
    if expected:
        raise RuntimeError("The verified archive is incomplete")
    temporary.rename(archive)
    print(f"Verified rollback archive {archive}", flush=True)

    for relative, expected_roster in entries.items():
        if shutil.disk_usage(STAGES).free >= FREE_TARGET:
            break
        entry = STAGES / relative
        if roster(entry) != expected_roster:
            raise RuntimeError(f"Stage changed while archiving it: {entry}")
        no_readers(entry)
        retired = entry.with_name(f".retired-block-{entry.name}-{os.getpid()}")
        entry.rename(retired)
        shutil.rmtree(retired)
        print(f"Retired {relative}", flush=True)
    print(f"Compiler free bytes before/after: {before}/{shutil.disk_usage(STAGES).free}")


if __name__ == "__main__":
    main()
