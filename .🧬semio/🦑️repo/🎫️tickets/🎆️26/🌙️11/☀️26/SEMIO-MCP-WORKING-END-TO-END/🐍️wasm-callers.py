"""Lists the functions that contain `call <target>`: python3 wasm-callers.py module.wasm target... """
import sys
d = open(sys.argv[1], 'rb').read()
def leb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80: return r, i
def enc(v):
    out = bytearray()
    while True:
        b = v & 0x7f; v >>= 7
        if v: out.append(b | 0x80)
        else: out.append(b); return bytes(out)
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
for t in map(int, sys.argv[2:]):
    pad = bytes([(t & 0x7f) | 0x80, ((t >> 7) & 0x7f) | 0x80, ((t >> 14) & 0x7f) | 0x80, ((t >> 21) & 0x7f) | 0x80, (t >> 28) & 0x7f]); pat = b'\x10' + pad; res = []
    for k, (s, e) in enumerate(funcs):
        if pat in d[s:e]: res.append(k + nimp)
    print(t, '<-', res)
