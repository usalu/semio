"""🧪 Exercise exclusive snapshot publication against synthetic local directories."""
import ctypes
import errno
import hashlib
import json
import os
from pathlib import Path
import stat
import sys
import tempfile

ticket=Path(__file__).parent
repo=Path.cwd()
source=repo/'🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs'
if hashlib.sha256(source.read_bytes()).hexdigest()!='e10d95f207edf6fa8cd92999e32a2ac01561086c883376de084e1d2bc21047b5': raise ValueError('native source changed')
cases=json.loads((ticket/'bootstrap-custody-cases.json').read_bytes())
parent=Path(tempfile.mkdtemp(prefix='bp-',dir=ticket/'🗑️generated'))
lib=ctypes.CDLL(None,use_errno=True)
if sys.platform=='darwin' and hasattr(lib,'renameatx_np'):
    rename=lib.renameatx_np; flag=4
elif sys.platform.startswith('linux') and hasattr(lib,'renameat2'):
    rename=lib.renameat2; flag=1
else: raise RuntimeError('exclusive directory rename unavailable on this host')
rename.argtypes=[ctypes.c_int,ctypes.c_char_p,ctypes.c_int,ctypes.c_char_p,ctypes.c_uint]
rename.restype=ctypes.c_int

def ident(value):
    """🪪 Compare stable identity and file mutation fields."""
    return value.st_dev,value.st_ino,value.st_mode,value.st_size,value.st_mtime_ns,value.st_ctime_ns

def read_fd(fd,limit):
    """📏 Read a bounded regular file from the beginning."""
    os.lseek(fd,0,os.SEEK_SET); data=bytearray()
    while True:
        part=os.read(fd,min(65536,limit+1-len(data)))
        if not part: return bytes(data)
        data.extend(part)
        if len(data)>limit: raise ValueError('file bound')

def publish(root,mode):
    """🚧 Copy an owned payload and install a directory exclusively; retain failures."""
    rootfd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW); src=None; stage=None; payload=None; seal=None; renamed=False
    try:
        if mode=='unsupported': return 'refused'
        src=os.open('source',os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=rootfd)
        before=os.fstat(src)
        if not stat.S_ISREG(before.st_mode): raise ValueError('payload')
        data=read_fd(src,4096); digest=hashlib.sha256(data).hexdigest()
        if ident(os.fstat(src))!=ident(before) or ident(os.stat('source',dir_fd=rootfd,follow_symlinks=False))!=ident(before): raise ValueError('payload changed')
        try: existing=os.open('target',os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=rootfd)
        except FileNotFoundError: existing=None
        if existing is not None:
            try:
                existing_before=ident(os.fstat(existing))
                try:
                    fd=os.open('payload',os.O_RDONLY|os.O_NOFOLLOW,dir_fd=existing)
                    try: existing_data=read_fd(fd,4096)
                    finally: os.close(fd)
                    fd=os.open('seal',os.O_RDONLY|os.O_NOFOLLOW,dir_fd=existing)
                    try: existing_seal=json.loads(read_fd(fd,4096))
                    finally: os.close(fd)
                    if existing_seal=={'sha256':digest} and hashlib.sha256(existing_data).hexdigest()==digest and ident(os.fstat(existing))==existing_before and ident(os.stat('target',dir_fd=rootfd,follow_symlinks=False))==existing_before: return 'unchanged'
                except (OSError,ValueError,json.JSONDecodeError): pass
                return 'refused'
            finally: os.close(existing)
        os.mkdir('pending',0o700,dir_fd=rootfd);os.fsync(rootfd)
        stage=os.open('pending',os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=rootfd)
        stage_before=os.fstat(stage)
        if mode=='stage-collision':
            unexpected=os.open('payload',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600,dir_fd=stage)
            try: os.write(unexpected,b'unexpected');os.fsync(unexpected)
            finally: os.close(unexpected)
        payload=os.open('payload',os.O_RDWR|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=stage)
        if os.write(payload,data)!=len(data): raise ValueError('short write')
        os.fchmod(payload,0o755);os.fsync(payload);payload_before=ident(os.fstat(payload))
        if os.fstat(payload).st_ino==before.st_ino and os.fstat(payload).st_dev==before.st_dev: raise ValueError('shared payload inode')
        seal=os.open('seal',os.O_RDWR|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=stage)
        seal_data=json.dumps({'sha256':digest},separators=(',',':')).encode()
        if os.write(seal,seal_data)!=len(seal_data): raise ValueError('short seal')
        os.fsync(seal);seal_before=ident(os.fstat(seal))
        os.fsync(stage)
        if mode=='stage-changed':
            change=os.open('payload',os.O_WRONLY|os.O_NOFOLLOW,dir_fd=stage)
            try: os.lseek(change,0,os.SEEK_END);os.write(change,b'foreign');os.fsync(change)
            finally: os.close(change)
        if mode=='stage-swapped':
            os.rename('pending','detached',src_dir_fd=rootfd,dst_dir_fd=rootfd)
            os.mkdir('pending',0o700,dir_fd=rootfd)
            foreign=os.open('pending',os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=rootfd)
            try:
                marker=os.open('keep',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600,dir_fd=foreign)
                try: os.write(marker,b'foreign-stage');os.fsync(marker)
                finally: os.close(marker)
                os.fsync(foreign)
            finally: os.close(foreign)
            os.fsync(rootfd)
        if mode=='late-target':
            os.mkdir('target',0o700,dir_fd=rootfd)
            contender=os.open('target',os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=rootfd)
            try:
                marker=os.open('keep',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600,dir_fd=contender)
                try: os.write(marker,b'competitor');os.fsync(marker)
                finally: os.close(marker)
                os.fsync(contender)
            finally: os.close(contender)
            os.fsync(rootfd)
        if hashlib.sha256(read_fd(payload,4096)).hexdigest()!=digest or ident(os.fstat(payload))!=payload_before or ident(os.stat('payload',dir_fd=stage,follow_symlinks=False))!=payload_before or read_fd(seal,4096)!=seal_data or ident(os.fstat(seal))!=seal_before or ident(os.stat('seal',dir_fd=stage,follow_symlinks=False))!=seal_before or ident(os.fstat(src))!=ident(before) or ident(os.stat('source',dir_fd=rootfd,follow_symlinks=False))!=ident(before): raise ValueError('payload changed')
        named=os.stat('pending',dir_fd=rootfd,follow_symlinks=False)
        if (named.st_dev,named.st_ino)!=(stage_before.st_dev,stage_before.st_ino): raise ValueError('stage replaced')
        if mode=='commit-failure': raise OSError(errno.EIO,'simulated commit failure')
        if rename(rootfd,b'pending',rootfd,b'target',flag)!=0: raise OSError(ctypes.get_errno(),'exclusive rename')
        renamed=True
        if mode=='post-commit-failure': raise OSError(errno.EIO,'simulated directory sync failure')
        os.fsync(rootfd)
        named=os.stat('target',dir_fd=rootfd,follow_symlinks=False)
        if (named.st_dev,named.st_ino)!=(stage_before.st_dev,stage_before.st_ino) or ident(os.fstat(payload))!=payload_before or ident(os.stat('payload',dir_fd=stage,follow_symlinks=False))!=payload_before or ident(os.fstat(seal))!=seal_before or ident(os.stat('seal',dir_fd=stage,follow_symlinks=False))!=seal_before: raise ValueError('target replaced')
        return 'created'
    except (OSError,ValueError): return 'uncertain' if renamed else 'refused'
    finally:
        for fd in (seal,payload,stage,src,rootfd):
            if fd is not None: os.close(fd)

