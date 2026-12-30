"""🧪️ Names functions of a stripped core wasm by their data references: `panic-2d-wasm.py core.wasm <index|off:hex>…` prints panic locations, strings, call targets and type sizes per function."""
import mmap, re, sys, struct


def uleb(b, p):
    r = s = 0
    while True:
        c = b[p]; p += 1; r |= (c & 127) << s; s += 7
        if c < 128:
            return r, p


def sleb(b, p):
    r = s = 0
    while True:
        c = b[p]; p += 1; r |= (c & 127) << s; s += 7
        if c < 128:
            return (r - (1 << s) if c & 64 else r), p


class Module:
    def __init__(self, path):
        f = open(path, "rb"); self.b = b = mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ)
        p, self.imports, self.bodies, self.segments, self.table, self.exports = 8, 0, [], [], {}, {}
        while p < len(b):
            sid = b[p]; size, p = uleb(b, p + 1); end = p + size
            if sid == 2:
                n, q = uleb(b, p)
                for _ in range(n):
                    for _ in range(2):
                        l, q = uleb(b, q); q += l
                    k = b[q]; q += 1
                    if k == 0:
                        _, q = uleb(b, q); self.imports += 1
                    elif k == 1:
                        q += 1; fl = b[q]; _, q = uleb(b, q + 1)
                        if fl & 1: _, q = uleb(b, q)
                    elif k == 2:
                        fl = b[q]; _, q = uleb(b, q + 1)
                        if fl & 1: _, q = uleb(b, q)
                    else:
                        q += 2
            elif sid == 7:
                n, q = uleb(b, p)
                for _ in range(n):
                    l, q = uleb(b, q); name = b[q:q + l].decode("utf8", "replace"); q += l
                    k = b[q]; i, q = uleb(b, q + 1)
                    if k == 0: self.exports.setdefault(i, name)
            elif sid == 9:
                n, q = uleb(b, p)
                for _ in range(n):
                    fl, q = uleb(b, q)
                    assert fl == 0
                    assert b[q] == 0x41; off, q = sleb(b, q + 1); q += 1
                    c, q = uleb(b, q)
                    for k in range(c):
                        i, q = uleb(b, q); self.table[off + k] = i
            elif sid == 10:
                n, q = uleb(b, p)
                for _ in range(n):
                    l, q = uleb(b, q); self.bodies.append((q, q + l)); q += l
            elif sid == 11:
                n, q = uleb(b, p)
                for _ in range(n):
                    fl, q = uleb(b, q)
                    off = None
                    if fl == 0:
                        assert b[q] == 0x41; off, q = sleb(b, q + 1); q += 1
                    l, q = uleb(b, q)
                    if off is not None: self.segments.append((off & 0xFFFFFFFF, q, l))
                    q += l
            p = end

    def mem(self, addr, n):
        for off, q, l in self.segments:
            if off <= addr and addr + n <= off + l:
                return self.b[q + addr - off:q + addr - off + n]

    def location(self, addr):
        d = self.mem(addr, 16)
        if not d: return None
        ptr, ln, line, col = struct.unpack("<IIII", d)
        if not (3 < ln < 400 and 0 < line < 100000 and 0 < col < 1000): return None
        s = self.mem(ptr, ln)
        if s and s.endswith(b".rs"): return f"{s.decode('utf8', 'replace')}:{line}:{col}"

    def decode(self, index):
        b = self.b; p, end = self.bodies[index - self.imports]
        n, p = uleb(b, p)
        for _ in range(n):
            _, p = uleb(b, p); p += 1
        while p < end:
            at = p; op = b[p]; p += 1; arg = None
            if op in (2, 3, 4):
                if b[p] in (0x40, 0x7F, 0x7E, 0x7D, 0x7C, 0x7B, 0x70, 0x6F): p += 1
                else: _, p = sleb(b, p)
            elif op in (0x0C, 0x0D, 0x10, 0x12, 0x14, 0x15, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0xD2):
                arg, p = uleb(b, p)
            elif op == 0x0E:
                c, p = uleb(b, p)
                for _ in range(c + 1): _, p = uleb(b, p)
            elif op in (0x11, 0x13):
                _, p = uleb(b, p); _, p = uleb(b, p)
            elif op == 0x1C:
                c, p = uleb(b, p); p += c
            elif 0x28 <= op <= 0x3E:
                _, p = uleb(b, p); arg, p = uleb(b, p)
            elif op in (0x3F, 0x40, 0xD0): p += 1
            elif op in (0x41, 0x42): arg, p = sleb(b, p)
            elif op == 0x43: p += 4
            elif op == 0x44: p += 8
            elif op == 0xFC:
                sub, p = uleb(b, p)
                for _ in range({8: 2, 9: 1, 10: 2, 11: 1, 12: 2, 13: 1, 14: 2, 15: 1, 16: 1, 17: 1}.get(sub, 0)): _, p = uleb(b, p)
            elif op == 0xFD:
                sub, p = uleb(b, p)
                if sub <= 11 or sub in (92, 93): _, p = uleb(b, p); _, p = uleb(b, p)
                elif sub in (12, 13): p += 16
                elif 21 <= sub <= 34: p += 1
                elif 84 <= sub <= 91: _, p = uleb(b, p); _, p = uleb(b, p); p += 1
            elif op == 0xFE:
                sub, p = uleb(b, p)
                if sub == 3: p += 1
                else: _, p = uleb(b, p); _, p = uleb(b, p)
            yield at, op, arg

    def describe(self, index):
        locs, strings, calls, consts = [], [], [], []
        previous = None
        for at, op, arg in self.decode(index):
            if op == 0x41:
                v = arg & 0xFFFFFFFF
                loc = self.location(v)
                if loc and loc not in locs: locs.append(loc)
                if previous is not None and 8 <= v < 200 and previous > 4096:
                    s = self.mem(previous, v)
                    if s and all(32 <= c < 127 or c > 127 for c in s): strings.append(s.decode("utf8", "replace"))
                previous = v
            elif op == 0x10:
                calls.append(arg); previous = None
        p, end = self.bodies[index - self.imports]
        return end - p, locs, strings, calls


