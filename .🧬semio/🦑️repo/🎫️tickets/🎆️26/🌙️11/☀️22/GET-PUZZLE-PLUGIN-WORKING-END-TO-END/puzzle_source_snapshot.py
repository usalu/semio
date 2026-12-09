"""📸 Materialize an immutable content-addressed source tree so a build compiles bytes that no peer edit can change."""

from hashlib import sha256
import os
from pathlib import Path
import re
import subprocess

SNAPSHOT_ROOTS = ("🌎️hub", "🧰️framework", "✏️s")
EXCLUDED = re.compile(r"(?:^|/)(?:node_modules|__pycache__|target|🗑️generated|\.git)(?:/|$)")
SNAPSHOT_FILES = ("rust-toolchain.toml", ".cargo/config.toml", "Cargo.toml", "Cargo.lock", "package.json", "📋️project.json")


def snapshot_base(root, lane):
    """📍 Place a lane's snapshot at a short stable path outside the ticket, so mirrored sources stay within the 256-character path contract and Cargo's path-keyed cache stays warm."""
    return root / ".cache/s" / lane


def listed_paths(root, extras):
    """📋 List tracked, untracked and ignored generated files below the snapshot roots plus fixed files and extras."""
    names = set()
    for scope in (("--cached", "--others"), ("--others", "--ignored")):
        listing = subprocess.check_output(
            ["git", "ls-files", "-z", *scope, "--exclude-standard", "--", *SNAPSHOT_ROOTS], cwd=root,
        ).decode("utf-8")
        names.update(name for name in listing.split("\0") if name and not EXCLUDED.search(name))
    names.update(SNAPSHOT_FILES)
    names.update(Path(extra).relative_to(root).as_posix() for extra in extras)
    return sorted(names)


def store_blob(cas, data):
    """🧱 Store bytes once under their SHA-256 as a read-only blob and return the digest and path."""
    digest = sha256(data).hexdigest()
    blob = cas / digest[:2] / digest
    if not blob.exists():
        blob.parent.mkdir(parents=True, exist_ok=True)
        temporary = blob.with_name(f"{digest}.{os.getpid()}.tmp")
        temporary.write_bytes(data)
        temporary.chmod(0o444)
        os.replace(temporary, blob)
    return digest, blob


def link_blob(blob, target):
    """🔗 Point target at blob by hard link, replacing anything else and keeping an already correct link."""
    try:
        if os.path.samefile(blob, target):
            return
    except FileNotFoundError:
        pass
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.is_symlink() or target.exists():
        target.unlink()
    os.link(blob, target)


def materialize(root, base, extras=()):
    """📸 Sync base/tree to the live sources, reading each file exactly once, and return the tree and its digests."""
    cas = base / "cas"
    tree = base / "tree"
    names = listed_paths(root, extras)
    digests = {}
    for name in names:
        try:
            data = (root / name).read_bytes()
        except (FileNotFoundError, IsADirectoryError):
            continue
        digest, blob = store_blob(cas, data)
        digests[name] = digest
        link_blob(blob, tree / name)
    kept = set(digests)
    for top in (*SNAPSHOT_ROOTS, ".cargo"):
        for directory, _, files in os.walk(tree / top):
            for file in files:
                path = Path(directory) / file
                if path.relative_to(tree).as_posix() not in kept:
                    path.unlink()
    return tree, digests
