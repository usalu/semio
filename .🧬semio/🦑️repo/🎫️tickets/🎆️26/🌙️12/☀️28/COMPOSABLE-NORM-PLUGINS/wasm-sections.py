"""📏 Prints the section sizes and the function count of every core module in a wasm component."""
import mmap, sys
def leb(b, i):
    r = s = 0
    while True:
        x = b[i]; i += 1; r |= (x & 127) << s; s += 7
        if x < 128: return r, i
NAMES = "custom type import function table memory global export start element code data datacount tag".split()
for path in sys.argv[1:]:
    with open(path, "rb") as f:
        b = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        def walk(i, end, depth):
            core = b[i + 4:i + 8] == b"\1\0\0\0"; i += 8
            while i < end:
                kind = b[i]; size, j = leb(b, i + 1)
                if core:
                    extra = ""
                    if kind in (2, 3, 10): extra = f" count {leb(b, j)[0]}"
                    if size > 100000 or extra: print("  " * depth, NAMES[kind], size, extra)
                elif kind in (1, 4):
                    print("  " * depth, "module" if kind == 1 else "component", size); walk(j, j + size, depth + 1)
                i = j + size
        print(path.rsplit("/", 1)[-1], len(b)); walk(0, len(b), 1)
