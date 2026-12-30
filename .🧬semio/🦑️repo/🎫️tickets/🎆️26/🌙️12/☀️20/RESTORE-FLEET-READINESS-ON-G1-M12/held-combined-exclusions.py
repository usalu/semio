"""🛡️ Create a pinned private receive exclusion list from retained evidence."""
import hashlib
import json
import os
from pathlib import Path
import runpy
import stat

ticket=Path(__file__).parent
vault=Path.home()/'.local/share/semio/replica-recovery'
sources=[('g1-m12-20261227-framework-tombstone-working-1016','protected-receive-paths.json','80524156eaf67efdac7079e3a7056fbed527e5af4a553a964605ace5d8e26b15'),('g1-m12-20261227-other-delete-working-1023','working.jsonl','404be404228b8d967348e48c95c0b08282f49422ab494c7d46da0a0ffb796fb8'),('g1-m12-20261227-other-delete-working-1023','summary.json','f8f8c32e2f4063217baf96f9aeea311ca4e569bccf51ce133f4a8b4e54630400')]
safe=runpy.run_path(str(ticket/'working-preimage.py'))['safe_path']
root=os.open(vault,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
try:
    info=os.fstat(root)
    if info.st_uid!=os.getuid() or info.st_mode&0o077: raise ValueError('private vault permissions')
    def read(directory,name,digest):
        d=os.open(directory,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=root)
        try:
            di=os.fstat(d)
            if di.st_uid!=os.getuid() or di.st_mode&0o077 or di.st_dev!=info.st_dev: raise ValueError('source directory')
            fd=os.open(name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=d)
            try:
                before=os.fstat(fd)
                if not stat.S_ISREG(before.st_mode) or before.st_size>1024*1024: raise ValueError('source size')
                data=b''
                while len(data)<before.st_size:
                    chunk=os.read(fd,before.st_size-len(data))
                    if not chunk: raise ValueError('short source')
                    data+=chunk
                after=os.fstat(fd); named=os.stat(name,dir_fd=d,follow_symlinks=False)
                def key(x): return x.st_dev,x.st_ino,x.st_size,x.st_mtime_ns,x.st_ctime_ns
                if key(before)!=key(after) or key(before)!=key(named) or hashlib.sha256(data).hexdigest()!=digest: raise ValueError('source changed')
                return data
            finally: os.close(fd)
        finally: os.close(d)
    prior_raw,rows_raw,summary_raw=[read(*source) for source in sources]
    prior=json.loads(prior_raw); summary=json.loads(summary_raw)
    rows=[json.loads(line) for line in rows_raw.splitlines()]
    results=[row for row in rows if row.get('phase')=='result']
    selected=[row for row in results if row.get('status') in ('preserved','capture-error')]
    if len(prior)!=1021 or len(set(prior))!=1021 or len(results)!=427 or len({r['path'] for r in results})!=427 or len(selected)!=354: raise ValueError('scope')
    if summary['indexAndPolicyStable'] is not True or summary['status'].get('preserved')!=309 or summary['status'].get('capture-error')!=45: raise ValueError('summary')
    added=[row['path'] for row in selected]
    if sum(r['status']=='preserved' for r in selected)!=309 or any(r.get('error')!='FileNotFoundError' for r in selected if r['status']=='capture-error'): raise ValueError('observation')
    if any(not isinstance(p,str) or not safe(p) for p in added) or len(set(added))!=354: raise ValueError('noncanonical')
    folded=[p.casefold() for p in prior+added]
    if len(set(folded))!=len(folded): raise ValueError('case ambiguity or existing overlap')
    combined=sorted(prior+added)
    output=(json.dumps(combined,ensure_ascii=False,indent=2)+'\n').encode()
    name='protected-receive-paths-1375.json'
    fd=os.open(name,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=root)
    try:
        with os.fdopen(fd,'wb') as stream: stream.write(output); stream.flush(); os.fsync(stream.fileno())
        os.fsync(root)
    except BaseException: raise
    print(json.dumps({'path':str(vault/name),'count':len(combined),'added':len(added),'sha256':hashlib.sha256(output).hexdigest()}))
finally: os.close(root)
