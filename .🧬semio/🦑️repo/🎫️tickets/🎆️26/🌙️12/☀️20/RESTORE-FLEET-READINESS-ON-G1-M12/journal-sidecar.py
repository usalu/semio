"""🧷 Check an authenticated preserve-only journal companion inventory."""
import hashlib
import importlib.util
import os
from pathlib import Path
import re
import stat
import struct
import sys
import time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('cut_prefix',Path(__file__).parent/'cut-prefix.py')
base = importlib.util.module_from_spec(spec); spec.loader.exec_module(base)
SEGMENT = re.compile(r'[0-9]{12}\.jsonl\Z')

def appledouble(raw):
    """🍎 Check the v2 AppleDouble table and bounded nonoverlapping payloads."""
    if not 26 <= len(raw) <= 65536: raise ValueError('sidecar size')
    magic,version = struct.unpack_from('>II',raw)
    if magic != 0x00051607 or version != 0x00020000 or raw[8:24] not in (b'\0'*16,b'Mac OS X'+b' '*8): raise ValueError('appledouble header')
    count = struct.unpack_from('>H',raw,24)[0]
    table_end = 26+count*12
    if count > 64 or table_end > len(raw): raise ValueError('appledouble table')
    ids = set(); intervals = []
    for index in range(count):
        entry,offset,length = struct.unpack_from('>III',raw,26+index*12)
        if entry == 0 or entry in ids or offset < table_end or offset > len(raw) or length > len(raw)-offset: raise ValueError('appledouble descriptor')
        ids.add(entry)
        if length: intervals.append((offset,offset+length))
    intervals.sort()
    if any(left[1] > right[0] for left,right in zip(intervals,intervals[1:])): raise ValueError('appledouble overlap')

def verify(directory_fd, manifest, checkpoint_sha, origin, deadline):
    """🚧 Verify signed-by-caller preserve inventory; never remove or alter entries."""
    if not all(hasattr(os,n) for n in ('O_DIRECTORY','O_NOFOLLOW')) or os.open not in os.supports_dir_fd or os.stat not in os.supports_dir_fd: raise ValueError('anchored access unavailable')
    base.shape(manifest,('version','checkpointSha256','origin','disposition','sidecars'))
    base.integer(manifest['version'],1,1); base.digest(checkpoint_sha); base.digest(manifest['checkpointSha256'])
    if manifest['checkpointSha256'] != checkpoint_sha or type(origin) is not str or base.ORIGIN.fullmatch(origin) is None or manifest['origin'] != origin or manifest['disposition'] != 'preserve': raise ValueError('binding or disposition')
    rows = manifest['sidecars']
    if type(rows) is not list or len(rows) > 128: raise ValueError('inventory count')
    expected = {}; total = 0
    for row in rows:
        base.shape(row,('name','segment','bytes','sha256')); segment = row['segment']; name = row['name']
        if type(segment) is not str or SEGMENT.fullmatch(segment) is None or name != '._'+segment or name in expected: raise ValueError('companion name')
        base.integer(row['bytes'],26,65536); base.digest(row['sha256']); total += row['bytes']; expected[name] = row
    if total > 4*1024*1024: raise ValueError('aggregate size')
    before_dir = base.ident(os.fstat(directory_fd))
    if not stat.S_ISDIR(before_dir[2]): raise ValueError('directory required')
    files = []
    def tick():
        if time.monotonic() > deadline: raise TimeoutError('deadline')
    def names():
        result = set()
        with os.scandir(directory_fd) as rows:
            for entry in rows:
                tick(); result.add(entry.name)
                if len(result) > 256: raise ValueError('directory bound')
        return result
    def opened(name):
        tick(); fd = os.open(name,os.O_RDONLY|os.O_NOFOLLOW|getattr(os,'O_NONBLOCK',0),dir_fd=directory_fd); info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode): os.close(fd); raise ValueError('regular file required')
        files.append((fd,name,base.ident(info))); return fd,info
    try:
        observed = names()
        if any(SEGMENT.fullmatch(name) is None and not name.startswith('._') for name in observed): raise ValueError('unexpected entry')
        if {name for name in observed if name.startswith('._')} != set(expected): raise ValueError('sidecar inventory mismatch')
        for name,row in expected.items():
            if row['segment'] not in observed: raise ValueError('missing companion')
            canonical,canon_info = opened(row['segment']); fd,info = opened(name)
            if (info.st_dev,info.st_ino) == (canon_info.st_dev,canon_info.st_ino): raise ValueError('sidecar aliases companion')
            if info.st_size != row['bytes']: raise ValueError('sidecar size differs')
            data = bytearray()
            while len(data) < info.st_size:
                tick(); chunk = os.read(fd,min(16384,info.st_size-len(data)))
                if not chunk: raise ValueError('short read')
                data.extend(chunk)
            if hashlib.sha256(data).hexdigest() != row['sha256']: raise ValueError('sidecar digest')
            appledouble(data)
        for fd,name,before in files:
            tick()
            if base.ident(os.fstat(fd)) != before or base.ident(os.stat(name,dir_fd=directory_fd,follow_symlinks=False)) != before: raise ValueError('entry changed')
        if names() != observed or base.ident(os.fstat(directory_fd)) != before_dir: raise ValueError('directory changed')
        return True
    finally:
        for fd,_,_ in files: os.close(fd)
