"""🐧️ Retire completed ticket guest boot media while retaining the inputs and terminal evidence."""
from pathlib import Path
import hashlib,json,stat,subprocess,time

generated=Path(__file__).resolve().parent/'🗑️generated'
store=generated/'linux-guest'
assert store.resolve()==store and (store/'initramfs').is_file()
images=sorted(store.glob('dash-linux-*/probe-initrd'),key=lambda p:p.lstat().st_mtime,reverse=True)
for path in images[2:]:
    info=path.lstat()
    if not stat.S_ISREG(info.st_mode) or info.st_nlink!=1 or path.resolve()!=path or info.st_mtime>time.time()-3600:continue
    serial=path.parent/'serial.log'
    if not serial.is_file() or b'SEMIO_LINUX_DASHBOARD_HUMAN_PASS' not in serial.read_bytes():continue
    opened=subprocess.run(['/usr/sbin/lsof','-t','--',str(path)],capture_output=True,timeout=8)
    if opened.returncode!=1 or opened.stdout or opened.stderr:continue
    digest=hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda:stream.read(1024*1024),b''):digest.update(chunk)
    now=path.lstat()
    if (now.st_ino,now.st_ctime_ns,now.st_size)!=(info.st_ino,info.st_ctime_ns,info.st_size):continue
    row=dict(path=str(path.relative_to(generated)),sha256=digest.hexdigest(),allocated=info.st_blocks*512)
    path.unlink()
    with (generated/'routes/retired-guest-initrds.jsonl').open('a') as report:print(json.dumps(row),file=report)
    print(path.parent.name,row['allocated']//2**20,flush=True)
