"""🔬️ Lists the callers (byte-scan of `call` operands) of wasm functions up to a depth: python3 callers.py module.wasm depth index..."""
import sys
d = open(sys.argv[1], 'rb').read()
def leb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80: return r, i
i = 8; secs = {}
while i < len(d):
    sid = d[i]; i += 1; sz, i = leb(i); secs.setdefault(sid, (i, sz)); i += sz
p, _ = secs[2]; n, j = leb(p); nimp = 0
for _ in range(n):
    l, j = leb(j); j += l; l, j = leb(j); j += l; j += 1; _, j = leb(j); nimp += 1
p, _ = secs[10]; n, j = leb(p); funcs = []
for _ in range(n):
    l, j = leb(j); funcs.append((j, j + l)); j += l
def enc(v):
    out = bytearray()
    while True:
        b = v & 0x7f; v >>= 7
        if v: out.append(b | 0x80)
        else: out.append(b); return bytes(out)
body = d[funcs[0][0]:funcs[-1][1]]; base = funcs[0][0]
import bisect
starts = [s for s, _ in funcs]
def callers(t):
    out = set()
    for pat in (b'\x10' + enc(t), b'\x10' + bytes([(t & 0x7f) | 0x80, ((t >> 7) & 0x7f) | 0x80, ((t >> 14) & 0x7f) | 0x80, ((t >> 21) & 0x7f) | 0x80, (t >> 28) & 0x7f])):
        at = body.find(pat)
        while at >= 0:
            k = bisect.bisect_right(starts, base + at) - 1
            if 0 <= k < len(funcs) and base + at + len(pat) <= funcs[k][1]: out.add(k + nimp)
            at = body.find(pat, at + 1)
    return out
depth = int(sys.argv[2]); frontier = set(map(int, sys.argv[3:])); seen = set(frontier)
for level in range(depth):
    nxt = set()
    for t in frontier:
        c = callers(t) - seen
        print(f"L{level} f{t} size {funcs[t - nimp][1] - funcs[t - nimp][0]} <- {sorted(c)[:12]}{'...' if len(c) > 12 else ''} ({len(c)})")
        nxt |= c
    seen |= nxt; frontier = nxt if len(nxt) < 40 else set(sorted(nxt)[:40])
