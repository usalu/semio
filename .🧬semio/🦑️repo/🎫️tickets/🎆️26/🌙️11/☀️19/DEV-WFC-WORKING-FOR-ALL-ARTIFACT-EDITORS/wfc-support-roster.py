"""🔎 Independently inventory activation support and validate its published manifests."""
import json
import os
import stat
import struct
import sys
from pathlib import Path

PREVIEW = "🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim"
SHARD = "🧵️shard"
FONT = "🔤️guestslim-typst-fonts.bin"
MARKER = ".semio-artifact.json"

def require(condition, message):
    if not condition:
        raise ValueError(message)

def identity(st):
    return (st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns)

def regular(path):
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, f"physical regular file required: {path}")
    return info

def inventory(root, owner, required):
    root = Path(root)
    before = root.lstat()
    require(stat.S_ISDIR(before.st_mode), f"physical directory required: {root}")
    names = set()
    for folder, dirs, files in os.walk(root, followlinks=False):
        for name in dirs:
            info = (Path(folder) / name).lstat()
            require(stat.S_ISDIR(info.st_mode), "symlink or non-directory in support")
        for name in files:
            path = Path(folder) / name
            regular(path)
            local = path.relative_to(root).as_posix()
            require(local not in names and local and all(part not in ("", ".", "..") for part in local.split("/")) and "\\" not in local and ":" not in local, "invalid support path")
            names.add(local)
    require(MARKER in names, f"missing support manifest: {root}")
    marker = root / MARKER
    old = regular(marker)
    with marker.open("rb") as file:
        require(identity(old) == identity(os.fstat(file.fileno())), "manifest changed at open")
        value = json.load(file)
        require(identity(old) == identity(os.fstat(file.fileno())), "manifest changed during read")
    require(identity(old) == identity(marker.lstat()), "manifest changed after read")
    require(isinstance(value, dict) and set(value) == {"version", "owner", "files"} and value["version"] == 1 and value["owner"] == owner, "support manifest owner/schema")
    declared = value["files"]
    require(isinstance(declared, list) and all(isinstance(name, str) for name in declared) and len(set(declared)) == len(declared), "invalid support manifest roster")
    require(set(declared) == names - {MARKER} and required.issubset(set(declared)), "support manifest roster differs")
    require(identity(before) == identity(root.lstat()), "support root changed during inventory")
    return names

def font(path):
    before = regular(path)
    require(4 <= before.st_size <= 134217728, "invalid font asset size")
    with path.open("rb") as file:
        require(identity(before) == identity(os.fstat(file.fileno())), "font changed at open")
        count = struct.unpack("<I", file.read(4))[0]
        require(1 <= count <= 1024, "invalid font count")
        offset = 4
        for _ in range(count):
            data = file.read(4)
            require(len(data) == 4, "missing font extent")
            size = struct.unpack("<I", data)[0]
            offset += 4
            require(size >= 12 and size <= before.st_size - offset, "invalid font extent")
            file.seek(size, os.SEEK_CUR)
            offset += size
        require(offset == before.st_size and identity(before) == identity(os.fstat(file.fileno())), "font extent or identity changed")
    require(identity(before) == identity(path.lstat()), "font changed after read")

require(len(sys.argv) in (3, 4), "usage: python wfc-support-roster.py MODULES_ROOT FONT_ROOT [OUTPUT.json]")
modules, font_root = map(Path, sys.argv[1:3])
preview = inventory(modules / PREVIEW, "browser-support:preview2", {"cli.js"})
shard = inventory(modules / SHARD, "browser-support:shard", {"🟨️shard-worker.js"})
font_names = inventory(font_root, "infinite:fonts", {FONT})
require(font_names == {MARKER, FONT}, "font publication roster differs")
font(font_root / FONT)
names = [PREVIEW + "/" + name for name in preview] + [SHARD + "/" + name for name in shard] + [FONT]
result = json.dumps(sorted(names, key=lambda value: value.encode("utf-16-be")), ensure_ascii=False, indent=2) + "\n"
if len(sys.argv) == 4:
    output = Path(sys.argv[3])
    temporary = output.with_name(output.name + ".tmp-" + str(os.getpid()))
    try:
        with temporary.open("x", encoding="utf-8") as file:
            file.write(result)
        os.replace(temporary, output)
    finally:
        temporary.unlink(missing_ok=True)
else:
    sys.stdout.write(result)
