"""🌳 Materialises the tree a patch of stacks B to E sees, in a scratch folder.

Run from the repo root.
  stack-tree.py list                                   entries in apply order
  stack-tree.py tree <dest> <entry>|end [--before] [--skip <entry>]...
                                                       copy every file any pending patch touches, apply up to <entry>
  stack-tree.py diff <before-dest> <after-dest>        print the unified diff between two such trees
Files absent from <dest> are untouched by all pending patches: read them in the live tree.
"""

import os
import re
import shutil
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TICKET = os.path.dirname(HERE)
FOLDERS = {"3d": os.path.join(TICKET, "generation3d-next"), "2d": HERE, "flow": os.path.join(TICKET, "flow-extensions-next")}


def entries():
    found = []
    for letter in "bcde":
        with open(os.path.join(FOLDERS["3d"], f"apply-{letter}.sh"), encoding="utf-8") as script:
            block = re.search(rf'^PATCHES_{letter.upper()}="\n(.*?)^"', script.read(), re.M | re.S).group(1)
        for entry in block.split():
            prefix, name = entry.rstrip("?").split(":", 1)
            path = os.path.join(FOLDERS[prefix], name + ".patch")
            if os.path.isfile(path):
                found.append((f"{prefix}:{name}", path))
            elif not entry.endswith("?"):
                sys.exit(f"missing patch: {path}")
    return found


def touched(patch):
    previous = ""
    with open(patch, encoding="utf-8", errors="surrogateescape") as text:
        for line in text:
            if previous.startswith("--- ") and line.startswith("+++ "):
                for header in (previous, line):
                    path = header[4:].split("\t")[0].strip()
                    if path != "/dev/null":
                        yield path.split("/", 1)[1]
            previous = line


def tree(dest, upto, before, skip):
    stack = entries()
    names = [name for name, _ in stack]
    if upto != "end" and upto not in names:
        sys.exit(f"unknown entry: {upto}")
    stop = len(stack) if upto == "end" else names.index(upto) + (0 if before else 1)
    if os.path.exists(dest) and os.listdir(dest):
        sys.exit(f"destination is not empty: {dest}")
    for file in sorted({file for _, patch in stack for file in touched(patch)}):
        if os.path.isfile(file):
            target = os.path.join(dest, file)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(file, target)
    os.makedirs(dest, exist_ok=True)
    rejected = 0
    for name, patch in stack[:stop]:
        if name in skip:
            continue
        run = subprocess.run(["patch", "-p1", "-f", "-F0", "-E", "--no-backup-if-mismatch", "-i", patch], cwd=dest, capture_output=True, text=True, errors="replace")
        if run.returncode:
            rejected += 1
            print(f"REJECTED {name}\n" + "\n".join(line for line in run.stdout.splitlines() + run.stderr.splitlines() if not line.startswith("patching file")))
    print(f"applied {stop - rejected} of {stop} entries into {dest}")
    return 1 if rejected else 0


def files_of(root):
    return {os.path.relpath(os.path.join(folder, name), root) for folder, _, names in os.walk(root) for name in names if not name.endswith((".rej", ".orig"))}


def diff(before, after):
    for file in sorted(files_of(before) | files_of(after)):
        old, new = os.path.join(before, file), os.path.join(after, file)
        old_label, new_label = "a/" + file, "b/" + file
        if not os.path.isfile(old):
            old, old_label = os.devnull, "/dev/null"
        if not os.path.isfile(new):
            new, new_label = os.devnull, "/dev/null"
        run = subprocess.run(["diff", "-u", "--label", old_label, "--label", new_label, old, new], capture_output=True)
        sys.stdout.buffer.write(run.stdout)


def main(arguments):
    if arguments[:1] == ["list"]:
        print("\n".join(name for name, _ in entries()))
        return 0
    if arguments[:1] == ["tree"] and len(arguments) >= 3:
        rest = arguments[3:]
        skip = {rest[i + 1] for i, word in enumerate(rest) if word == "--skip"}
        return tree(arguments[1], arguments[2], "--before" in rest, skip)
    if arguments[:1] == ["diff"] and len(arguments) == 3:
        diff(arguments[1], arguments[2])
        return 0
    sys.exit(__doc__)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
