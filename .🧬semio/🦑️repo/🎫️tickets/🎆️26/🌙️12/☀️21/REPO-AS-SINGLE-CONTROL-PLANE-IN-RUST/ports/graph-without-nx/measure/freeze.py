"""🧊️ One frozen copy of the tree as copy-on-write clones, so two producer builds read the same bytes. Reads the live tree only.

usage, from the live root: python3 -I freeze.py <new folder>
"""
import ctypes
import os
import subprocess
import sys

target = sys.argv[1]
if os.path.exists(target):
    raise SystemExit("the folder exists already")


def listed(*arguments):
    return subprocess.run(["git", "ls-files", "-z", *arguments], capture_output=True, check=True).stdout.decode().split("\0")


rows = set(listed("-co", "--exclude-standard"))
rows |= {path for path in listed("-o", "-i", "--exclude-standard") if any(part in path for part in ("/🤖️generated/", "/🔤️tokens/", "/🕸️bindings/")) and "node_modules/" not in path and "/target" not in path}
rows = {path for path in rows if "🎫️tickets/" not in path}
library = ctypes.CDLL(None, use_errno=True)
library.clonefile.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int]


def clone(path):
    os.makedirs(os.path.dirname(os.path.join(target, path)), exist_ok=True)
    if library.clonefile(path.encode(), os.path.join(target, path).encode(), 1) != 0:
        raise SystemExit(f"clone failed ({ctypes.get_errno()}): {path}")


os.makedirs(target)
files = 0
for path in sorted(rows):
    if path and not path.endswith((".orig", ".rej")) and os.path.isfile(path) and not os.path.islink(path):
        clone(path)
        files += 1
if os.path.isdir("node_modules"):
    clone("node_modules")
print(f"frozen {files} files")
