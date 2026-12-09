"""🩹️ Restores files that a crash left all-NUL from the content-addressed blobs of the fleet store.

Usage: python -I restore-torn-files.py <worktree> <store root> <verify.json> [--apply]
Takes the `content` drifts of `replica verify --json`. It restores a path only when all of these hold: the local file is non-empty and every byte is 0, the store blob `<store>/v1/blobs/<sha[:2]>/<sha>` of the expected sha256 exists, and that blob hashes to its name. The blob is written to a temporary file next to the target and renamed over it. Afterwards the replica finds the content it already recorded and publishes nothing. Without --apply it only prints the plan.
See ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/README.md (Verify, Writes)
"""
import hashlib
import json
import os
import sys


def main():
    """🩹️ Plans or applies the restore and prints one line per drifted path."""
    sys.stdout.reconfigure(encoding="utf-8")
    worktree, store, report = sys.argv[1], sys.argv[2], sys.argv[3]
    apply = "--apply" in sys.argv[4:]
    drift = json.load(open(report, encoding="utf8"))["drift"]
    restored = skipped = 0
    for item in drift:
        if item.get("kind") != "content" or not item.get("expected"):
            continue
        path, sha = item["path"], item["expected"]
        target = os.path.join(worktree, *path.split("/"))
        try:
            data = open(target, "rb").read()
        except OSError as error:
            print(f"skip {path}: {error}")
            skipped += 1
            continue
        if not data or data.count(0) != len(data):
            print(f"skip {path}: not all-NUL (a real local edit, left alone)")
            skipped += 1
            continue
        blob = os.path.join(store, "v1", "blobs", sha[:2], sha)
        try:
            body = open(blob, "rb").read()
        except OSError as error:
            print(f"skip {path}: blob {sha} unreadable: {error}")
            skipped += 1
            continue
        if hashlib.sha256(body).hexdigest() != sha:
            print(f"skip {path}: blob {sha} does not hash to its name")
            skipped += 1
            continue
        if apply:
            temporary = target + ".restore-tmp"
            with open(temporary, "wb") as handle:
                handle.write(body)
                handle.flush()
                os.fsync(handle.fileno())
            os.replace(temporary, target)
        print(f"{'restored' if apply else 'would restore'} {path} ({len(data)} NUL bytes -> {len(body)} bytes, {sha[:12]})")
        restored += 1
    print(f"{restored} {'restored' if apply else 'to restore'}, {skipped} skipped")


if __name__ == "__main__":
    main()
