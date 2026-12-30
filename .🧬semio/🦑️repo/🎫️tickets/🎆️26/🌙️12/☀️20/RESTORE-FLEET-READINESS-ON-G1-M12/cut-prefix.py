"""🔎 Check a bounded authenticated expectation against a caller-held store directory."""
import hashlib
import json
import os
import re
import stat
import time

SHA = re.compile(r'[a-f0-9]{64}\Z')
ORIGIN = re.compile(r'[a-z0-9][a-z0-9-]{0,39}\Z')
HLC = re.compile(r'[0-9]{13}-[0-9]{6}-[a-z0-9][a-z0-9-]{0,39}\Z')
LIMIT = 8 * 1024 * 1024

def shape(row, keys):
    """🧩 Refuse missing or unexpected fields."""
    if type(row) is not dict or set(row) != set(keys): raise ValueError('object shape')

def integer(n, low, high):
    """🔢 Refuse booleans and out-of-range integers."""
    if type(n) is not int or not low <= n <= high: raise ValueError('integer range')

def digest(s):
    """🔐 Validate the literal digest encoding."""
    if type(s) is not str or SHA.fullmatch(s) is None: raise ValueError('digest')

def unique(pairs):
    """🔑 Reject duplicate JSON object keys."""
    out = {}
    for k, v in pairs:
        if k in out: raise ValueError('duplicate key')
        out[k] = v
    return out

def ident(info):
    """🪪 Preserve identity and change indicators across a read."""
    return info.st_dev, info.st_ino, info.st_mode, info.st_size, info.st_mtime_ns, info.st_ctime_ns

def verify(root_fd, expectation, deadline):
    """🚧 Verify raw extents only; caller authenticates expectations and fences the root."""
    if not all(hasattr(os, name) for name in ('O_NOFOLLOW','O_DIRECTORY')) or os.open not in os.supports_dir_fd or os.stat not in os.supports_dir_fd: raise ValueError('anchored access unavailable')
    root_before = ident(os.fstat(root_fd))
    if not stat.S_ISDIR(root_before[2]): raise ValueError('root directory required')
    shape(expectation, ('version','origins'))
    if type(expectation['version']) is not int or expectation['version'] != 1: raise ValueError('version')
    rows = expectation['origins']
    if type(rows) is not list or not 1 <= len(rows) <= 8: raise ValueError('origin count')
    seen = set(); budget = 0
    for row in rows:
        shape(row, ('origin','headSha256','head','segments'))
        origin = row['origin']
        if type(origin) is not str or ORIGIN.fullmatch(origin) is None or origin in seen: raise ValueError('origin')
        seen.add(origin); digest(row['headSha256'])
        h = row['head']; shape(h, ('version','segment','bytes','events','hlc'))
        integer(h['version'], 1, 1); integer(h['segment'], 0, 999999999999); integer(h['bytes'], 1, LIMIT); integer(h['events'], 1, LIMIT)
        if type(h['hlc']) is not str or HLC.fullmatch(h['hlc']) is None or h['hlc'][21:] != origin: raise ValueError('head hlc')
        segments = row['segments']
        if type(segments) is not list or not 1 <= len(segments) <= 16: raise ValueError('segments')
        numbers = []
        for segment in segments:
            shape(segment, ('number','bytes','sha256')); integer(segment['number'], 0, 999999999999); integer(segment['bytes'], 1, LIMIT); digest(segment['sha256'])
            budget += segment['bytes']; numbers.append(segment['number'])
        if budget > LIMIT or numbers != list(range(numbers[0], numbers[0]+len(numbers))) or numbers[-1] != h['segment'] or segments[-1]['bytes'] != h['bytes']: raise ValueError('extent')
    dirs = []; files = []
    def tick():
        if time.monotonic() > deadline: raise TimeoutError('deadline')
    def directory(parent, name):
        tick(); fd = os.open(name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=parent); dirs.append((fd,parent,name,ident(os.fstat(fd)))); return fd
    def opened(parent, name):
        tick(); fd = os.open(name, os.O_RDONLY | os.O_NOFOLLOW | getattr(os,'O_NONBLOCK',0), dir_fd=parent); info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode): os.close(fd); raise ValueError('regular file required')
        files.append((fd,parent,name,ident(info))); return fd,info
    def read_head(origin_dir, expected):
        fd, info = opened(origin_dir,'head.json')
        if info.st_size > 4096: raise ValueError('head size')
        raw = os.read(fd,4097)
        if len(raw) != info.st_size or hashlib.sha256(raw).hexdigest() != expected['headSha256']: raise ValueError('head digest')
        actual = json.loads(raw, object_pairs_hook=unique); wanted = expected['head']
        shape(actual, wanted.keys())
        if any(type(actual[key]) is not type(value) or actual[key] != value for key,value in wanted.items()): raise ValueError('head fields')
    def listing(fd):
        names = set()
        with os.scandir(fd) as entries:
            for entry in entries:
                tick(); names.add(entry.name)
                if len(names) > 16: raise ValueError('segment count')
        return names
    try:
        v1 = directory(root_fd,'v1'); origins = directory(v1,'origins')
        observations = []
        for row in rows:
            origin_dir = directory(origins,row['origin']); read_head(origin_dir,row)
            segment_dir = directory(origin_dir,'segments'); names = {f"{s['number']:012}.jsonl" for s in row['segments']}
            if listing(segment_dir) != names: raise ValueError('unexpected or missing segment')
            for segment in row['segments']:
                name = f"{segment['number']:012}.jsonl"; fd, info = opened(segment_dir,name)
                if info.st_size != segment['bytes']: raise ValueError('short or retained tail')
                count = 0; last = b''; hasher = hashlib.sha256(); remaining = segment['bytes']; line = 0
                while remaining:
                    tick(); block = os.read(fd,min(65536,remaining))
                    if not block: raise ValueError('short read')
                    remaining -= len(block); hasher.update(block); count += block.count(b'\n'); last = block[-1:]
                    parts = block.split(b'\n')
                    for part in parts[:-1]:
                        line += len(part)+1
                        if line > 65536: raise ValueError('line limit')
                        line = 0
                    line += len(parts[-1])
                    if line > 65536: raise ValueError('line limit')
                if last != b'\n' or hasher.hexdigest() != segment['sha256']: raise ValueError('alignment or digest')
                if segment['number'] == row['head']['segment'] and count != row['head']['events']: raise ValueError('head event count')
            observations.append((segment_dir,names))
        for fd,parent,name,before in files:
            tick()
            if ident(os.fstat(fd)) != before or ident(os.stat(name,dir_fd=parent,follow_symlinks=False)) != before: raise ValueError('file changed')
        for segment_dir,names in observations:
            tick()
            if listing(segment_dir) != names: raise ValueError('segment listing changed')
        for fd,parent,name,before in dirs:
            tick()
            if ident(os.fstat(fd)) != before or ident(os.stat(name,dir_fd=parent,follow_symlinks=False)) != before: raise ValueError('directory changed')
        if ident(os.fstat(root_fd)) != root_before: raise ValueError('root changed')
        return True
    finally:
        for fd,_,_,_ in files: os.close(fd)
        for fd,_,_,_ in reversed(dirs): os.close(fd)
