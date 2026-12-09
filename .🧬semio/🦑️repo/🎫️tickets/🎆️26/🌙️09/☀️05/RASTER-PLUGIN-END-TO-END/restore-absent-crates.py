"""🩹 Recreates tracked files of crate directories that are absent from disk, from git HEAD, never overwriting an existing file.

Reads crate manifests (one Cargo.toml path per line) from a file and restores each crate directory's tracked files that do not exist.
Usage: python3 -I restore-absent-crates.py <repository-root> <manifest-list> [--dry]
"""
import os
import subprocess
import sys


def tracked(root, directory):
    if directory.startswith("..") or "?" in directory or not directory:
        return []
    out = subprocess.run(["git", "-c", "core.quotepath=false", "ls-tree", "-r", "-z", "--name-only", "HEAD", "--", directory], cwd=root, capture_output=True).stdout
    return [p.decode("utf-8") for p in out.split(b"\0") if p]


def restore(root, manifests, dry):
    written = 0
    for manifest in manifests:
        crate = os.path.dirname(os.path.dirname(os.path.dirname(manifest))) if manifest.endswith("📦️packages/🦀️rust/Cargo.toml") else os.path.dirname(manifest)
        for path in tracked(root, crate):
            target = os.path.join(root, path)
            if os.path.lexists(target):
                continue
            if not dry:
                blob = subprocess.run(["git", "show", f"HEAD:{path}"], cwd=root, capture_output=True, check=True).stdout
                os.makedirs(os.path.dirname(target), exist_ok=True)
                with open(target, "xb") as handle:
                    handle.write(blob)
            written += 1
            print(path)
    return written


if __name__ == "__main__":
    root, listing = sys.argv[1], sys.argv[2]
    manifests = [line.strip() for line in open(listing, encoding="utf-8") if line.strip()]
    print(f"{restore(root, manifests, '--dry' in sys.argv)} files", file=sys.stderr)
