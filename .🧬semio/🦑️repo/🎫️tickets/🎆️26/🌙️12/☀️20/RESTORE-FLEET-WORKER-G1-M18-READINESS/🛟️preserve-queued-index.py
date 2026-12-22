from pathlib import Path
import hashlib, json, os, re, uuid

root=Path.cwd(); ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS'
line=next(line for line in (ticket/'📝️checkpoint-queue-metadata.md').read_text().splitlines() if line.startswith('- `.git/index`'))
expected=re.search(r'queued `([0-9a-f]{64})`',line)[1]
source=Path('/Volumes/semio-store/v1/blobs')/expected[:2]/expected
base=Path.home()/'Library/Application Support/semio/recovery'; backup=base/('g1-m18-queued-index-'+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
stage=backup/'pending'; h=hashlib.sha256(); size=0
try:
    fd=os.open(source,os.O_RDONLY|getattr(os,'O_NOFOLLOW',0))
    with os.fdopen(fd,'rb') as src, stage.open('xb') as dst:
        os.fchmod(dst.fileno(),0o600); before=os.fstat(src.fileno())
        while chunk:=src.read(1024*1024): h.update(chunk); size+=len(chunk); dst.write(chunk)
        after=os.fstat(src.fileno()); dst.flush(); os.fsync(dst.fileno())
    if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns) or size!=before.st_size or h.hexdigest()!=expected: raise ValueError('queued index changed or digest mismatch')
    target=backup/expected; os.rename(stage,target)
    with target.open('rb') as f:
        if hashlib.file_digest(f,'sha256').hexdigest()!=expected: raise ValueError('backup digest mismatch')
    with (backup/'manifest.json').open('x') as f:
        os.fchmod(f.fileno(),0o600); json.dump({'version':1,'path':'.git/index','sha256':expected,'bytes':size,'checkpointGeneration':3798},f); f.flush(); os.fsync(f.fileno())
    for directory in (backup,base):
        fd=os.open(directory,os.O_RDONLY)
        try: os.fsync(fd)
        finally: os.close(fd)
except Exception:
    stage.unlink(missing_ok=True)
    raise
with (ticket/'📝️metadata-queue-preservation.md').open('a') as f:
    f.write('\nThe queued `.git/index` blob exceeded the first pass limit. It was streamed separately to `'+str(backup)+'`, fsynced and rehashed against its recorded digest without modifying the live index or the store.\n')
print('Preserved queued index',size,'bytes, digest verified')
