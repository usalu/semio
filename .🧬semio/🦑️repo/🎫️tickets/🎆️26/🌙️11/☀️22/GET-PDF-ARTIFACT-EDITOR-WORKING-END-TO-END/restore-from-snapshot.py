"""🩹️ Restores files that a HEAD restore reverted after a run-source snapshot was taken.

A file is restored only when the live copy is byte-identical to its git HEAD blob, it changed after the snapshot,
and the snapshot holds different bytes. Files the snapshot has but the live tree lacks are reported, and are
recreated only with --recreate. Dry run by default; --write applies.
"""
import argparse
import hashlib
import os
import shutil
import subprocess
import sys


def head_blobs(root: str) -> dict[str, str]:
    out = subprocess.run(["git", "-c", "core.quotepath=false", "ls-tree", "-r", "-z", "HEAD"], cwd=root, capture_output=True, check=True).stdout
    rows = {}
    for entry in out.split(b"\0"):
        if not entry:
            continue
        meta, path = entry.split(b"\t", 1)
        rows[path.decode("utf-8")] = meta.split()[2].decode()
    return rows


def blob_sha(path: str) -> str:
    data = open(path, "rb").read()
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("snapshot")
    parser.add_argument("--root", default=os.getcwd())
    parser.add_argument("--since", type=float, required=True)
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--recreate", action="store_true")
    args = parser.parse_args()
    heads = head_blobs(args.root)
    restored, missing = [], []
    for base, dirs, files in os.walk(args.snapshot):
        dirs[:] = [d for d in dirs if d not in ("node_modules", ".git", "target")]
        for name in files:
            snap = os.path.join(base, name)
            rel = os.path.relpath(snap, args.snapshot)
            live = os.path.join(args.root, rel)
            if not os.path.exists(live):
                missing.append(rel)
                if args.write and args.recreate:
                    os.makedirs(os.path.dirname(live), exist_ok=True)
                    shutil.copy2(snap, live)
                continue
            if os.path.getmtime(live) < args.since or rel not in heads:
                continue
            live_sha = blob_sha(live)
            if live_sha != heads[rel] or blob_sha(snap) == live_sha:
                continue
            restored.append(rel)
            if args.write:
                shutil.copyfile(snap, live)
    for rel in restored:
        print("restore", rel)
    for rel in missing:
        print("missing", rel)
    print(f"{len(restored)} restore, {len(missing)} missing", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
