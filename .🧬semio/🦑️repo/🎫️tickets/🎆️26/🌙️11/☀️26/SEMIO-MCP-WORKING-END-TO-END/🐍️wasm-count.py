"""Adds a second memory that counts every function entry: python3 wasm-count.py in.wasm out.wasm. The counters are u32 at 4*definedIndex of the exported memory `counts`."""
import sys
d = open(sys.argv[1], 'rb').read()
def leb(b, i):
    r = 0; s = 0
    while True:
        x = b[i]; i += 1; r |= (x & 0x7f) << s; s += 7
        if x < 0x80: return r, i
def enc(n):
    out = bytearray()
    while True:
        x = n & 0x7f; n >>= 7
        if n: out.append(x | 0x80)
        else: out.append(x); return bytes(out)
def senc(n):
    out = bytearray()
    while True:
        x = n & 0x7f; n >>= 7
        if (n == 0 and not x & 0x40) or (n == -1 and x & 0x40): out.append(x); return bytes(out)
        out.append(x | 0x80)
i = 8; sections = []
while i < len(d):
    sid = d[i]; j = i + 1; sz, j = leb(d, j); sections.append((sid, d[j:j + sz])); i = j + sz
out = bytearray(d[:8]); nfuncs = 0
for sid, body in sections:
    if sid == 5:
        n, j = leb(body, 0); body = enc(n + 1) + body[j:] + b'\x00' + enc(1 + (4 * 300000 + 65535) // 65536 - 1) if False else enc(n + 1) + body[j:] + b'\x00' + enc((4 * 300000 + 65535) // 65536)
    elif sid == 7:
        n, j = leb(body, 0); body = enc(n + 1) + body[j:] + enc(6) + b'counts' + b'\x02' + enc(1)
    elif sid == 10:
        n, j = leb(body, 0); nfuncs = n; parts = [enc(n)]
        for k in range(n):
            l, j = leb(body, j); f = body[j:j + l]; j += l
            nl, p = leb(f, 0)
            for _ in range(nl):
                _, p = leb(f, p); p += 1
            a = senc(4 * k)
            snippet = b'\x41' + a + b'\x41' + a + b'\x28\x42\x01\x00' + b'\x41\x01\x6a' + b'\x36\x42\x01\x00'
            nf = f[:p] + snippet + f[p:]
            parts.append(enc(len(nf))); parts.append(nf)
        body = b''.join(parts)
    out.append(sid); out += enc(len(body)); out += body
open(sys.argv[2], 'wb').write(out)
print('functions', nfuncs, 'bytes', len(out))
