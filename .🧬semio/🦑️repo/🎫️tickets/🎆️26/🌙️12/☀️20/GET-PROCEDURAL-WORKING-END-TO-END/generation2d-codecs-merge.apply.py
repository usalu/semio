"""🩹️ Idempotently re-applies `generation2d-codecs-merge.patch`, file by file, to the checkout.

Usage: python3 generation2d-codecs-merge.apply.py <repository root> [--check]
"""
import os, subprocess, sys

root, check = os.path.abspath(sys.argv[1]), "--check" in sys.argv
patch = os.path.join(os.path.dirname(os.path.abspath(__file__)), "generation2d-codecs-merge.patch")
chunks = []
for line in open(patch, encoding="utf8").read().splitlines(keepends=True):
    if line.startswith("--- a/"):
        chunks.append([line[6:].rstrip("\n").split("\t")[0], ""])
    chunks[-1][1] += line


def run(text, *options):
    return subprocess.run(["patch", "-p1", "--batch", "--force", "--fuzz=2", "--no-backup-if-mismatch", "--reject-file=-", *options], cwd=root, input=text, text=True, capture_output=True).returncode == 0


failed, manifests = [], False
for path, text in chunks:
    if run(text, "--dry-run", "--reverse"):
        print("present ", path)
    elif run(text, "--dry-run"):
        if not check:
            run(text)
            manifests = manifests or path.endswith("Cargo.toml")
        print("applies " if check else "applied ", path)
    else:
        failed.append(path)
        print("CONFLICT", path)
if manifests:
    print("manifests changed: run refresh-locks.sh")
sys.exit(1 if failed else 0)
