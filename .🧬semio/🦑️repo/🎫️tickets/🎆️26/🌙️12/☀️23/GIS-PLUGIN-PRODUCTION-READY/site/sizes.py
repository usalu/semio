"""⚖️ Code bytes of a named component by the crate a function is defined in, and by function name without its instance. Usage: python3 -I sizes.py <named component.wasm>"""
import collections, re, sys
data = memoryview(open(sys.argv[1], "rb").read())
def leb(at):
    value = shift = 0
    while True:
        byte = data[at]; at += 1; value |= (byte & 127) << shift; shift += 7
        if byte < 128: return value, at
best = None
at = 8
while at < len(data):
    kind = data[at]; size, body = leb(at + 1)
    if kind == 1 and (best is None or size > best[1]): best = (body, size)
    at = body + size
start, size = best; at, end, imports, sizes, names = start + 8, start + size, 0, [], {}
while at < end:
    kind = data[at]; length, body = leb(at + 1)
    if kind == 2:
        count, p = leb(body)
        for _ in range(count):
            for _ in range(2): n, p = leb(p); p += n
            k = data[p]; p += 1
            if k == 0: _, p = leb(p); imports += 1
            elif k == 3: p += 2
            else:
                if k == 1: p += 1
                flags, p = leb(p); _, p = leb(p)
                if flags & 1: _, p = leb(p)
    elif kind == 10:
        count, p = leb(body)
        for _ in range(count): n, p = leb(p); sizes.append(n); p += n
    elif kind == 0:
        n, p = leb(body)
        if bytes(data[p:p + n]) == b"name":
            p += n
            while p < body + length:
                sub = data[p]; span, q = leb(p + 1)
                if sub == 1:
                    count, r = leb(q)
                    for _ in range(count): index, r = leb(r); n, r = leb(r); names[index] = bytes(data[r:r + n]).decode("utf8", "replace"); r += n
                p = q + span
    at = body + length
crate, shape, number = collections.Counter(), collections.Counter(), collections.Counter()
for offset, n in enumerate(sizes):
    name = names.get(imports + offset, "?"); words = re.findall(r"(?:semio|framework)_[a-z0-9_]+?(?=\d|[A-Z]|$)", name)
    crate[re.sub(r"_+$", "", words[0]) if words else name.split("_")[0][:20]] += n
    key = re.sub(r"Cs[0-9A-Za-z]{8,13}_", "", name); key = re.sub(r"(I|E).*", "", key[3:])[:70]; shape[key] += n; number[key] += 1
print(len(sizes), "functions,", sum(sizes) / 1e6, "MB code")
for title, table in (("BY DEFINING CRATE", crate), ("BY GENERIC SHAPE", shape)):
    print(title); [print(f"{n/1e6:7.2f} MB {number.get(k,''):>7} {k}") for k, n in table.most_common(45)]
