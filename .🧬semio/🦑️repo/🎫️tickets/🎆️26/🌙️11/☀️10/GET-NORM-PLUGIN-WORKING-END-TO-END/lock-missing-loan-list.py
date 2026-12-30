"""🔒️ Lists every Cargo.lock whose `semio-framework-dsl-record-receiving-owned` entry lacks `semio-framework-value-native-decoding-loan`. Read only.

Usage: python3 -I lock-missing-loan-list.py [REPOSITORY]
"""
import os, re, sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.getcwd()
ENTRY = re.compile(r'name = "semio-framework-dsl-record-receiving-owned"\n(?:(?!\n\[\[package\]\]|\n\n).)*', re.S)
SKIP = {"node_modules", "target", ".git", ".cache", "🗑️generated", "🎫️tickets"}
found = []
for directory, folders, files in os.walk(ROOT):
    folders[:] = [f for f in folders if f not in SKIP]
    if "Cargo.lock" not in files:
        continue
    path = os.path.join(directory, "Cargo.lock")
    entry = ENTRY.search(open(path, encoding="utf-8").read())
    if entry and '"semio-framework-value-native-decoding-loan' not in entry.group(0):
        found.append(os.path.relpath(path, ROOT))
print("\n".join(sorted(found)))
print(f"{len(found)} lock files lack the line", file=sys.stderr)
