import gzip, hashlib, json, mmap, re, sys
from pathlib import Path

def leb(b, p):
    n = 0
    for shift in range(0, 70, 7):
        if p >= len(b): raise ValueError('truncated LEB')
        c = b[p]; p += 1; n |= (c & 127) << shift
        if c < 128: return n, p
    raise ValueError('oversized LEB')

def section_ranges(b, start, end):
    while start < end:
        kind = b[start]; n, body = leb(b, start + 1); stop = body + n
        if stop > end: raise ValueError('truncated section')
        yield kind, body, stop
        start = stop
    if start != end: raise ValueError('misaligned section')

def name(b, p):
    n, p = leb(b, p)
    if p+n > len(b): raise ValueError('truncated name')
    return p+n

def imported_functions(b, start, end):
    count, p = leb(b, start); functions = 0
    for _ in range(count):
        p = name(b, name(b, p)); kind = b[p]; p += 1
        if kind == 0:
            _, p = leb(b, p); functions += 1
        elif kind in (1, 2):
            if kind == 1: p += 1
            flags, p = leb(b, p); _, p = leb(b, p)
            if flags & 1: _, p = leb(b, p)
        elif kind == 3: p += 2
        elif kind == 4:
            _, p = leb(b, p); _, p = leb(b, p)
        else: raise ValueError('unsupported import kind')
        if p > end: raise ValueError('truncated import')
    if p != end: raise ValueError('import trailing bytes')
    return functions

def bodies(b, start, end):
    count, p = leb(b, start); out = []
    for _ in range(count):
        prefix = p; size, p = leb(b, p); stop = p + size
        if stop > end: raise ValueError('truncated function body')
        out.append((prefix-start, p-start, stop-start))
        p = stop
    if p != end: raise ValueError('code trailing bytes')
    return out

def map_rows(text):
    rows = []
    for line in text.splitlines():
        m = re.match(r'^\s*(?:-|[0-9a-fA-F]+)\s+([0-9a-fA-F]+)\s+([0-9a-fA-F]+)\s+(.+?)\s*$', line)
        if m: rows.append((int(m[1],16), int(m[2],16), m[3]))
    code = [offset for offset, size, label in rows if label == 'CODE']
    if len(code) != 1: raise ValueError('map must contain exactly one CODE section')
    return code[0], rows

def join_indices(count_imports, body_rows, mapping, indices):
    base, rows = map_rows(mapping); result = []
    for index in indices:
        if index < count_imports: raise ValueError('selected index is imported, with no local Code body')
        local = index - count_imports
        if local < 0 or local >= len(body_rows): raise ValueError('selected function is not a member of this core')
        prefix, content, end = body_rows[local]
        entries = [label for off, size, label in rows if off == base + prefix and size == end - prefix]
        symbols = sorted({label for label in entries if ':(' not in label})
        if not symbols: raise ValueError('selected body has no exact-extent linker symbols')
        result.append({'index': index, 'definedIndex': local, 'codePrefix': prefix, 'codeContent': content, 'codeEnd': end, 'mapOffset': base + prefix, 'aliases': symbols})
    return result

def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        while chunk := f.read(262144): h.update(chunk)
    return h.hexdigest()

def compare_stream(f, raw, start, length):
    h = hashlib.sha256(); cursor = start; left = length
    while left:
        part = f.read(min(left, 262144))
        if not part: raise ValueError('truncated served section')
        if part != raw[cursor:cursor+len(part)]: raise ValueError('served core section mismatch')
        h.update(part); cursor += len(part); left -= len(part)
    return h.hexdigest()

def stream_leb(f):
    n = 0
    for shift in range(0,70,7):
        c = f.read(1)
        if not c: raise ValueError('truncated served LEB')
        n |= (c[0] & 127) << shift
        if c[0] < 128: return n
    raise ValueError('oversized served LEB')

def verify_served(path, raw, sections):
    expected = {k:(a,b) for k,a,b in sections if k in (2,3,10)}
    if 3 not in expected or 10 not in expected: raise ValueError('missing function or code section')
    seen = set()
    with gzip.open(path, 'rb') as f:
        if f.read(8) != b'\0asm\1\0\0\0': raise ValueError('invalid served core')
        while kind := f.read(1):
            k = kind[0]; n = stream_leb(f)
            if k in (2,3,10):
                if k in seen or k not in expected: raise ValueError('served section membership mismatch')
                a,b = expected[k]
                if n != b-a: raise ValueError('served section length mismatch')
                compare_stream(f, raw, a, n); seen.add(k)
            else:
                while n:
                    chunk = f.read(min(n,262144))
                    if not chunk: raise ValueError('truncated served section')
                    n -= len(chunk)
    if seen != set(expected): raise ValueError('served section set mismatch')

def main():
    if len(sys.argv) < 6: raise SystemExit('usage: component-map-join.py component.wasm served-core.gz map binding.json index [index ...]')
    rawpath, served, mapfile, bindingfile = sys.argv[1:5]
    binding = json.loads(Path(bindingfile).read_text()); mapping = Path(mapfile).read_text()
    if sha(rawpath) != binding['componentSha256'] or sha(mapfile) != binding['mapSha256']: raise ValueError('component/map binding digest mismatch')
    with open(rawpath,'rb') as f, mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as raw:
        if raw[:8] != b'\0asm\x0d\0\1\0': raise ValueError('invalid component')
        cores = [(a,b) for k,a,b in section_ranges(raw,8,len(raw)) if k == 1 and raw[a:a+8] == b'\0asm\1\0\0\0']
        ordinal = binding['coreOrdinal']
        if ordinal < 0 or ordinal >= len(cores): raise ValueError('bound core absent')
        start,end = cores[ordinal]; sections = list(section_ranges(raw,start+8,end))
        selected = {k:(a,b) for k,a,b in sections if k in (2,3,10)}
        if len(selected) != sum(k in (2,3,10) for k,_,_ in sections): raise ValueError('duplicate section')
        verify_served(served,raw,sections)
        imports = imported_functions(raw,*selected[2]) if 2 in selected else 0
        body_rows = bodies(raw,*selected[10])
        defined, _ = leb(raw, selected[3][0])
        if defined != len(body_rows): raise ValueError('function/code count mismatch')
        print(json.dumps({'coreOrdinal':ordinal,'importedFunctions':imports,'functions':join_indices(imports,body_rows,mapping,[int(x) for x in sys.argv[5:]])},indent=2))

if __name__ == '__main__': main()
