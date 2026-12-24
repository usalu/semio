"""🏷️ Names the wasm functions of a browser trace by exact body matches (padded relocations ignored) against compiled archives. usage: python3 -I symbols.py <trace.json> <core.wasm> <archive list, path last on each line> <names.json>; names.json is extended, never rebuilt"""
import json, mmap, os, re, sys, time
from collections import defaultdict
from multiprocessing import Pool

PADDED = re.compile(rb"[\x80-\xff]{4}[\x00-\x0f\x70-\x7f]")
norm = lambda body: PADDED.sub(b"\x80\x80\x80\x80\x00", body)


def leb(d, p):
    v = s = 0
    while True:
        b = d[p]; p += 1; v |= (b & 127) << s; s += 7
        if b < 128: return v, p


def module(d, start, end):
    p, base, code, link = start + 8, 0, None, None
    while p < end:
        kind = d[p]; size, q = leb(d, p + 1)
        if kind == 2:
            n, r = leb(d, q)
            for _ in range(n):
                for _ in range(2): l, r = leb(d, r); r += l
                k = d[r]; r += 1
                if k == 0: _, r = leb(d, r); base += 1
                elif k == 1:
                    f = d[r + 1]; r += 2; _, r = leb(d, r)
                    if f & 1: _, r = leb(d, r)
                elif k == 2:
                    f = d[r]; r += 1; _, r = leb(d, r)
                    if f & 1: _, r = leb(d, r)
                elif k == 3: r += 2
                else: r += 1; _, r = leb(d, r)
        elif kind == 10: code = q
        elif kind == 0:
            l, r = leb(d, q)
            if d[r:r + l] == b"linking": link = (r + l, q + size)
        p = q + size
    return base, code, link


def bodies(d, base, code):
    n, p = leb(d, code)
    for i in range(base, base + n):
        size, p = leb(d, p)
        yield i, p, size
        p += size


def names(d, link):
    out, (p, end) = {}, link
    _, p = leb(d, p)
    while p < end:
        kind = d[p]; size, q = leb(d, p + 1); p = q + size
        if kind != 8: continue
        n, q = leb(d, q)
        for _ in range(n):
            k = d[q]; flags, q = leb(d, q + 1)
            if k in (0, 2, 4, 5):
                i, q = leb(d, q)
                if not flags & 0x10 or flags & 0x40:
                    l, q = leb(d, q); name = d[q:q + l]; q += l
                    if k == 0 and not flags & 0x10: out[i] = name.decode()
            elif k == 1:
                l, q = leb(d, q); q += l
                if not flags & 0x10:
                    for _ in range(3): _, q = leb(d, q)
            elif k == 3: _, q = leb(d, q)
    return out


def scan(job):
    path, needles = job
    found = defaultdict(set)
    try: f = open(path, "rb")
    except FileNotFoundError: return {}
    with f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as d:
        p = 8
        while p + 60 <= len(d):
            size = int(d[p + 48:p + 58].strip()); s = p + 60; e = s + size
            if d[p:p + 3] == b"#1/": s += int(d[p + 3:p + 16].strip())
            if d[s:s + 8] == b"\0asm\1\0\0\0":
                base, code, link = module(d, s, e)
                hits = [(i, n) for i, q, z in bodies(d, base, code) if z in needles for n in [needles[z].get(norm(d[q:q + z]))] if n is not None] if code else []
                if hits and link:
                    table = names(d, link)
                    for i, n in hits:
                        if i in table: found[n].add(table[i])
            p = e + size % 2
    return dict(found)


def short(name):
    parts, p = [], 0
    while p < len(name):
        m = re.compile(r"(\d+)_?").match(name, p)
        if m and 1 < int(m[1]) < 90 and re.match(r"[A-Za-z_]", name[m.end():m.end() + 1] or " "):
            word = name[m.end():m.end() + int(m[1])]
            if len(word) == int(m[1]): parts.append(word); p = m.end() + int(m[1]); continue
        p += 1
    keep = [re.sub(r"^semio_s_artifact_bim_model_?", "bim:", re.sub(r"^semio_framework_", "fw:", w)) for w in parts if not re.fullmatch(r"h[0-9a-f]{16}|standards|subsets|any|v1|schema|editor", w)]
    return "::".join(keep)[:170]


if __name__ == "__main__":
    trace, core, listing, out = sys.argv[1:5]
    t0 = time.time()
    text = open(trace).read()
    wanted = {int(x) for x in re.findall(r"wasm-function\[(\d+)\]", text)}
    known = json.load(open(out)) if os.path.exists(out) else {}
    todo = wanted - {int(k) for k in known}
    needles = defaultdict(dict); size_of = {}; twin = defaultdict(list)
    with open(core, "rb") as f, mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as d:
        base, code, _ = module(d, 0, len(d))
        for i, p, z in bodies(d, base, code):
            if i in todo:
                body = norm(d[p:p + z]); size_of[i] = z
                first = needles[z].setdefault(body, i)
                if first != i: twin[first].append(i)
    needles = dict(needles)
    paths = [l.rstrip("\n").split("\t")[-1] for l in open(listing)]
    hits = defaultdict(set)
    with Pool(3) as pool:
        for r in pool.imap_unordered(scan, [(p, needles) for p in paths], chunksize=4):
            for n, s in r.items(): hits[n] |= s
    for i, s in hits.items():
        short_names = sorted({short(n) for n in s})
        for j in [i, *twin[i]]: known[j] = {"size": size_of[j], "names": short_names[:4], "count": len(short_names)}
    for i in todo: known.setdefault(i, {"size": size_of.get(i), "names": [], "count": 0})
    json.dump(known, open(out, "w"))
    mine = [known.get(i) or known.get(str(i)) for i in wanted]
    print(f"{len(wanted)} functions in the trace, exactly one name {sum(r['count'] == 1 for r in mine)}, several {sum(r['count'] > 1 for r in mine)}, none {sum(r['count'] == 0 for r in mine)}; {time.time() - t0:.0f} s")
