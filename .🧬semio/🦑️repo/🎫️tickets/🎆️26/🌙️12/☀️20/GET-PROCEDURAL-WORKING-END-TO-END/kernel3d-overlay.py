"""🪞️ Builds a scratch copy of the files that stacks B, C and D touch, with the stacks applied, for reading checks; the live tree is not changed.

Usage (repo root): python3 kernel3d-overlay.py <empty target folder> [<patch name to leave out>...]
Writes <target>/post/<path> (after all patches) and <target>/stages/<patch>/<path> (state right after that patch).
"""
import os, re, shutil, subprocess, sys

here = os.path.dirname(os.path.abspath(__file__))
root = os.getcwd()
target = os.path.abspath(sys.argv[1])
skip = set(sys.argv[2:])
entries = [entry for stack in "bcd" for entry in re.search(r'PATCHES_%s="\n(.*?)"' % stack.upper(), open(os.path.join(here, "generation3d-next", f"apply-{stack}.sh"), encoding="utf8").read(), re.S)[1].split()]
post = os.path.join(target, "post")
for entry in entries:
    optional = entry.endswith("?")
    area, name = entry.rstrip("?").split(":")
    path = os.path.join(here, {"3d": "generation3d-next", "2d": "generation2d-next", "flow": "flow-extensions-next"}[area], name + ".patch")
    if not os.path.exists(path):
        assert optional, path
        continue
    if name in skip:
        continue
    files = sorted({match for match in re.findall(r"^(?:\+\+\+|---) [^/\t\n]+/([^\t\n]+)", open(path, encoding="utf8").read(), re.M)})
    for file in files:
        copy = os.path.join(post, file)
        if not os.path.exists(copy) and os.path.exists(os.path.join(root, file)):
            os.makedirs(os.path.dirname(copy), exist_ok=True)
            shutil.copy(os.path.join(root, file), copy)
    os.makedirs(post, exist_ok=True)
    run = subprocess.run(["patch", "-p1", "-f", "-F0", "-E", "--no-backup-if-mismatch", "-i", path], cwd=post, capture_output=True, text=True)
    print(name, "ok" if not run.returncode else "FAILED\n" + run.stdout + run.stderr)
    for file in files:
        if os.path.exists(os.path.join(post, file)):
            staged = os.path.join(target, "stages", name, file)
            os.makedirs(os.path.dirname(staged), exist_ok=True)
            shutil.copy(os.path.join(post, file), staged)
