"""🩹️ Writes the patch from a frozen source tree to its clone, for the files changed after a reference file was written.
usage: python3 write-splits-patch-2026-12-24.py <base> <clone> <reference file> <patch>"""
import difflib, os, sys

base, clone, reference, patch = sys.argv[1:5]
since = os.path.getmtime(reference)
skip = {"target", "node_modules", ".git", "🗑️generated", ".🧬semio", ".DS_Store"}
changed, directories = set(), []
for folder, names, files in os.walk(clone):
    names[:] = [name for name in names if name not in skip and not os.path.islink(os.path.join(folder, name))]
    relative = os.path.relpath(folder, clone)
    if os.path.getmtime(folder) > since:
        directories.append(relative)
    for name in files:
        path = os.path.join(folder, name)
        if name not in skip and not os.path.islink(path) and os.path.getmtime(path) > since:
            changed.add(os.path.normpath(os.path.join(relative, name)))


def files_below(root, relative):
    for folder, names, files in os.walk(os.path.join(root, relative)):
        names[:] = [name for name in names if name not in skip]
        for name in files:
            if name not in skip:
                yield os.path.normpath(os.path.relpath(os.path.join(folder, name), root))


for relative in directories:
    old = os.path.join(base, relative)
    if not os.path.isdir(old):
        changed.update(files_below(clone, relative))
        continue
    for name in os.listdir(old):
        if name in skip or os.path.exists(os.path.join(clone, relative, name)):
            continue
        gone = os.path.join(relative, name)
        changed.update(files_below(base, gone) if os.path.isdir(os.path.join(base, gone)) else [os.path.normpath(gone)])
for relative in directories:
    for name in os.listdir(os.path.join(clone, relative)):
        if name not in skip and os.path.isdir(os.path.join(clone, relative, name)) and not os.path.exists(os.path.join(base, relative, name)):
            changed.update(files_below(clone, os.path.join(relative, name)))


def lines(root, relative):
    path = os.path.join(root, relative)
    if not os.path.isfile(path):
        return None
    with open(path, "rb") as handle:
        return handle.read().decode("utf-8").splitlines(keepends=True)


out, names = [], []
for relative in sorted(changed):
    old, new = lines(base, relative), lines(clone, relative)
    if old == new:
        continue
    names.append(("A" if old is None else "D" if new is None else "M", relative))
    out.append(f"diff --git a/{relative} b/{relative}\n")
    if old is None:
        out.append("new file mode 100644\n")
    if new is None:
        out.append("deleted file mode 100644\n")
    for line in difflib.unified_diff(old or [], new or [], "/dev/null" if old is None else "a/" + relative, "/dev/null" if new is None else "b/" + relative):
        out.append(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n")
with open(patch, "w", encoding="utf-8", newline="") as handle:
    handle.write("".join(out))
for kind, name in names:
    print(kind, name)
print(len(names), "files")
