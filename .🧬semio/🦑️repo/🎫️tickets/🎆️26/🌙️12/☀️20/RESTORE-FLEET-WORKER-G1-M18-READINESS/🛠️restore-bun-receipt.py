from pathlib import Path
import hashlib, json, os, runpy, uuid

root = Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS'
runpy.run_path(str(ticket/'🧪️bun-receipt-audit.py'))
registry = json.loads((root/'🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json').read_text())
row = next(item for item in registry['runtimes']['bun']['distributions'] if item['platform']=='darwin' and item['arch']=='arm64' and item['libc']=='any')
source = Path.home()/'Library/Caches/semio/runtimes/bun'/row['sha256']/'.toolchain.json'
directory = root/'.cache/b/t/m/bun'/row['sha256']
target = directory/'.toolchain.json'
fd = os.open(source, os.O_RDONLY | getattr(os,'O_NOFOLLOW',0))
try:
    with os.fdopen(fd,'rb') as file:
        before=os.fstat(file.fileno()); data=file.read(8193); after=os.fstat(file.fileno())
finally:
    pass
if len(data)>8192 or (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):
    raise ValueError('source receipt changed or exceeded its bound')
receipt=json.loads(data)
with (directory/'bun').open('rb') as file:
    first=os.fstat(file.fileno()); actual=hashlib.file_digest(file,'sha256').hexdigest(); last=os.fstat(file.fileno())
if (first.st_dev,first.st_ino,first.st_size,first.st_mtime_ns)!=(last.st_dev,last.st_ino,last.st_size,last.st_mtime_ns) or actual!=receipt['executable'] or first.st_size!=receipt['bytes'] or receipt['archive']!=row['sha256']:
    raise ValueError('tool executable or receipt changed after audit')
stage=directory/('.receipt-'+uuid.uuid4().hex)
try:
    fd=os.open(stage,os.O_CREAT|os.O_EXCL|os.O_WRONLY|getattr(os,'O_NOFOLLOW',0),0o600)
    with os.fdopen(fd,'wb') as file:
        file.write(data); file.flush(); os.fsync(file.fileno())
    os.link(stage,target,follow_symlinks=False)
    dfd=os.open(directory,os.O_RDONLY)
    try: os.fsync(dfd)
    finally: os.close(dfd)
finally:
    stage.unlink(missing_ok=True)
if target.is_symlink() or target.read_bytes()!=data:
    raise ValueError('published receipt could not be verified')
with (ticket/'📝️bun-receipt-audit.md').open('a') as report:
    report.write('\nRestored the byte-identical verified receipt from the user runtime into the machine tool cache using a no-overwrite publication, after revalidating the pinned archive and both executable copies. The target did not previously exist.\n')
print('Published the verified existing receipt without replacing another file')
