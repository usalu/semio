"""Applies one patch of this ticket to the live tree with `patch`, never with git: a dry run first, the files it changes are copied aside, then it is applied. `python3 🩹️apply-patch.py <patch file name> [--check]`; `--back <backup folder>` puts the copies back and removes the files the patch created."""
import os, shutil, subprocess, sys, time

TICKET = os.path.dirname(os.path.abspath(__file__))
ROOT = TICKET[:TICKET.index("/.🧬semio/")]
BACKUPS = os.path.expanduser("~/semio-draw-backup-2026-12-23/before-patch")

def targets(patch):
    lines = open(patch, encoding="utf8").read().split("\n")
    return [(old == "--- /dev/null", new[len("+++ b/"):]) for old, new in zip(lines, lines[1:]) if old.startswith("--- ") and new.startswith("+++ b/")]

def run(patch, *flags):
    return subprocess.run(["patch", "-p1", "-N", "-d", ROOT, "-i", patch, *flags]).returncode

def back(folder):
    for name in open(os.path.join(folder, "created.txt"), encoding="utf8").read().split("\n"):
        if name and os.path.exists(os.path.join(ROOT, name)): os.remove(os.path.join(ROOT, name))
    for directory, _, files in os.walk(os.path.join(folder, "files")):
        for file in files:
            held = os.path.join(directory, file)
            shutil.copyfile(held, os.path.join(ROOT, os.path.relpath(held, os.path.join(folder, "files"))))
    print("restored from", folder)

if sys.argv[1] == "--back":
    back(sys.argv[2])
    sys.exit(0)
patch = os.path.join(TICKET, sys.argv[1])
rows = targets(patch)
if not rows: sys.exit("no files named in " + patch)
if run(patch, "--dry-run") != 0: sys.exit("the patch does not apply; nothing was changed")
if "--check" in sys.argv: sys.exit(0)
folder = os.path.join(BACKUPS, time.strftime("%H%M%S") + "-" + str(os.getpid()))
os.makedirs(os.path.join(folder, "files"))
for created, name in rows:
    if not created:
        target = os.path.join(folder, "files", name)
        os.makedirs(os.path.dirname(target), exist_ok=True)
        shutil.copyfile(os.path.join(ROOT, name), target)
open(os.path.join(folder, "created.txt"), "w", encoding="utf8").write("\n".join(name for created, name in rows if created))
print("backup", folder)
sys.exit(run(patch))
