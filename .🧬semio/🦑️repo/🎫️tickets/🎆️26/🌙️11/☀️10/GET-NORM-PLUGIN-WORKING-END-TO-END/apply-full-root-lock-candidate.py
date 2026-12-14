from pathlib import Path
import argparse
import hashlib
import os
import tarfile
import tempfile
import tomllib

parser = argparse.ArgumentParser()
parser.add_argument("overlay", type=Path)
parser.add_argument("--apply", action="store_true")
args = parser.parse_args()
root = Path.cwd()
manifest = root / "Cargo.toml"
lock = root / "Cargo.lock"
old_digest = "e59c0e32cbb33bbea61a87e35bf804c1a2e3b35e419742915d0d380539dfcdb7"
new_digest = "6a7a44ec87d67b17448c7546634effd120cb08043ddcdb310118b399fce3525f"
manifest_digest = "d8ff754d0f933f33a5b54887150cdf613202f202fa79531b754fbfdc94739e84"
expected_closure = "c273374e94003bd86c32668de7b2d8b1d76280beab538090a0fecfe3ada7ee7f"
archive = Path.home() / ".local/share/semio/source-recovery/root-and-framework-lock-cohort-2026-12-13-0004.tgz"

def sha(data):
    return hashlib.sha256(data).hexdigest()

def packages(data):
    rows = tomllib.loads(data.decode())["package"]
    return {(r["name"], r["version"], r.get("source")): r for r in rows}

def verify_closure():
    source = manifest.read_bytes()
    assert sha(source) == manifest_digest and (args.overlay / "Cargo.toml").read_bytes() == source
    members = tomllib.loads(source.decode())["workspace"]["members"]
    assert len(members) == 916
    digest = hashlib.sha256()
    for member in members:
        path = Path(member) / "Cargo.toml"
        data = (root / path).read_bytes()
        assert (args.overlay / path).read_bytes() == data, path
        digest.update(str(path).encode())
        digest.update(b"\0")
        digest.update(hashlib.sha256(data).digest())
    assert digest.hexdigest() == expected_closure

assert args.overlay.resolve() != root
with tarfile.open(archive, "r:gz") as backup:
    assert sha(backup.extractfile("live/Cargo.toml").read()) == manifest_digest
    before = backup.extractfile("live/Cargo.lock").read()
assert sha(before) == old_digest
candidate = (args.overlay / "Cargo.lock").read_bytes()
assert sha(candidate) == new_digest
old, new = packages(before), packages(candidate)
assert len(old) == 2035 and len(new) == 2042 and old.keys() <= new.keys()
assert all(k[2] is None for k in new.keys() - old.keys())
assert all(old[k] == new[k] for k in old if k[2] is not None)
verify_closure()
live = lock.read_bytes()
assert sha(live) in (old_digest, new_digest)
print("Validated 916 manifests and confirmed seven local package additions with no external package changes.")
if args.apply and live != candidate:
    scratch = Path(__file__).resolve().parent / "🗑️generated"
    scratch.mkdir(exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=scratch, delete=False) as out:
        path = Path(out.name)
        out.write(candidate)
        out.flush()
        os.fsync(out.fileno())
    try:
        path.chmod(lock.stat().st_mode & 0o777)
        verify_closure()
        assert lock.read_bytes() == before
        os.replace(path, lock)
    finally:
        path.unlink(missing_ok=True)
    assert lock.read_bytes() == candidate
    print("Applied the verified full-workspace Cargo.lock.")
