"""Reclaim the verified December 14 Rust cache duplicate on this host."""

import os
from pathlib import Path
import plistlib
import shutil
import stat
import subprocess
import time


def identity(path):
    info = path.stat()
    return info.st_dev, info.st_ino


def check_unused(root):
    result = subprocess.run(
        ["repo", "tools", "exec", "--light", "hdiutil", "--", "info", "-plist"],
        capture_output=True, check=True, timeout=20,
    )
    for image in plistlib.loads(result.stdout)["images"]:
        paths = [image.get("image-path", "")]
        paths.extend(entity.get("mount-point", "") for entity in image.get("system-entities", []))
        assert not any(path and Path(path).resolve().is_relative_to(root) for path in paths), image
    result = subprocess.run(
        ["/usr/sbin/lsof", "-nP", "-Fpn"], capture_output=True, encoding="utf-8",
        errors="replace", timeout=25, check=True,
    )
    assert not result.stderr.strip(), result.stderr
    assert not any(line.startswith("n" + str(root)) for line in result.stdout.splitlines()), root


def main():
    cache = Path(".cache/b").resolve(strict=True)
    root = cache / "r.orphan-20261214"
    live = cache / "r"
    live_mount = live / "m"
    assert root.resolve(strict=True) == root and root.is_dir()
    assert identity(root) == (16777234, 448050286), root
    assert root.stat().st_uid == os.getuid()
    assert {path.name for path in root.iterdir()} == {"m", "m2", "m3", "m4", "unpublished-birth"}
    before_live = identity(live), identity(live_mount)
    assert before_live == ((16777234, 450422821), (16777255, 2)), before_live
    for name in ("image.json", "shards.jsonl"):
        assert root.name not in (live / name).read_text(encoding="utf-8"), name
    check_unused(root)

    cutoff = time.time() - 86400
    count = 0
    readonly = []
    for path, directories, files in os.walk(root, followlinks=False):
        folder = Path(path)
        info = folder.lstat()
        assert stat.S_ISDIR(info.st_mode) and info.st_dev == 16777234, folder
        assert info.st_uid == os.getuid() and info.st_mtime < cutoff, folder
        if not info.st_mode & stat.S_IWUSR:
            readonly.append((folder, info.st_mode))
        for name in directories + files:
            child = folder / name
            info = child.lstat()
            assert info.st_dev == 16777234 and info.st_mtime < cutoff, child
            count += 1
        directories[:] = [name for name in directories if not (folder / name).is_symlink()]

    assert identity(root) == (16777234, 448050286), root
    assert (identity(live), identity(live_mount)) == before_live
    check_unused(root)
    free = shutil.disk_usage(cache).free
    for folder, mode in readonly:
        folder.chmod(mode | stat.S_IWUSR)
    shutil.rmtree(root)
    assert not root.exists() and (identity(live), identity(live_mount)) == before_live
    print({"verified_entries": count, "writable_dirs_restored": len(readonly),
           "free_before": free, "free_after": shutil.disk_usage(cache).free,
           "live_cache_identities": before_live})


if __name__ == "__main__":
    main()
