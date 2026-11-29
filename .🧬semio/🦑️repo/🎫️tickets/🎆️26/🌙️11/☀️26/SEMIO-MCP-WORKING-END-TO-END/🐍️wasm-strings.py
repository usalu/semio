"""Heuristic function-to-source-string resolver for a stripped wasm module: python3 wasm-strings.py module.wasm idx..."""
import sys, re, pickle, os
path = sys.argv[1]
d = open(path, 'rb').read()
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
    sid = d[i]; i += 1; sz, i = leb(i); secs[sid] = (i, sz) if sid not in secs or sid != 0 else secs[sid]; i += sz
# imports
p, sz = secs[2]; n, j = leb(p); nimp = 0
for _ in range(n):
    l, j = leb(j); j += l; l, j = leb(j); j += l; k = d[j]; j += 1
    if k == 0: _, j = leb(j); nimp += 1
    elif k == 1: j += 1; f, j = leb(j); _, j = leb(j); 
    elif k == 2: f, j = leb(j + 0); _, j = leb(j) if False else (0, j)
    else: raise SystemExit('import kind %d' % k)
p, sz = secs[10]; n, j = leb(p); funcs = []
for _ in range(n):
    l, j = leb(j); funcs.append((j, j + l)); j += l
mem = bytearray(); p, sz = secs[11]; n, j = leb(p); segs = []
for _ in range(n):
    flag, j = leb(j)
    if flag == 0:
        assert d[j] == 0x41; off, j = sleb(d, j + 1); assert d[j] == 0x0b; j += 1
        l, j = leb(j); segs.append((off, j, l)); j += l
    else: raise SystemExit('seg flag %d' % flag)
def string_at(a):
    for off, s, l in segs:
        if off <= a < off + l:
            e = s + (a - off); out = bytearray()
            while e < s + l and len(out) < 200 and 32 <= d[e] < 127 or (e < s + l and d[e] >= 0xc0 and len(out) < 200): out.append(d[e]); e += 1
            return out.decode('utf8', 'replace')
    return None
def consts(body):
    r = []
    for m in re.finditer(b'\x41', body):
        try: v, _ = sleb(body, m.start() + 1)
        except IndexError: continue
        if 1024 <= v < (1 << 26): r.append(v)
    return r
for arg in sys.argv[2:]:
    idx = int(arg); s, e = funcs[idx - nimp]; body = d[s:e]
    strs = []
    for v in consts(body):
        t = string_at(v)
        if t and len(t) >= 5 and t not in strs: strs.append(t[:110])
    print(f'[{idx}] size {e - s}:', ' | '.join(strs[:6]))