results=[]
for index,case in enumerate(cases):
    root=parent/str(index);root.mkdir(); source_real=root/'source-real';source_real.write_bytes(b'payload-v1');os.chmod(source_real,0o600)
    if case['mode']=='source-link': (root/'source').symlink_to('source-real')
    else: os.link(source_real,root/'source')
    original=source_real.stat();before=source_real.read_bytes()
    if case['mode'] in ('intact','damaged'):
        target=root/'target';target.mkdir();(target/'keep').write_bytes(b'existing')
        if case['mode']=='intact': (target/'payload').write_bytes(before);(target/'seal').write_text(json.dumps({'sha256':hashlib.sha256(before).hexdigest()}))
    if case['mode']=='target-link': (root/'target').symlink_to('source-real')
    if case['mode']=='preexisting-stage': (root/'pending').mkdir();(root/'pending'/'keep').write_bytes(b'existing-stage')
    outcome=publish(root,case['mode']);target=root/'target';pending=root/'pending'
    if target.is_symlink(): target_kind='symlink'
    elif not target.exists(): target_kind='absent'
    elif (target/'keep').exists(): target_kind='competitor' if (target/'keep').read_bytes()==b'competitor' else 'existing'
    else: target_kind='published'
    assert outcome==case['outcome'] and target_kind==case['target'] and pending.exists()==case['pending'],case['name']
    after=source_real.stat()
    assert source_real.read_bytes()==before and (after.st_dev,after.st_ino,after.st_mode)==(original.st_dev,original.st_ino,original.st_mode),case['name']
    results.append({'name':case['name'],'mode':case['mode'],'outcome':outcome,'target':target_kind,'pending':pending.exists(),'root':str(root),'sourceInode':original.st_ino,'sourceMode':stat.S_IMODE(original.st_mode),'sha256':hashlib.sha256(before).hexdigest()})
result=parent/'results.json'
with result.open('x') as out: json.dump(results,out)
print(json.dumps({'cases':len(results),'result':str(result),'backend':sys.platform}))
