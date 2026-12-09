"""🕸️ Lists missing Cargo.toml files in the transitive path-dependency closure of one workspace manifest (its members plus their path dependencies).

Usage: python3 -I missing-closure-manifests.py <workspace Cargo.toml> [--count]
"""
import os
import re
import sys

PATH = re.compile(r'path\s*=\s*"([^"]+)"')
MEMBER = re.compile(r'^\s*"([^"]+)",?\s*$', re.M)


def targets(manifest, text):
    base = os.path.dirname(manifest)
    found = [t for t in PATH.findall(text) if not t.endswith(".rs")]
    if "[workspace]" in text and "members" in text:
        block = text.split("members", 1)[1].split("]", 1)[0]
        found += [m for m in MEMBER.findall(block) if "*" not in m]
    for target in found:
        path = os.path.normpath(os.path.join(base, target))
        yield path if path.endswith("Cargo.toml") else os.path.join(path, "Cargo.toml")


def closure(root):
    seen, missing, queue = set(), set(), [os.path.abspath(root)]
    while queue:
        manifest = queue.pop()
        if manifest in seen:
            continue
        seen.add(manifest)
        if not os.path.isfile(manifest):
            missing.add(manifest)
            continue
        queue.extend(targets(manifest, open(manifest, encoding="utf-8").read()))
    return len(seen), sorted(missing)


if __name__ == "__main__":
    total, missing = closure(sys.argv[1])
    if "--count" in sys.argv:
        print(f"{len(missing)} of {total}")
    else:
        print("\n".join(os.path.relpath(m) for m in missing))
