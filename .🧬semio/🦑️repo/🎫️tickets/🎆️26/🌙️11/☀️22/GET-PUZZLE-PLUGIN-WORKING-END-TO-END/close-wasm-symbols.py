"""🔎 Match stripped WebAssembly close-trace functions with Cargo archive objects."""

import mmap
import re
import sys
from pathlib import Path


def leb(data, offset):
    value = shift = 0
    while True:
        byte = data[offset]
        offset += 1
        value |= (byte & 127) << shift
        if byte < 128:
            return value, offset
        shift += 7


def string(data, offset):
    count, start = leb(data, offset)
    return bytes(data[start:start + count]).decode(errors="replace"), start + count


def sections(data, offset, end):
    while offset < end:
        kind = data[offset]
        size, start = leb(data, offset + 1)
        offset = start + size
        yield kind, start, offset


def linking_names(data, offset, end):
    _, offset = leb(data, offset)
    for subsection, offset, _ in sections(data, offset, end):
        if subsection != 8:
            continue
        count, offset = leb(data, offset)
        for _ in range(count):
            kind = data[offset]
            flags, offset = leb(data, offset + 1)
            defined = flags & 0x10 == 0
            if kind == 1:
                _, offset = string(data, offset)
                if defined:
                    for _ in range(3):
                        _, offset = leb(data, offset)
            else:
                index, offset = leb(data, offset)
                if kind != 3 and (defined or flags & 0x40):
                    name, offset = string(data, offset)
                    if kind == 0 and defined:
                        yield index, name


def functions(data, start, end):
    imports = 0
    names = {}
    bodies = []
    for kind, at, stop in sections(data, start + 8, end):
        if kind == 2:
            count, at = leb(data, at)
            for _ in range(count):
                _, at = string(data, at)
                _, at = string(data, at)
                tag = data[at]
                at += 1
                if tag == 0:
                    imports += 1
                    _, at = leb(data, at)
                elif tag == 3:
                    at += 2
                elif tag in (1, 2):
                    flags, at = leb(data, at + (tag == 1))
                    _, at = leb(data, at)
                    if flags & 1:
                        _, at = leb(data, at)
                else:
                    raise ValueError(f"Unsupported import tag {tag}")
        elif kind == 10:
            count, at = leb(data, at)
            for index in range(count):
                size, at = leb(data, at)
                bodies.append((imports + index, at, at + size))
                at += size
        elif kind == 0:
            name, after = string(data, at)
            if name == "linking":
                names.update(linking_names(data, after, stop))
            elif name == "name":
                for subsection, offset, _ in sections(data, after, stop):
                    if subsection == 1:
                        count, offset = leb(data, offset)
                        for _ in range(count):
                            index, offset = leb(data, offset)
                            names[index], offset = string(data, offset)
    return bodies, names


def objects(data):
    at = 8
    names = b""
    while at < len(data):
        name = data[at:at + 16].decode().strip()
        size = int(data[at + 48:at + 58])
        start = at + 60
        end = start + size
        if name == "//":
            names = data[start:end]
        elif data[start:start + 4] == b"\x00asm":
            if name.startswith("/") and name[1:].isdigit():
                name = names[int(name[1:]):].split(b"/\n", 1)[0].decode()
            yield name, start, end
        at = end + size % 2


def fingerprint(body):
    return re.sub(rb"[\x80-\xff]{4}[\x00-\x0f]", b"\x80\x80\x80\x80\x00", body)


def archive_functions(archives):
    for archive in archives:
        with archive.open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
            for name, start, end in objects(data):
                bodies, names = functions(data, start, end)
                for local_index, first, last in bodies:
                    yield archive.name, name, names.get(local_index, "<unnamed>"), data, first, last


def main():
    module, selection, *archives = sys.argv[1:]
    by_length = {}
    if selection.startswith("name:"):
        pattern = re.compile(selection.removeprefix("name:"))
        for archive, member, name, data, first, last in archive_functions(map(Path, archives)):
            if pattern.search(name):
                identity = fingerprint(data[first:last])
                by_length.setdefault(last - first, {})[identity] = (archive, member, name)
        if not by_length:
            raise SystemExit("No archive function names matched")
        with Path(module).open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
            bodies, _ = functions(data, 0, len(data))
            for index, first, last in bodies:
                candidates = by_length.get(last - first)
                if candidates is not None and (identity := candidates.get(fingerprint(data[first:last]))) is not None:
                    print(index, first, last, *identity)
        return
    indexes = {int(index) for index in re.findall(r"wasm-function\[(\d+)\]", Path(selection).read_text())}
    if not indexes:
        raise SystemExit("No traced WebAssembly indexes")
    with Path(module).open("rb") as file, mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ) as data:
        bodies, _ = functions(data, 0, len(data))
        for index, first, last in bodies:
            if index in indexes:
                by_length.setdefault(last - first, {})[fingerprint(data[first:last])] = index
    for archive, member, name, data, first, last in archive_functions(map(Path, archives)):
        candidates = by_length.get(last - first)
        if candidates is not None and (index := candidates.get(fingerprint(data[first:last]))) is not None:
            print(index, archive, member, name)


if __name__ == "__main__":
    main()
