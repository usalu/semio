import json, sys, re, subprocess
c = json.load(open('🗑️generated/counts.json'))
tot = c['total'][:246460]
# need nimp and sizes
d = open('🗑️generated/note-core.wasm', 'rb').read()
def leb(i):
    r = 0; s = 0
    while True:
        b = d[i]; i += 1; r |= (b & 0x7f) << s; s += 7
        if b < 0x80: return r, i
i = 8; secs = {}
while i < len(d):
    sid = d[i]; i += 1; sz, i = leb(i); secs.setdefault(sid, (i, sz)); i += sz
p, sz = secs[2]; n, j = leb(p); nimp = 0
for _ in range(n):
    l, j = leb(j); j += l; l, j = leb(j); j += l; k = d[j]; j += 1
    if k == 0: _, j = leb(j); nimp += 1
p, sz = secs[10]; n, j = leb(p); sizes = []
for _ in range(n):
    l, j = leb(j); sizes.append(l); j += l
print('nimp', nimp, 'functions', n)
calls = sum(tot); weight = sum(a * b for a, b in zip(tot, sizes))
print('total entries', calls, 'size-weighted', weight)
def show(arr, label, top=30):
    w = sorted(range(len(arr)), key=lambda k: -arr[k] * sizes[k])[:top]
    print('==', label, 'entries', sum(arr), 'weighted', sum(a * b for a, b in zip(arr, sizes)))
    for k in w: print(f'  idx {k + nimp:7d} count {arr[k]:10d} size {sizes[k]:6d} weight {arr[k] * sizes[k]:14d}')
show(tot, 'total')
for k, v in c['parts'].items():
    v = v[:246460]; print(k, 'entries', sum(v), 'weighted', sum(a * b for a, b in zip(v, sizes)))
