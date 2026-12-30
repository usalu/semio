import gzip, hashlib, os, sys, resource

raw, served = sys.argv[1:]
def read(f, n):
    b = f.read(n)
    if len(b) != n: raise ValueError('truncated input')
    return b

def leb(f):
    value = shift = 0
    for _ in range(10):
        b = read(f, 1)[0]
        value |= (b & 127) << shift
        if b < 128: return value
        shift += 7
    raise ValueError('invalid LEB')

def skiphash(f, n):
    h = hashlib.sha256()
    while n:
        part = read(f, min(n, 262144))
        h.update(part)
        n -= len(part)
    return h.hexdigest()

def module(f, end, label):
    assert read(f, 8) == b'\0asm\1\0\0\0', label
    rows = []
    while f.tell() < end:
        ident = read(f, 1)[0]
        length = leb(f)
        start = f.tell()
        assert start + length <= end
        if ident in (2, 3, 10):
            digest = skiphash(f, length)
            rows.append((ident, length, digest))
        else:
            skiphash(f, length)
    assert f.tell() == end
    print(label, rows)
    return rows

with open(raw, 'rb') as f:
    print('raw bytes', os.fstat(f.fileno()).st_size)
    assert read(f, 8) == b'\0asm\x0d\0\x01\0'
    total = os.fstat(f.fileno()).st_size
    cores = []
    while f.tell() < total:
        ident = read(f, 1)[0]
        length = leb(f)
        start = f.tell()
        assert start + length <= total
        if ident == 1:
            head = read(f, 8)
            f.seek(start)
            if head == b'\0asm\1\0\0\0':
                cores.append(module(f, start + length, 'component core ' + str(len(cores))))
            else:
                f.seek(start + length)
        else:
            f.seek(start + length)
with gzip.open(served, 'rb') as g:
    assert read(g, 8) == b'\0asm\1\0\0\0'
    rows = []
    while True:
        first = g.read(1)
        if not first: break
        ident = first[0]
        length = leb(g)
        digest = skiphash(g, length)
        if ident in (2, 3, 10): rows.append((ident, length, digest))
    print('served core', rows)
print('matching cores', [i for i, row in enumerate(cores) if row == rows])

print('maxrss_bytes', resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
