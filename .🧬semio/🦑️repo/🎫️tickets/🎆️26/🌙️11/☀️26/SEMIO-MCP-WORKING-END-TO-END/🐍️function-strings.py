"""🔬️ Names wasm functions without a name section by the path-like strings their `i32.const` operands address in the data segments: python3 function-strings.py module.wasm index... (indices include imports)"""
import sys, re
d = open(sys.argv[1], 'rb').read()
def leb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80: return r, i
def sleb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80:
            if b & 0x40: r -= 1 << s
            return r, i
i = 8; secs = {}
while i < len(d):
    sid = d[i]; i += 1; sz, i = leb(i); secs.setdefault(sid, (i, sz)); i += sz
p, _ = secs[2]; n, j = leb(p); nimp = 0
for _ in range(n):
    l, j = leb(j); j += l; l, j = leb(j); j += l; k = d[j]; j += 1
    if k == 0: _, j = leb(j); nimp += 1
    else: raise SystemExit("non-function import")
p, _ = secs[10]; n, j = leb(p); funcs = []
for _ in range(n):
    l, j = leb(j); funcs.append((j, j + l)); j += l
p, _ = secs[11]; n, j = leb(p); segs = []
for _ in range(n):
    flag, j = leb(j); assert flag == 0; off, j = sleb(j + 1); j += 1; l, j = leb(j); segs.append((off, d[j:j + l])); j += l
def at(addr, n):
    for off, seg in segs:
        if off <= addr and addr + n <= off + len(seg): return seg[addr - off:addr - off + n]
def text(addr):
    s = at(addr, 12)
    if s is None: return None
    ptr, length = int.from_bytes(s[0:4], "little"), int.from_bytes(s[4:8], "little")
    if 3 < length < 200:
        t = at(ptr, length)
        if t is not None and re.fullmatch(rb"[\x20-\x7e]+\.rs", t): return t.decode()
    s = at(addr, 120)
    m = re.match(rb"[\x20-\x7e]{6,}", s) if s else None
    return m.group(0).decode() if m else None
for want in map(int, sys.argv[2:]):
    s, e = funcs[want - nimp]; body = d[s:e]; found = []
    k = 0
    while k < len(body) - 1:
        if body[k] == 0x41:
            try:
                v, nk = sleb(s + k + 1)
                t = text(v & 0xffffffff) if v > 1024 else None
                if t and ".rs" in t: found.append(t[:110])
            except Exception: pass
        k += 1
    print(f"f{want} size {e - s}:", list(dict.fromkeys(found))[:5])
