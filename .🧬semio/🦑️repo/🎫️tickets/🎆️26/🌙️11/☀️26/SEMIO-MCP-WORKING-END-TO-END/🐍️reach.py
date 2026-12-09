"""🔬️ Shortest call chains (padded-LEB `call` byte scan) from a wasm function to hot targets: python3 reach.py module.wasm from target... """
import sys, collections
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
total = nimp + len(funcs)
def callees(f):
    s, e = funcs[f - nimp]; out = set(); k = s
    while k < e - 5:
        if d[k] == 0x10:
            if d[k+1] & 0x80 and d[k+2] & 0x80 and d[k+3] & 0x80 and d[k+4] & 0x80 and d[k+5] < 0x10:
                t = (d[k+1] & 0x7f) | ((d[k+2] & 0x7f) << 7) | ((d[k+3] & 0x7f) << 14) | ((d[k+4] & 0x7f) << 21) | (d[k+5] << 28)
                if nimp <= t < total: out.add(t)
            else:
                t, _ = leb(k + 1)
                if nimp <= t < total and not (d[k+1] & 0x80): out.add(t)
        k += 1
    return out
start = int(sys.argv[2]); targets = set(map(int, sys.argv[3:]))
prev = {start: None}; q = collections.deque([start]); found = {}
while q and len(found) < len(targets) and len(prev) < 400000:
    f = q.popleft()
    for c in callees(f):
        if c not in prev:
            prev[c] = f; q.append(c)
            if c in targets: found[c] = True
for t in targets:
    chain = []; c = t if t in prev else None
    while c is not None: chain.append(c); c = prev[c]
    print(t, "<-", list(reversed(chain)) if chain else "unreached")
