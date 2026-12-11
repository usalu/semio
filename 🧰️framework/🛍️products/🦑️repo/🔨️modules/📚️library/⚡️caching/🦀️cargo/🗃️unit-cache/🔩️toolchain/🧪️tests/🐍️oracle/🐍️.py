"""Independent derivation, in Python's standard library only, of the content digests of a toolchain directory. usage: python3 -I oracle.py <sysroot> (JSON {driver, targets} on standard output)."""
import hashlib
import json
import os
import re
import sys

DRIVER = re.compile(r"^(?:rustc(?:\.exe)?|(?:lib)?rustc_driver.*|(?:lib)?LLVM.*|(?:lib)?std-.*\.(?:dylib|so|dll))$")


def file_digest(path):
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def digest_set(root, relatives):
    text = "".join("%s\0%s\n" % (relative, file_digest(os.path.join(root, *relative.split("/")))) for relative in sorted(relatives))
    return hashlib.sha256(text.encode()).hexdigest()


def walk(directory, depth, prefix=""):
    found = []
    try:
        names = os.listdir(directory)
    except OSError:
        return found
    for name in names:
        path = os.path.join(directory, name)
        if os.path.isfile(path):
            found.append(prefix + name)
        elif os.path.isdir(path) and depth > 1:
            found.extend(walk(path, depth - 1, prefix + name + "/"))
    return found


sysroot = sys.argv[1]
driver_files = []
for folder in ("bin", "lib"):
    path = os.path.join(sysroot, folder)
    if os.path.isdir(path):
        driver_files.extend(folder + "/" + name for name in os.listdir(path) if os.path.isfile(os.path.join(path, name)) and DRIVER.match(name))
targets = {}
rustlib = os.path.join(sysroot, "lib", "rustlib")
for target in sorted(os.listdir(rustlib)):
    library = os.path.join(rustlib, target, "lib")
    files = walk(library, 3)
    if files:
        targets[target] = digest_set(library, files)
print(json.dumps({"driver": digest_set(sysroot, driver_files), "targets": targets}))
