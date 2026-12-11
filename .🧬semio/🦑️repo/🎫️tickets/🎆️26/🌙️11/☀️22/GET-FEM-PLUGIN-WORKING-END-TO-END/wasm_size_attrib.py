"""📏 Per-crate and per-generic-family wasm code attribution: parses rlib wasm objects (symbols, relocations), matches function bodies against the final wasm to separate live code from link-time dead code.

usage: wasm_size_attrib.py <final.wasm> <out.json> <rlib dir> [workers]
"""
import sys, os, re, glob, json, hashlib, struct, time
from multiprocessing import Pool
from collections import defaultdict
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wasm_locals_scan import leb, sections, func_names, ar_members

I32 = {2, 5, 8, 9, 13, 23, 26}
HASH = lambda b: int.from_bytes(hashlib.blake2b(b, digest_size=8).digest(), 'little')
M64 = (1 << 64) - 1
SUBS = {'LT': '<', 'GT': '>', 'u20': ' ', 'C': ',', 'RF': '&', 'BP': '*', 'LP': '(', 'RP': ')', 'u7b': '{', 'u7d': '}', 'SP': '@', 'u5b': '[', 'u5d': ']', 'u3b': ';', 'u27': "'", 'u2b': '+', 'u22': '"'}


def key(size, b2, h):
    return (h * 1000003 + size * 8191 + b2) & M64


def fn_bodies(b, ss, se):
    n, i = leb(b, ss)
    for _ in range(n):
        sz, j = leb(b, i)
        yield j, sz
        i = j + sz


def relocs_code(b, start, end):
    out = []
    for sid, s, e in sections(b, start, end):
        if sid != 0:
            continue
        l, i = leb(b, s)
        if b[i:i + l] != b'reloc.CODE':
            continue
        i += l
        _, i = leb(b, i)
        n, i = leb(b, i)
        for _ in range(n):
            t = b[i]; i += 1
            off, i = leb(b, i)
            _, i = leb(b, i)
            if t in (3, 4, 5, 8, 9, 11, 14, 15, 16, 17, 21, 22, 23, 25):
                while b[i] & 0x80:
                    i += 1
                i += 1
            out.append((off, 4 if t in I32 else 5))
    out.sort()
    return out


def demangle(n):
    if not n.startswith('_ZN'):
        return n
    i, parts = 3, []
    while i < len(n) and n[i].isdigit():
        j = i
        while n[j].isdigit():
            j += 1
        ln = int(n[i:j])
        parts.append(n[j:j + ln])
        i = j + ln
    if parts and re.fullmatch(r'h[0-9a-f]{16}', parts[-1]):
        parts.pop()
    out = []
    for p in parts:
        p = re.sub(r'\$([A-Za-z0-9]+)\$', lambda m: SUBS.get(m.group(1), '?'), p).replace('..', '::')
        out.append(p.lstrip('_') if p.startswith('_$') else p)
    return '::'.join(out)


def strip_generics(s):
    out, i, n = [], 0, len(s)
    while i < n:
        c = s[i]
        if c == '<' and out and (out[-1].isalnum() or out[-1] in '_:'):
            d = 1; i += 1
            while i < n and d:
                d += (s[i] == '<') - (s[i] == '>'); i += 1
            continue
        out.append(c); i += 1
    r = re.sub(r'(::)+', '::', ''.join(out)).replace('<::', '<')
    return r[:-2] if r.endswith('::') else r


def family(n):
    return strip_generics(demangle(n))


def defining(fam):
    s = fam
    if s.startswith('<'):
        k = s.find(' as ')
        s = s[k + 4:] if k >= 0 else s[1:]
    s = s.lstrip('&*(')
    return re.split(r'::|<|>| ', s, 1)[0] or '?'


