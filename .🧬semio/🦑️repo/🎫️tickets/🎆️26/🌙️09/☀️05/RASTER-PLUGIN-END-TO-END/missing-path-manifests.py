"""🧭️ Lists Cargo path dependencies and workspace members whose Cargo.toml is missing, across every workspace manifest in the repository.

Usage: python3 -I missing-path-manifests.py <repository-root> [--count]
"""
import os
import re
import sys

SKIP = {".git", ".cache", "node_modules", "target", ".🧬semio", "🗑️generated"}
PATH = re.compile(r'path\s*=\s*"([^"]+)"')
MEMBER = re.compile(r'^\s*"([^"]+)",?\s*$', re.M)


def manifests(root):
    for directory, children, files in os.walk(root):
        children[:] = [c for c in children if c not in SKIP]
        if "Cargo.toml" in files:
            yield os.path.join(directory, "Cargo.toml")


def missing(root):
    found = set()
    for manifest in manifests(root):
        base = os.path.dirname(manifest)
        try:
            text = open(manifest, encoding="utf-8").read()
        except OSError:
            continue
        targets = PATH.findall(text)
        if "[workspace]" in text and "members" in text:
            block = text.split("members", 1)[1].split("]", 1)[0]
            targets += [m for m in MEMBER.findall(block) if "*" not in m]
        for target in targets:
            if target.endswith(".rs"):
                continue
            path = os.path.normpath(os.path.join(base, target))
            if not path.endswith("Cargo.toml"):
                path = os.path.join(path, "Cargo.toml")
            if not os.path.isfile(path):
                found.add(os.path.relpath(path, root))
    return sorted(found)


if __name__ == "__main__":
    root = sys.argv[1]
    result = missing(root)
    if "--count" in sys.argv:
        print(len(result))
    else:
        print("\n".join(result))
