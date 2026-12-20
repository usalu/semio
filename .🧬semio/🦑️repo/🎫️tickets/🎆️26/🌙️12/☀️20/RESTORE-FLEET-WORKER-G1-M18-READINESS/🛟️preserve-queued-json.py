from pathlib import Path
import hashlib, json, os, uuid

queued = '35f8874f118a7386f7ae180924c57bd35b0402afcbe9d1062f701b5c606ac55a'
sources = [('local', Path('offload-reachable.json')), ('checkpoint', Path('/Volumes/semio-store/v1/blobs') / queued[:2] / queued)]
items = []
for label, path in sources:
    with path.open('rb') as stream:
        before = os.fstat(stream.fileno())
        data = stream.read()
        after = os.fstat(stream.fileno())
    if (before.st_ino,before.st_size,before.st_mtime_ns) != (after.st_ino,after.st_size,after.st_mtime_ns) or len(data) != before.st_size:
        raise RuntimeError(f'{label} changed while read')
    digest = hashlib.sha256(data).hexdigest()
    if label == 'checkpoint' and digest != queued:
        raise RuntimeError('queued blob digest mismatch')
    items.append((label, digest, data))
base = Path.home() / 'Library/Application Support/semio/recovery'
backup = base / ('g1-m18-queued-json-' + uuid.uuid4().hex[:12])
backup.mkdir(mode=0o700)
records = []
for label, digest, data in items:
    target = backup / label
    with target.open('xb') as stream:
        os.fchmod(stream.fileno(),0o600)
        stream.write(data)
        stream.flush()
        os.fsync(stream.fileno())
    if hashlib.sha256(target.read_bytes()).hexdigest() != digest:
        raise RuntimeError('backup digest mismatch')
    records.append({'label':label,'sha256':digest,'bytes':len(data)})
with (backup/'manifest.json').open('x') as stream:
    os.fchmod(stream.fileno(),0o600)
    json.dump({'source':'offload-reachable.json','checkpointGeneration':3652,'records':records},stream)
    stream.flush()
    os.fsync(stream.fileno())
for directory in (backup, base):
    fd=os.open(directory,os.O_RDONLY)
    try: os.fsync(fd)
    finally: os.close(fd)
report = Path('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS/📝️queued-json-preservation.md')
report.write_text('# Queued Root JSON Preservation\n\nThe local and checkpoint-queued `offload-reachable.json` contents differed at the checkpoint inspection. Both were copied to `'+str(backup)+'`, fsynced and rehashed: `'+records[0]['sha256']+'` and `'+records[1]['sha256']+'`, respectively. Source bytes were read from stable open files; the checkpoint blob was also checked against its declared hash. This preserves two versions on the same local device, without changing either source or claiming which one should win. The live queue and WAL may have advanced since the checkpoint.\n')
print('Preserved and rehashed two versions in', backup)
