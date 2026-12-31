"""🐍️ The independent model of a paced folder copy: `copy <source> <target>` copies with shutil (links stay links), `list <folder>` prints what a folder holds as JSON: path, kind, rights, modification second and content or link text."""
import json, os, shutil, stat, sys

def rows(root):
    found = []
    for base, names, files in os.walk(root):
        for name in names + files:
            path = os.path.join(base, name); held = os.lstat(path); relative = os.path.relpath(path, root).replace(os.sep, "/")
            if stat.S_ISLNK(held.st_mode): found.append([relative, "link", os.readlink(path)])
            elif stat.S_ISDIR(held.st_mode): found.append([relative, "folder", oct(stat.S_IMODE(held.st_mode)), int(held.st_mtime)])
            else:
                with open(path, "rb") as file: found.append([relative, "file", oct(stat.S_IMODE(held.st_mode)), int(held.st_mtime), file.read().decode("utf8")])
    return sorted(found)

if sys.argv[1] == "copy": shutil.copytree(sys.argv[2], sys.argv[3], symlinks=True)
else: json.dump(rows(sys.argv[2]), sys.stdout)
