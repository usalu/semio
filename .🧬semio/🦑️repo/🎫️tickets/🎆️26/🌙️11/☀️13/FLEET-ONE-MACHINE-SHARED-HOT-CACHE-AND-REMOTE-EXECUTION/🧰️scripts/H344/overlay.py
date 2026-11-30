"""Builds a proof overlay of a stage: real directories along the staged paths, copies of the staged files, symlinks to the live tree for everything else. usage: overlay.py <stage tree> <live root> <out>"""
import os, shutil, sys

tree, live, out = sys.argv[1:4]
node = {}
for base, _dirs, names in os.walk(tree):
    for name in names:
        parts = os.path.relpath(os.path.join(base, name), tree).split(os.sep)
        cursor = node
        for part in parts[:-1]: cursor = cursor.setdefault(part, {})
        cursor[parts[-1]] = os.path.join(base, name)

def make(spec, live_dir, out_dir):
    os.makedirs(out_dir, exist_ok=True)
    listed = os.listdir(live_dir) if os.path.isdir(live_dir) else []
    for entry in listed:
        if entry not in spec: os.symlink(os.path.join(live_dir, entry), os.path.join(out_dir, entry))
    for entry, value in spec.items():
        target = os.path.join(out_dir, entry)
        if isinstance(value, dict): make(value, os.path.join(live_dir, entry), target)
        else: shutil.copy2(value, target)

if os.path.exists(out): shutil.rmtree(out)
make(node, live, out)
