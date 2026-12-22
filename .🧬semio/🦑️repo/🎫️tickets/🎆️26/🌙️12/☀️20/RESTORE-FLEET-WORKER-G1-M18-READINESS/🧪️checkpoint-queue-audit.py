from pathlib import Path
import collections, hashlib, mmap, os, struct

source = Path('.cache/f/state.ckp')
ticket = Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS')
with source.open('rb') as stream:
    before = os.fstat(stream.fileno())
    with mmap.mmap(stream.fileno(), 0, access=mmap.ACCESS_READ) as data:
        magic, version, generation, paths, files, count, parts, size = struct.unpack_from('<8s6IQ', data, 0)
        if magic != b'SEMIOSNP' or version != 1 or size != len(data)-96:
            raise ValueError('invalid checkpoint header')
        if hashlib.sha256(data[:72]).digest()[:8] != data[72:80] or hashlib.sha256(memoryview(data)[96:]).digest() != data[40:72]:
            raise ValueError('invalid checkpoint checksum')
        offset, entries = 96+32*parts, {}
        for index in range(parts):
            base = 96+32*index
            name = data[base:base+24].split(b'\0',1)[0].decode('ascii')
            length = struct.unpack_from('<Q',data,base+24)[0]
            if offset+length > len(data) or name in entries:
                raise ValueError('invalid part directory')
            entries[name] = (offset,length)
            offset += length
        if offset != len(data):
            raise ValueError('invalid part lengths')
        starts, lens, pages, ids = (entries[x][0] for x in ('book.starts','book.lengths','book.pages','queue.ids'))
        if entries['queue.ids'][1] != count*4 or entries['book.starts'][1] < paths*8 or entries['book.lengths'][1] < paths*2:
            raise ValueError('invalid table lengths')
        rows = []
        queued = {}
        flags, shas = entries["queue.flags"][0], entries["queue.sha"][0]
        for index in range(count):
            ident = struct.unpack_from('<i',data,ids+4*index)[0]
            if not 0 <= ident < paths:
                raise ValueError('invalid path id')
            start = struct.unpack_from('<d',data,starts+8*ident)[0]
            length = struct.unpack_from('<H',data,lens+2*ident)[0]
            if not start.is_integer() or start < 0 or int(start)+length > entries['book.pages'][1]:
                raise ValueError('invalid path address')
            path = data[pages+int(start):pages+int(start)+length].decode('utf8')
            rows.append(path)
            queued[path] = ((data[flags+index] >> 1) & 3, data[shas+32*index:shas+32*(index+1)].hex())
    after = os.fstat(stream.fileno())
current = source.stat()
if (before.st_ino,before.st_size,before.st_mtime_ns) != (after.st_ino,after.st_size,after.st_mtime_ns):
    raise ValueError('checkpoint changed during read')
counts=collections.Counter(p.split('/')[0] for p in rows)
work=[p for p in rows if (p.startswith(('.git/refs/','.🧬semio/')) or p=='.git/index') and not p.endswith(('/.DS_Store','.DS_Store'))] if os.environ.get('SEMIO_QUEUE_META')=='1' else [p for p in rows if not p.startswith(('units/','.git/','.🧬semio/')) and not p.endswith(('/.DS_Store','.DS_Store'))]
details = []
for path in work:
    operation, expected = queued[path]
    try:
        candidate = Path(path)
        if candidate.is_absolute() or any(part in ('','.','..') for part in candidate.parts): raise ValueError('invalid path')
        parent = Path.cwd()
        for part in candidate.parts:
            parent = parent / part
            if parent.is_symlink(): raise ValueError('symlink in path')
        fd = os.open(candidate, os.O_RDONLY | getattr(os,'O_NOFOLLOW',0))
        with os.fdopen(fd, 'rb') as current_file:
            first = os.fstat(current_file.fileno())
            digest = hashlib.file_digest(current_file, 'sha256').hexdigest()
            last = os.fstat(current_file.fileno())
        stable = (first.st_ino, first.st_size, first.st_mtime_ns) == (last.st_ino, last.st_size, last.st_mtime_ns)
        details.append((path, operation, expected, digest, stable))
    except (OSError, ValueError) as error:
        details.append((path, operation, expected, type(error).__name__, False))
report=['# Current Checkpoint Queue','',f'Checksum-verified checkpoint generation {generation} contains {count} queue rows, categorized by first component as {dict(counts)}. The file still names the same inode after the read: {current.st_ino == before.st_ino}. This is a checkpoint, not a reconstruction of the subsequent WAL or journal, and is not a full convergence result.','',f'Selected paths for this audit: {len(work)}.','',*[f'- `{path}` — operation {operation}, queued `{expected}`, local `{actual}`, stable read {stable}' for path,operation,expected,actual,stable in details]]
(ticket/os.environ.get('SEMIO_QUEUE_REPORT','📝️checkpoint-queue-current.md')).write_text('\n'.join(report)+'\n')
print('generation',generation,'queued',count,'categories',dict(counts),'other',len(work),'same inode',current.st_ino==before.st_ino)
