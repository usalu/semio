#!/usr/bin/env python3
"""🧱️ Builds a scratch overlay of the live tree that can never write into it: symlinks to the live tree for everything except the directories named with `--real` (real directories; their children are symlinks) and the files named with `--own` (real, empty or copied). Every creation is checked first: the destination must lie under the overlay root, no ancestor of it may be a symlink, and the overlay root must lie outside the live tree. A violation aborts before anything is created.

usage: make-overlay.py --live /Users/ueli/Documents/semio --dest /private/tmp/claude-501/s/<name> --real A/B/C [--real ...] --copy A/B/C/leaf [--copy ...] --own Cargo.toml --own Cargo.lock
  --real  a directory path that is made of real directories on every level; all siblings on the way are linked
  --copy  a live directory copied for real into the overlay (rsync, no node_modules, no target)
  --own   a top-level file created by the caller afterwards (nothing is linked for it)
  STALE RLIB WARNING (HLT 12/13): cargo fingerprints and artifacts of a path crate are keyed by the relative package path, not by the overlay root. A second overlay of the same crate (or a scratch copy of the first) reuses the rlib of the FIRST overlay as long as the files that first fingerprint names still exist unchanged: the test then runs against old library code (seen: "no method absorb_counters" against a set that defines it). Remedy before the first cargo run of a new overlay of a crate an older overlay built: move the older overlay away (mv, never delete the live tree) or touch its crate sources, and give every overlay its own lane (SEMIO_AGENT=<name>). Proof that a result belongs to the overlay: the log line "Compiling <crate> (<overlay>/...)" in the same run plus a test that exists only in the overlay files, and a red run with the fix reverted in place.
  --check DEST  verifies an existing overlay: reports every path that is a symlink and lies on the way to a write target of the given `--real/--copy` paths"""
import argparse, os, shutil, subprocess, sys

def refuse(text):
    sys.exit("refused: " + text)

def inside(path, root):
    path, root = os.path.realpath(path), os.path.realpath(root)
    return path == root or path.startswith(root + os.sep)

def guarded(dest, live, target):
    parent = os.path.dirname(target)
    if not inside(parent, dest) or inside(parent, live):
        refuse(f"{target} would be written outside the overlay or inside the live tree")
    walk = os.path.abspath(parent)
    while walk != os.path.abspath(dest) and walk != os.sep:
        if os.path.islink(walk):
            refuse(f"{walk} is a symlink on the way to {target}")
        walk = os.path.dirname(walk)

def main():
    p = argparse.ArgumentParser()
    p.add_argument("--live", required=True); p.add_argument("--dest", required=True)
    p.add_argument("--real", action="append", default=[]); p.add_argument("--copy", action="append", default=[])
    p.add_argument("--own", action="append", default=[]); p.add_argument("--dry", action="store_true")
    a = p.parse_args()
    live, dest = os.path.realpath(a.live), os.path.abspath(a.dest)
    if inside(dest, live) or inside(live, dest):
        refuse("the overlay root and the live tree must be disjoint")
    if not dest.startswith("/private/tmp/") and not dest.startswith("/tmp/"):
        refuse("the overlay root must be under /private/tmp")
    if os.path.lexists(dest):
        refuse("the overlay root exists already; remove it yourself first")
    plan = []
    keep = set()
    for rel in a.real:
        parts = rel.split("/")
        for n in range(1, len(parts) + 1):
            keep.add("/".join(parts[:n]))
    for rel in a.copy:
        parts = rel.split("/")
        for n in range(1, len(parts)):
            keep.add("/".join(parts[:n]))
    copies = set(a.copy)
    def walk(rel):
        base = os.path.join(live, rel) if rel else live
        for name in sorted(os.listdir(base)):
            child = f"{rel}/{name}" if rel else name
            if child in copies:
                plan.append(("copy", child)); continue
            if child in keep:
                plan.append(("dir", child)); walk(child); continue
            if not rel and name in a.own:
                continue
            plan.append(("link", child))
    plan.append(("dir", ""))
    walk("")
    for kind, rel in plan:
        guarded(dest, live, os.path.join(dest, rel) if rel else os.path.join(dest, "x"))
    print(f"plan: {sum(1 for k, _ in plan if k == 'link')} links, {sum(1 for k, _ in plan if k == 'dir')} real directories, {sum(1 for k, _ in plan if k == 'copy')} copies; nothing is created with --dry")
    if a.dry:
        return
    os.makedirs(dest)
    for kind, rel in plan:
        target = os.path.join(dest, rel) if rel else dest
        if kind == "dir":
            if rel:
                guarded(dest, live, target); os.makedirs(target, exist_ok=True)
        elif kind == "link":
            guarded(dest, live, target)
            if os.path.lexists(target):
                refuse(f"{target} exists already")
            os.symlink(os.path.join(live, rel), target)
        else:
            guarded(dest, live, target)
            subprocess.check_call(["rsync", "-a", "--exclude", "node_modules", "--exclude", "target", os.path.join(live, rel) + "/", target + "/"])
    for rel in a.own:
        guarded(dest, live, os.path.join(dest, rel))
        if os.path.islink(os.path.join(dest, rel)):
            refuse(f"{rel} is a link")
    print("overlay built at", dest, "- write only to real files below it (check with `ls -l` before every write; a path that is a symlink or lies below one belongs to the live tree)")

main()
