"""🧭️ Names stripped wasm functions by the Rust panic locations and strings their bodies reference. Usage: python3 <this file> <core.wasm> <function index>..."""
import sys, mmap, struct, bisect

def leb(b, i, signed=False):
    r = s = 0
    while True:
        c = b[i]; i += 1; r |= (c & 127) << s; s += 7
        if c < 128:
            if signed and c & 64: r -= 1 << s
            return r, i

source = open(sys.argv[1], "rb")
b = mmap.mmap(source.fileno(), 0, prot=mmap.PROT_READ)
i, imported, bodies, segments = 8, 0, [], []
while i < len(b):
    ident = b[i]; size, j = leb(b, i + 1)
    if ident == 2:
        count, k = leb(b, j)
        for _ in range(count):
            for _ in range(2):
                n, k = leb(b, k); k += n
            kind = b[k]; k += 1
            if kind == 0: _, k = leb(b, k); imported += 1
            elif kind == 1: k += 1; flags, k = leb(b, k); _, k = leb(b, k); k = leb(b, k)[1] if flags & 1 else k
            elif kind == 2: flags, k = leb(b, k); _, k = leb(b, k); k = leb(b, k)[1] if flags & 1 else k
            else: k += 2
    elif ident == 10:
        count, k = leb(b, j)
        for _ in range(count):
            n, k = leb(b, k); bodies.append((k, k + n)); k += n
    elif ident == 11:
        count, k = leb(b, j)
        for _ in range(count):
            mode, k = leb(b, k)
            offset = None
            if mode != 1:
                if mode == 2: _, k = leb(b, k)
                if b[k] == 0x41: offset, k = leb(b, k + 1, True)
                else: _, k = leb(b, k + 1)
                k += 1
            n, k = leb(b, k)
            if offset is not None: segments.append((offset, k, n))
            k += n
    i = j + size
segments.sort()
starts = [s[0] for s in segments]

def read(address, length):
    at = bisect.bisect_right(starts, address) - 1
    if at < 0: return None
    base, file_at, n = segments[at]
    if address + length > base + n: return None
    return b[file_at + address - base:file_at + address - base + length]

def text(pointer, length):
    if not 3 <= length <= 300: return None
    raw = read(pointer, length)
    if raw is None: return None
    try: value = raw.decode()
    except UnicodeDecodeError: return None
    return value if value.isprintable() else None

for index in map(int, sys.argv[2:]):
    start, end = bodies[index - imported]
    constants, k = [], start
    while k < end - 1:
        if b[k] == 0x41:
            value, after = leb(b, k + 1, True)
            if 1024 <= value < 1 << 31: constants.append(value)
        k += 1
    found = []
    for position, value in enumerate(constants):
        head = read(value, 16)
        if head:
            pointer, length, line, column = struct.unpack("<IIII", head)
            path = text(pointer, length)
            if path and path.endswith(".rs") and line < 100000:
                found.append(f"{path.split('🔨️modules/')[-1]}:{line}")
                continue
        for length in constants[position + 1:position + 3]:
            value_text = text(value, length)
            if value_text: found.append(repr(value_text)); break
    print(f"== {index} size {end - start}: " + " | ".join(dict.fromkeys(found))[:700])
