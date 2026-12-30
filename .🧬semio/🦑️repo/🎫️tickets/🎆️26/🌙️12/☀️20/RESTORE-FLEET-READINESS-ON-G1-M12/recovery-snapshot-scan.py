"""📌 Read only the bounded envelope of a named checkpoint snapshot."""

import json
import os
from pathlib import Path
import runpy
import stat
import sys

ticket = Path(__file__).parent
scanner = runpy.run_path(str(ticket / "snapshot-cut-scope.py"))
identity = scanner["identity"]


def unique_object(pairs):
    """🔑 Decode cursor maps and rows without silently replacing duplicate keys."""
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError("duplicate key in snapshot value")
        obj[key] = value
    return obj


def invalid_literal(value):
    """🔢 Refuse non-JSON numeric values."""
    raise ValueError("invalid numeric literal")


class BoundedSnapshotReader(scanner["Reader"]):
    def __init__(self, stream, progress, maximum):
        super().__init__(stream, progress, maximum)
        self.json = json.JSONDecoder(object_pairs_hook=unique_object, parse_constant=invalid_literal)


def main():
    """🧊 Stream a stable file and return only trusted scanner evidence."""
    path = Path(sys.argv[1])
    limit = int(sys.argv[2])
    if not 0 < limit <= scanner["MAX_SNAPSHOT"]:
        raise ValueError("invalid snapshot byte bound")
    scoped = sys.argv[3:] == ["--paths"]
    if sys.argv[3:] and not scoped:
        raise ValueError("unexpected snapshot scanner argument")
    paths = []
    if scoped:
        raw = sys.stdin.buffer.read(1024*1024+1)
        if len(raw) > 1024*1024:
            raise ValueError("path selection byte bound")
        paths = json.loads(raw,object_pairs_hook=unique_object,parse_constant=invalid_literal)
        if type(paths) is not list or not 1<=len(paths)<=1024 or any(type(name) is not str or not 1<=len(name.encode())<=1024 for name in paths) or len(set(paths))!=len(paths):
            raise ValueError("path selection shape")
    retained = 0

    def validate_selected(name,entry):
        """📏 Keep even a malformed selected snapshot bounded before validation."""
        nonlocal retained
        size = len(json.dumps(entry,ensure_ascii=False,separators=(",",":")).encode())
        retained += size + len(name.encode())
        if size > 16*1024 or retained > 7*1024*1024:
            raise ValueError("scoped snapshot output budget")

    first = path.lstat()
    if not stat.S_ISREG(first.st_mode) or first.st_size != limit:
        raise ValueError("snapshot size or type differs")
    descriptor = os.open(path, os.O_RDONLY | getattr(os, "O_NOFOLLOW", 0) | getattr(os, "O_BINARY", 0))
    with os.fdopen(descriptor, "rb", buffering=0) as stream:
        if identity(os.fstat(stream.fileno())) != identity(first):
            raise ValueError("snapshot changed on open")
        result = scanner["scope"](stream,set(paths),lambda _:None,lambda stream,progress:BoundedSnapshotReader(stream,progress,limit),validate_selected)
        if result["bytes"] != limit or identity(os.fstat(stream.fileno())) != identity(first):
            raise ValueError("snapshot changed while observed")
    if identity(path.lstat()) != identity(first):
        raise ValueError("snapshot changed before observation completed")
    keys=("bytes","sha256","manifestRows","metadata","rows") if scoped else ("bytes","sha256","manifestRows","metadata")
    response=json.dumps({key:result[key] for key in keys},ensure_ascii=False,separators=(",",":"))
    if len(response.encode()) > 8*1024*1024-1:
        raise ValueError("snapshot response exceeds byte budget")
    print(response)


if __name__ == "__main__":
    main()