if __name__ == "__main__":
    m = Module(sys.argv[1])
    for index in map(int, sys.argv[2:]):
        size, locs, strings, calls = m.describe(index)
        print(f"== {index} {m.exports.get(index, '')} bytes={size} calls={len(calls)} {calls[:30]}")
        for loc in locs[:14]: print("   L", loc)
        for s in strings[:8]: print("   S", s[:160])


def encode(v, signed):
    out = bytearray()
    while True:
        c = v & 127; v >>= 7
        if (not signed and v == 0) or (signed and ((v == 0 and not c & 64) or (v == -1 and c & 64))):
            return bytes(out + bytes([c]))
        out.append(c | 128)


def locations(m, suffix, line, col):
    for off, q, l in m.segments:
        k = m.b.find(struct.pack("<II", line, col), q, q + l)
        while k >= 0:
            a = off + k - 8 - q
            text = m.location(a)
            if text and text.endswith(f"{suffix}:{line}:{col}"): yield a
            k = m.b.find(struct.pack("<II", line, col), k + 1, q + l)


def padded(v):
    return bytes([v & 127 | 128, v >> 7 & 127 | 128, v >> 14 & 127 | 128, v >> 21 & 127 | 128, v >> 28 & 127])


def users(m, opcode, values):
    """🔎️ Maps each value to the functions holding `opcode value`, matching both the relocatable five-byte and the shortest encoding."""
    import bisect, re
    starts = [s for s, _ in m.bodies]; last = m.bodies[-1][1]; found = {v: set() for v in values}
    needles = {}
    for v in values:
        needles[bytes([opcode]) + padded(v)] = v; needles[bytes([opcode]) + encode(v, opcode == 0x41)] = v
    for needle, v in needles.items():
        k = m.b.find(needle, starts[0], last)
        while k >= 0:
            j = bisect.bisect_right(starts, k) - 1
            if k < m.bodies[j][1]: found[v].add(j + m.imports)
            k = m.b.find(needle, k + 1, last)
    return found
