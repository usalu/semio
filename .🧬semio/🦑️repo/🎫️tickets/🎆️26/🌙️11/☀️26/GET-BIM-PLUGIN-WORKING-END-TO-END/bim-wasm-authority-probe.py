import argparse
import hashlib
import mmap
from pathlib import Path


def leb(data, position, signed=False):
    value = 0
    for shift in range(0, 70, 7):
        byte = data[position]
        position += 1
        value |= (byte & 127) << shift
        if byte < 128:
            if signed and byte & 64:
                value -= 1 << (shift + 7)
            return value, position
    raise ValueError("Invalid LEB")


def encode(value, width):
    result = bytearray()
    while True:
        byte, value = value & 127, value >> 7
        done = value == 0 and not byte & 64 or value == -1 and byte & 64
        if done and len(result) + 1 >= width:
            return bytes(result + bytes([byte]))
        result.append(byte | 128)


def section(data, kind):
    position = 8
    while position < len(data):
        size, start = leb(data, position + 1)
        if data[position] == kind:
            return position, start, start + size
        position = start + size
    raise ValueError(f"Missing section {kind}")


def report_fault_import(data):
    _, position, _ = section(data, 2)
    count, position = leb(data, position)
    function = 0
    for _ in range(count):
        size, position = leb(data, position)
        module = data[position:position + size]
        position += size
        size, position = leb(data, position)
        name = data[position:position + size]
        position += size
        kind = data[position]
        position += 1
        if kind != 0:
            raise ValueError("Unexpected non-function import before report-fault")
        if module == b"semio:framework/pure@1.0.0" and name == b"report-fault":
            return function
        _, position = leb(data, position)
        function += 1
    raise ValueError("Missing report-fault function import")


def code_extent(data, address):
    _, position, _ = section(data, 10)
    count, position = leb(data, position)
    for _ in range(count):
        size, begin = leb(data, position)
        end = begin + size
        if begin <= address < end:
            return begin, end
        position = end
    raise ValueError("Address is outside function bodies")


def addresses(data, text):
    _, start, stop = section(data, 11)
    count, position = leb(data, start)
    for _ in range(count):
        flags, position = leb(data, position)
        if flags == 2:
            _, position = leb(data, position)
        if flags in (0, 2):
            assert data[position] == 0x41
            offset, position = leb(data, position + 1, signed=True)
            assert data[position] == 0x0B
            position += 1
        else:
            assert flags == 1
            offset = None
        size, position = leb(data, position)
        end = position + size
        match = data.find(text, position, end)
        while match >= 0:
            assert offset is not None, "Refusal string is in a passive segment"
            yield offset + match - position
            match = data.find(text, match + len(text), end)
        position = end
    assert position == stop


def observe(data, target, hits, branches, report_import, source_probe):
    header, start, stop = section(data, 10)
    count, position = leb(data, start)
    offsets = sorted(hits)
    selected = 0
    patches = []
    delta = 0
    for _ in range(count):
        size, body = leb(data, position)
        end = body + size
        injections = []
        while selected < len(offsets) and offsets[selected] < end:
            at = offsets[selected]
            assert at >= body
            if at == source_probe:
                assert data[at - 2:at + 1] == b"\x20\x01\x10"
                hook = b"\x41" + encode(-4001, 1) + b"\x20\x04\x45\x20\x01\x41\x01\x74\x72"
            else:
                hook = b"\x41" + encode(-4000, 1) + b"\x41" + encode(at, 1)
            hook += b"\x10" + encode(report_import, 1)
            if at in branches:
                assert data[at] == 0x0D
                hook = b"\x04\x7f" + hook + b"\x41\x01\x05\x41\x00\x0b"
            injections.append((at, hook))
            selected += 1
        if injections:
            extra = sum(len(hook) for _, hook in injections)
            new_size = encode(size + extra, 1)
            patches.append((position, body, new_size, injections))
            delta += len(new_size) - (body - position) + extra
        position = end
    assert position == stop and selected == len(offsets)
    target.write(memoryview(data)[: header + 1])
    target.write(encode(stop - start + delta, 1))
    position = start
    for begin, body, new_size, injections in patches:
        target.write(memoryview(data)[position:begin])
        target.write(new_size)
        position = body
        for at, hook in injections:
            target.write(memoryview(data)[position:at])
            target.write(hook)
            position = at
    target.write(memoryview(data)[position:])


parser = argparse.ArgumentParser()
parser.add_argument("source", type=Path)
parser.add_argument("output", type=Path, nargs="?")
parser.add_argument("--sha256")
parser.add_argument("--report-import")
parser.add_argument("--literal", default="original effect producer or receipt changed")
parser.add_argument("--branch", action="append", type=lambda value: int(value, 0), default=[])
parser.add_argument("--source-probe", type=lambda value: int(value, 0))
parser.add_argument("--around", type=lambda value: int(value, 0))
args = parser.parse_args()
text = args.literal.encode()
with args.source.open("rb") as source, mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as data:
    digest = hashlib.sha256(data).hexdigest()
    print(digest)
    if args.output is not None and args.sha256 != digest:
        raise ValueError("Specify the SHA-256 of the profiled component core")
    _, start, stop = section(data, 10)
    hits = {}
    for address in addresses(data, text) if not args.branch else ():
        print(f"string address {address}")
        for width in range(1, 6):
            needle = bytes([0x41]) + encode(address, width)
            match = data.find(needle, start, stop)
            while match >= 0:
                hits[match] = len(needle)
                match = data.find(needle, match + 1, stop)
    hits.update(dict.fromkeys(args.branch, 0))
    if args.around is not None:
        begin, end = code_extent(data, args.around)
        print("function extent", hex(begin), hex(end))
        hits = {offset: size for offset, size in hits.items() if begin <= offset < end}
    print("reference offsets", *(hex(position) for position in sorted(hits)))
    if args.output is not None:
        assert hits, "No direct refusal-string references in the executable"
        with args.output.open("wb") as target:
            if args.report_import is not None:
                report_import = report_fault_import(data) if args.report_import == "auto" else int(args.report_import)
                print("report import", report_import)
                if args.source_probe is not None:
                    hits[args.source_probe] = 0
                observe(data, target, hits, set(args.branch), report_import, args.source_probe)
            else:
                position = 0
                for match, size in sorted(hits.items()):
                    assert match >= position
                    target.write(memoryview(data)[position:match])
                    target.write(bytes([0x00]) + bytes([0x01]) * (size - 1))
                    position = match + size
                target.write(memoryview(data)[position:])
