"""Finds the functions that reference a data string: python3 wasm-find.py module.wasm substring [counts.json]"""
import sys, json, re
d = open(sys.argv[1], 'rb').read(); needle = sys.argv[2].encode()
def leb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80: return r, i
def sleb(buf, i):
    r = 0; s = 0
    while True:
        b = buf[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80:
            if b & 0x40: r -= 1 << s
            return r, i
i = 8; secs = {}
while i < len(d):
    sid = d[i]; i += 1; sz, i = leb(i); secs.setdefault(sid, (i, sz)); i += sz
p, sz = secs[2]; n, j = leb(p); nimp = 0
for _ in range(n):
    l, j = leb(j); j += l; l, j = leb(j); j += l; k = d[j]; j += 1
    if k == 0: _, j = leb(j); nimp += 1
p, sz = secs[10]; n, j = leb(p); funcs = []
for _ in range(n):
    l, j = leb(j); funcs.append((j, j + l)); j += l
p, sz = secs[11]; n, j = leb(p); addrs = []
for _ in range(n):
    flag, j = leb(j); assert flag == 0; off, j = sleb(d, j + 1); j += 1; l, j = leb(j)
    seg = d[j:j + l]; at = -1
    while True:
        at = seg.find(needle, at + 1)
        if at < 0: break
        addrs.append(off + at)
    j += l
print('addresses', addrs[:5])
counts = json.load(open(sys.argv[3])) if len(sys.argv) > 3 else None
pats = [b'\x41' + bytes(enc) for enc in []]
def enc(v):
    out = bytearray()
    while True:
        b = v & 0x7f; v >>= 7
        if (v == 0 and not b & 0x40) or (v == -1 and b & 0x40): out.append(b); return bytes(out)
        out.append(b | 0x80)
for a in addrs[:3]:
    pat = b'\x41' + enc(a)
    for k, (s, e) in enumerate(funcs):
        if pat in d[s:e]:
            print('func', k + nimp, 'size', e - s, 'count', counts[k] if counts else '')
