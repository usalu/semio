from pathlib import Path
import hashlib, json, os, re, stat, uuid

root=Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS'
pattern=re.compile(r'^- `([^`]+)` — operation (\d+), queued `([^`]+)`, local `([^`]+)`, stable read (True|False)')
rows=[]
queue_report=ticket/os.environ.get('SEMIO_QUEUE_INPUT','📝️checkpoint-queue-latest.md')
queue_text=queue_report.read_text()
generation=int(re.search(r'checkpoint generation (\d+)',queue_text,re.I)[1])
for line in queue_text.splitlines():
    m=pattern.match(line)
    if m and not (m[2]=='1' and m[3]==m[4] and m[5]=='True'): rows.append(m.groups())
base=Path.home()/'Library/Application Support/semio/recovery'
backup=base/('g1-m18-queue-differences-'+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
records=[]; errors=[]
def keep(label, relative, source, expected=None):
    try:
        if label=='local':
            current=root
            for part in Path(relative).parts:
                current=current/part
                if current.is_symlink(): raise ValueError('symlink in path')
        fd=os.open(source,os.O_RDONLY|getattr(os,'O_NOFOLLOW',0))
        with os.fdopen(fd,'rb') as file:
            first=os.fstat(file.fileno())
            if not stat.S_ISREG(first.st_mode) or first.st_size>64*1024*1024: raise ValueError('not a bounded regular file')
            data=file.read(); last=os.fstat(file.fileno())
        if (first.st_dev,first.st_ino,first.st_size,first.st_mtime_ns)!=(last.st_dev,last.st_ino,last.st_size,last.st_mtime_ns) or len(data)!=first.st_size: raise ValueError('file changed while reading')
        digest=hashlib.sha256(data).hexdigest()
        if expected is not None and digest!=expected: raise ValueError('queued blob digest mismatch')
        target=backup/digest
        try:
            with target.open('xb') as file:
                os.fchmod(file.fileno(),0o600); file.write(data); file.flush(); os.fsync(file.fileno())
        except FileExistsError:
            if hashlib.sha256(target.read_bytes()).hexdigest()!=digest: raise ValueError('existing backup mismatch')
        if hashlib.sha256(target.read_bytes()).hexdigest()!=digest: raise ValueError('backup verification failed')
        records.append({'path':relative,'kind':label,'sha256':digest,'bytes':len(data)})
    except Exception as error: errors.append({'path':relative,'kind':label,'error':type(error).__name__+': '+str(error)})
for path,operation,queued,local,stable in rows:
    keep('local',path,root/path)
    if operation=='1' and re.fullmatch('[0-9a-f]{64}',queued):
        keep('checkpoint',path,Path('/Volumes/semio-store/v1/blobs')/queued[:2]/queued,queued)
    print('Checked',len(records)+len(errors),'copies',flush=True)
with (backup/'manifest.json').open('x') as file:
    os.fchmod(file.fileno(),0o600); json.dump({'version':1,'checkpointGeneration':generation,'records':records,'errors':errors},file,ensure_ascii=False); file.flush(); os.fsync(file.fileno())
for directory in (backup,base):
    fd=os.open(directory,os.O_RDONLY)
    try: os.fsync(fd)
    finally: os.close(fd)
report=['# Queue Difference Preservation','',f'Captured {len(records)} independently rehashed copies for {len(rows)} checkpoint candidates into `{backup}`; {len(errors)} reads were unavailable or refused. This is a point-in-time backup on the same device, not a decision about which version wins. No live or peer source path was changed.','']
for item in errors: report.append(f'- `{item["kind"]}` `{item["path"]}`: `{item["error"]}`')
(ticket/os.environ.get('SEMIO_QUEUE_OUTPUT','📝️queue-difference-preservation.md')).write_text('\n'.join(report)+'\n')
print('Saved',len(records),'copies;',len(errors),'unavailable; directory',backup,flush=True)
