"""🔎 Observe one stable worktree preimage through a caller-held root descriptor."""
import hashlib
import math
import os
import stat
import time
import unicodedata

MAX_BYTES = 8*1024*1024
MAX_LINK_BYTES = 4096
RESERVED = {'con','prn','aux','nul',*(f'com{i}' for i in range(1,10)),*(f'lpt{i}' for i in range(1,10))}

def identity(info):
    """🪪 Preserve identity and mutable evidence without following the name."""
    return info.st_dev,info.st_ino,info.st_mode,info.st_nlink,info.st_size,info.st_mtime_ns,info.st_ctime_ns

def safe_path(path):
    """🧭 Reject ambiguous relative paths before descriptor traversal."""
    if type(path) is not str or not path or unicodedata.normalize('NFC',path) != path: return False
    try:
        if len(path.encode('utf-16-le'))//2 > 256: return False
        parts = path.split('/')
        if any(not p or p in ('.','..') or len(p.encode('utf-8')) > 255 or p.endswith(('.', ' ')) or p.split('.')[0].casefold() in RESERVED or p.casefold() in ('.git','.cache','.claude') for p in parts): return False
    except UnicodeEncodeError: return False
    return not any(unicodedata.category(ch) == 'Cc' or ch in '\\:*?"<>|' for ch in path)

def read(root_fd, path, deadline, max_bytes=MAX_BYTES, max_link_bytes=MAX_LINK_BYTES, on_step=None):
    """🚧 Return put/link/None after checks; caller must fence and revalidate before use."""
    if not all(hasattr(os,n) for n in ('O_DIRECTORY','O_NOFOLLOW','O_NONBLOCK')) or os.open not in os.supports_dir_fd or os.stat not in os.supports_dir_fd or os.readlink not in os.supports_dir_fd or os.stat not in os.supports_follow_symlinks: raise ValueError('anchored access unavailable')
    if os.name != 'posix': raise ValueError('executable mode unavailable')
    if type(deadline) not in (int,float) or not math.isfinite(deadline): raise ValueError('deadline')
    if not safe_path(path): raise ValueError('unsafe path')
    if type(max_bytes) is not int or not 0 <= max_bytes <= MAX_BYTES or type(max_link_bytes) is not int or not 0 <= max_link_bytes <= MAX_LINK_BYTES: raise ValueError('bounds')
    root_before = identity(os.fstat(root_fd))
    if not stat.S_ISDIR(root_before[2]): raise ValueError('root directory required')
    parents = []; leaf_fd = None
    def tick(phase):
        if time.monotonic() > deadline: raise TimeoutError('deadline')
        if on_step is not None: on_step(phase)
    def named(parent,name):
        return os.stat(name,dir_fd=parent,follow_symlinks=False)
    def parent_checks():
        for fd,parent,name,before in parents:
            if identity(os.fstat(fd)) != before or identity(named(parent,name)) != before: raise ValueError('parent changed')
        if identity(os.fstat(root_fd)) != root_before: raise ValueError('root changed')
    try:
        tick('begin'); parent = root_fd; parts = path.split('/')
        for name in parts[:-1]:
            tick('parent'); observed = named(parent,name)
            if not stat.S_ISDIR(observed.st_mode): raise ValueError('non-directory parent')
            fd = os.open(name,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=parent); current = os.fstat(fd)
            if identity(current) != identity(observed): os.close(fd); raise ValueError('parent changed on open')
            parents.append((fd,parent,name,identity(current))); parent = fd
        name = parts[-1]; tick('leaf-stat')
        try: before = named(parent,name)
        except FileNotFoundError:
            tick('absent-seen')
            try: named(parent,name)
            except FileNotFoundError: pass
            else: raise ValueError('absence changed')
            parent_checks()
            try: named(parent,name)
            except FileNotFoundError: return None
            raise ValueError('absence changed')
        kind = before.st_mode
        if stat.S_ISREG(kind):
            if before.st_size > max_bytes: raise ValueError('file size limit')
            leaf_fd = os.open(name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=parent); opened = os.fstat(leaf_fd)
            if identity(opened) != identity(before) or not stat.S_ISREG(opened.st_mode): raise ValueError('file changed on open')
            tick('file-opened'); digest = hashlib.sha256(); remaining = opened.st_size
            while remaining:
                tick('file-read'); data = os.read(leaf_fd,min(65536,remaining))
                if not data: raise ValueError('short read')
                remaining -= len(data); digest.update(data)
            result = {'operation':'put','sha256':digest.hexdigest(),'bytes':opened.st_size,'executable':bool(opened.st_mode & 0o111)}
            tick('content-read')
        elif stat.S_ISLNK(kind):
            if hasattr(os,'O_SYMLINK'): flags = os.O_RDONLY|os.O_SYMLINK
            elif hasattr(os,'O_PATH'): flags = os.O_PATH|os.O_NOFOLLOW
            else: raise ValueError('symlink descriptor unavailable')
            leaf_fd = os.open(name,flags,dir_fd=parent); opened = os.fstat(leaf_fd)
            if identity(opened) != identity(before) or not stat.S_ISLNK(opened.st_mode): raise ValueError('link changed on open')
            tick('link-opened'); target = os.readlink(name,dir_fd=parent)
            if type(target) is not str or len(target.encode('utf-8','strict')) > max_link_bytes: raise ValueError('link size or encoding')
            tick('link-read')
            if os.readlink(name,dir_fd=parent) != target: raise ValueError('link changed')
            result = {'operation':'link','target':target}
        else: raise ValueError('unsupported file kind')
        if identity(os.fstat(leaf_fd)) != identity(before) or identity(named(parent,name)) != identity(before): raise ValueError('leaf changed')
        parent_checks(); tick('final')
        if identity(os.fstat(leaf_fd)) != identity(before) or identity(named(parent,name)) != identity(before): raise ValueError('leaf changed')
        parent_checks()
        return result
    finally:
        if leaf_fd is not None: os.close(leaf_fd)
        for fd,_,_,_ in reversed(parents): os.close(fd)