def scan_rlib(path):
    crate = re.sub(r'^lib|-[0-9a-f]+\.rlib$', '', os.path.basename(path))
    b = open(path, 'rb').read()
    sizes, b2s, hs, roots = [], [], [], []
    rootid = {}
    cand = defaultdict(set)
    for name, s, e in ar_members(b):
        if b[s:s + 4] != b'\0asm':
            continue
        try:
            nm, nimp = func_names(b, s, e)
            rel = relocs_code(b, s, e)
            ri = 0
            for sid, ss, se in sections(b, s, e):
                if sid != 10:
                    continue
                for k, (j, sz) in enumerate(fn_bodies(b, ss, se)):
                    rs = j - ss
                    while ri < len(rel) and rel[ri][0] < rs:
                        ri += 1
                    m = []
                    r2 = ri
                    while r2 < len(rel) and rel[r2][0] < rs + sz:
                        m.append((rel[r2][0] - rs, rel[r2][1])); r2 += 1
                    body = b[j:j + sz]
                    if m:
                        ba = bytearray(body)
                        for o, l in m:
                            ba[o:o + l] = bytes(l)
                        body = bytes(ba)
                    fam = nm.get(nimp + k, '?')
                    rid = rootid.setdefault(fam, len(rootid))
                    sizes.append(sz); b2s.append(body[0] * 256 + body[1] if sz > 1 else 0); hs.append(HASH(body)); roots.append(rid)
                    cand[(sz, b2s[-1])].add(tuple(m))
        except Exception as ex:
            print('ERR', path, name, ex, file=sys.stderr)
    fams = [None] * len(rootid)
    for f, i in rootid.items():
        fams[i] = f
    return crate, np.array(sizes, np.uint32), np.array(b2s, np.uint32), np.array(hs, np.uint64), np.array(roots, np.uint32), fams, dict(cand)


def final_funcs(path):
    b = open(path, 'rb').read()
    for sid, s, e in sections(b, 0, len(b)):
        if sid != 1:
            continue
        for sid2, ss, se in sections(b, s, e):
            if sid2 == 10:
                for j, sz in fn_bodies(b, ss, se):
                    yield b[j:j + sz]


def main():
    wasm, out, d = sys.argv[1:4]
    w = int(sys.argv[4]) if len(sys.argv) > 4 else 2
    rl = sorted(glob.glob(os.path.join(d, '**', '*.rlib'), recursive=True))
    t0 = time.time()
    crates, S, B, H, R, C, F, cand = [], [], [], [], [], [], [], defaultdict(set)
    fam_ids = {}
    with Pool(w) as p:
        for n, (crate, sz, b2, h, rid, fams, cd) in enumerate(p.imap_unordered(scan_rlib, rl)):
            ci = len(crates); crates.append(crate)
            remap = np.array([fam_ids.setdefault(f, len(fam_ids)) for f in fams], np.uint32)
            S.append(sz); B.append(b2); H.append(h); R.append(remap[rid] if len(rid) else rid); C.append(np.full(len(sz), ci, np.uint32))
            for k, v in cd.items():
                cand[k] |= v
            if n % 50 == 0:
                print(n, len(rl), int(time.time() - t0), 's', file=sys.stderr, flush=True)
    S, B, H, R, C = map(np.concatenate, (S, B, H, R, C))
    fam_list = [None] * len(fam_ids)
    for f, i in fam_ids.items():
        fam_list[i] = f
    K = (H * np.uint64(1000003) + S.astype(np.uint64) * np.uint64(8191) + B.astype(np.uint64))
    kset = set(K.tolist())
    fk, fsz, nfinal, nmatch_try = defaultdict(int), 0, 0, 0
    for body in final_funcs(wasm):
        nfinal += 1; fsz += len(body)
        sz = len(body)
        b2 = body[0] * 256 + body[1] if sz > 1 else 0
        ms = cand.get((sz, b2), ())
        for m in ms:
            if m and m[-1][0] + m[-1][1] > sz:
                continue
            bb = body
            if m:
                ba = bytearray(body)
                for o, l in m:
                    ba[o:o + l] = bytes(l)
                bb = bytes(ba)
            kk = key(sz, b2, HASH(bb))
            if kk in kset:
                fk[kk] += 1
                break
    fkeys = np.array(sorted(fk), np.uint64)
    fcnt = np.array([fk[int(k)] for k in fkeys], np.int64)
    order = np.argsort(K, kind='stable')
    Ks = K[order]
    first = np.r_[True, Ks[1:] != Ks[:-1]]
    gstart = np.maximum.accumulate(np.where(first, np.arange(len(Ks)), 0))
    rank = np.arange(len(Ks)) - gstart
    pos = np.searchsorted(fkeys, Ks)
    pos[pos >= len(fkeys)] = 0
    allowed = np.where(fkeys[pos] == Ks, fcnt[pos], 0)
    live = np.zeros(len(K), bool)
    live[order] = rank < allowed
    np.savez_compressed(out + '.npz', S=S, R=R, C=C, live=live)
    json.dump({'crates': crates, 'families': fam_list, 'final_funcs': nfinal, 'final_code_bytes': fsz, 'matched_final': int(fcnt.sum())}, open(out, 'w'))
    print('done', int(time.time() - t0), 's', nfinal, int(fcnt.sum()), file=sys.stderr)


if __name__ == '__main__':
    main()
