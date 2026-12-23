"""🔤️ Resolves `wasm-function[N]` in a profile summary through the wasm name section, or lists custom sections. Usage: python3 <this file> <core.wasm> < summary."""
import sys, re, mmap

def leb(b, i):
    r = s = 0
    while True:
        c = b[i]; i += 1; r |= (c & 127) << s; s += 7
        if c < 128: return r, i

source = open(sys.argv[1], "rb")
b = mmap.mmap(source.fileno(), 0, prot=mmap.PROT_READ)
i, names, sections = 8, {}, []
while i < len(b):
    ident = b[i]; size, j = leb(b, i + 1)
    if ident == 0:
        n, k = leb(b, j); title = b[k:k + n].decode(); sections.append((title, size)); k += n
        if title == "name":
            while k < j + size:
                sub = b[k]; length, k2 = leb(b, k + 1)
                if sub == 1:
                    count, m = leb(b, k2)
                    for _ in range(count):
                        index, m = leb(b, m); n, m = leb(b, m); names[index] = b[m:m + n].decode("utf-8", "replace"); m += n
                k = k2 + length
    i = j + size
print("custom sections:", sections, "names:", len(names), file=sys.stderr)
for line in sys.stdin:
    print(re.sub(r"wasm-function\[(\d+)\]", lambda m: re.sub(r"::h[0-9a-f]{16}$", "", names.get(int(m[1]), m[0]))[:220], line), end="")
