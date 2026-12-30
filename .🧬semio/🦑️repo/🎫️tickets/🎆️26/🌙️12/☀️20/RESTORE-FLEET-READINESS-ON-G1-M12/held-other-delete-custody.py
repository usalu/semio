"""🛟 Preserve bounded, policy-filtered non-framework held-delete preimages."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import runpy
import stat
import time

TICKET = Path(__file__).parent
OBS = TICKET/'🗑️generated/queue-custody-0937'
VAULT = Path.home()/'.local/share/semio/replica-recovery'
PROTECTED = VAULT/'g1-m12-20261227-working-overlaps-0947/held-overlap-protected-paths.json'
OUTPUT = VAULT/'g1-m12-20261227-other-delete-working-1023'
PROFILE_SHA = 'b46888010123e6bf6ad6f3b82bcbab55ae800ba6e6ed62e3aa6f73b7bc7afa72'
PROTECTED_SHA = '50370a31cd071b95c9e4a98ab60a58df0a44f7f4f73bdb06881dbbd8649e56df'
INDEX_SHA = 'a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72'
IGNORE_SHA = 'ef6daf1a8565e871375fd43d35560f8de26acccb4f89a551f2c56cab04f43fb0'
ALLOWED_ROOTS = {'✏️s','♻️mit-bestand','🏢️semio-tech'}
MAX_BATCH = 16*1024*1024
FREE_FLOOR = 5*1024**3

def input_bytes(path, expected, limit):
    """🔐 Read a bounded retained input and check its exact digest."""
    with path.open('rb') as stream: raw = stream.read(limit+1)
    if len(raw)>limit or hashlib.sha256(raw).hexdigest()!=expected: raise ValueError('input digest')
    return raw

def stable_hash(parent, name, maximum):
    """📌 Hash one specifically authorized regular file through a no-follow descriptor."""
    before = os.stat(name,dir_fd=parent,follow_symlinks=False)
    if not stat.S_ISREG(before.st_mode) or before.st_size>maximum: raise ValueError('hash input type or size')
    fd = os.open(name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=parent)
    def ident(x): return x.st_dev,x.st_ino,x.st_mode,x.st_size,x.st_mtime_ns,x.st_ctime_ns
    try:
        if ident(os.fstat(fd)) != ident(before): raise ValueError('hash input changed')
        h = hashlib.sha256(); remaining = before.st_size
        while remaining:
            data = os.read(fd,min(1024*1024,remaining))
            if not data: raise ValueError('short input')
            remaining -= len(data); h.update(data)
        if ident(os.fstat(fd)) != ident(before) or ident(os.stat(name,dir_fd=parent,follow_symlinks=False)) != ident(before): raise ValueError('hash input changed')
        return h.hexdigest()
    finally: os.close(fd)

def index_hash(root):
    """📇 Hash only the explicitly authorized live index, not candidate Git paths."""
    before = os.stat('.git',dir_fd=root,follow_symlinks=False)
    directory = os.open('.git',os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=root)
    try:
        if (os.fstat(directory).st_dev,os.fstat(directory).st_ino)!=(before.st_dev,before.st_ino): raise ValueError('git directory changed')
        result = stable_hash(directory,'index',256*1024*1024)
        after = os.stat('.git',dir_fd=root,follow_symlinks=False)
        if (after.st_dev,after.st_ino)!=(before.st_dev,before.st_ino): raise ValueError('git directory changed')
        return result
    finally: os.close(directory)

def protected(path,inventory):
    """🚫 Protect exact, ancestor and descendant casefolded names."""
    name = path.casefold()
    return any(name==item or name.startswith(item+'/') or item.startswith(name+'/') for item in inventory)

def capture_one(root,destination,path,name,remaining,deadline,reader,custody):
    """📦 Observe and clone through retained same-device parents without touching source."""
    dirs,parent,leaf = custody['parent_of'](root,path)
    try:
        device = os.fstat(root).st_dev
        if os.fstat(parent).st_dev != device or any(os.fstat(fd).st_dev != device for fd,_,_ in dirs) or not custody['stable_dirs'](dirs): raise ValueError('mount or parent changed')
        value = reader['read'](parent,leaf,deadline)
        if not custody['stable_dirs'](dirs): raise ValueError('parent changed after observation')
        if value is None: return {'status':'sampled-absent'}
        if value['operation'] != 'put': return {'status':'link-deferred'}
        if value['bytes'] > remaining: return {'status':'batch-limit','working':value}
        archive = custody['capture'](parent,destination,leaf,name,value['bytes'])
        matched = archive.get('stable') and archive.get('kind')=='file' and archive.get('sha256')==value['sha256'] and archive.get('bytes')==value['bytes'] and bool(archive.get('mode',0)&0o111)==value['executable'] and custody['stable_dirs'](dirs)
        return {'status':'preserved' if matched else 'capture-uncertain','working':value,'archive':archive}
    finally:
        for fd,_,_ in reversed(dirs): os.close(fd)

def main():
    """📋 Recheck the authorized scope and retain verified files in a private vault."""
    profile = json.loads(input_bytes(OBS/'other-delete-profile-1022.json',PROFILE_SHA,1024*1024))
    paths = json.loads(input_bytes(PROTECTED,PROTECTED_SHA,1024*1024))
    if len(paths)!=906 or len(set(paths))!=906 or len(profile['rows'])!=427 or sum(row['status']=='candidate' for row in profile['rows'])!=359: raise ValueError('scope changed')
    inventory = {path.casefold() for path in paths}; repo = TICKET.parents[6]
    if repo != Path.cwd(): raise ValueError('source root')
    reader = runpy.run_path(str(TICKET/'working-preimage.py')); custody = runpy.run_path(str(TICKET/'queue-overlap-working-custody.py'))
    vault = VAULT.lstat()
    if not stat.S_ISDIR(vault.st_mode) or vault.st_uid!=os.getuid() or vault.st_mode & 0o077: raise ValueError('vault permissions')
    root = os.open(repo,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    vaultfd = os.open(VAULT,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    out = None
    try:
        opened_vault = os.fstat(vaultfd)
        if (opened_vault.st_dev,opened_vault.st_ino,opened_vault.st_mode,opened_vault.st_uid)!=(vault.st_dev,vault.st_ino,vault.st_mode,vault.st_uid): raise ValueError('vault changed')
        if os.fstat(root).st_dev != vault.st_dev: raise ValueError('vault volume')
        if os.statvfs(repo).f_bavail*os.statvfs(repo).f_frsize < FREE_FLOOR: raise ValueError('disk floor')
        if index_hash(root)!=INDEX_SHA or stable_hash(root,'.gitignore',1024*1024)!=IGNORE_SHA: raise ValueError('index or policy changed')
        os.mkdir(OUTPUT.name,0o700,dir_fd=vaultfd); os.fsync(vaultfd)
        out = os.open(OUTPUT.name,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=vaultfd)
        created = os.fstat(out)
        if created.st_uid!=os.getuid() or created.st_mode & 0o077 or created.st_dev!=vault.st_dev: raise ValueError('output permissions')
        used = 0; preserved = 0; counts = Counter(); deadline = time.monotonic()+10
        with os.fdopen(os.open('working.jsonl',os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=out),'w') as stream:
            for index,row in enumerate(profile['rows']):
                path = row['path']; status = row['status']; detail = {'path':path,'status':status}
                if status=='candidate':
                    parts = path.split('/')
                    if parts[0] not in ALLOWED_ROOTS or not reader['safe_path'](path) or any(part.startswith('._') for part in parts) or protected(path,inventory): detail['status'] = 'excluded-recheck'
                    elif time.monotonic()>deadline: detail['status'] = 'deadline-deferred'
                    elif os.statvfs(repo).f_bavail*os.statvfs(repo).f_frsize<FREE_FLOOR: detail['status'] = 'disk-deferred'
                    else:
                        name = f'{index:03d}.blob'
                        stream.write(json.dumps({'phase':'intent','path':path,'blob':name},ensure_ascii=False)+'\n'); stream.flush(); os.fsync(stream.fileno())
                        try:
                            detail.update(capture_one(root,out,path,name,MAX_BATCH-used,deadline,reader,custody))
                        except (OSError,ValueError,TimeoutError,UnicodeError) as error:
                            detail.update(status='capture-error',error=type(error).__name__)
                        try:
                            artifact = os.stat(name,dir_fd=out,follow_symlinks=False)
                            if not stat.S_ISREG(artifact.st_mode): raise ValueError('artifact type')
                            used += artifact.st_size
                            detail.update(artifact=name,artifactBytes=artifact.st_size)
                        except FileNotFoundError: pass
                        if detail['status']=='preserved': preserved += detail['working']['bytes']
                counts[detail['status']] += 1
                detail['phase'] = 'result'
                stream.write(json.dumps(detail,ensure_ascii=False)+'\n'); stream.flush(); os.fsync(stream.fileno())
                if index%25==0: print(json.dumps({'processed':index+1,'total':427,'preserved':counts['preserved']}),flush=True)
        try: end_verified = index_hash(root)==INDEX_SHA and stable_hash(root,'.gitignore',1024*1024)==IGNORE_SHA
        except (OSError,ValueError): end_verified = False
        summary = {'rows':427,'profileCandidates':359,'status':dict(counts),'preservedBytes':preserved,'artifactBytes':used,'indexAndPolicyStable':end_verified,'profileSha256':PROFILE_SHA,'protectedSha256':PROTECTED_SHA,'indexSha256':INDEX_SHA,'ignoreSha256':IGNORE_SHA,'source':'historical-held-delete-census','atomicSnapshot':False}
        with os.fdopen(os.open('summary.json',os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=out),'w') as f: json.dump(summary,f); f.flush(); os.fsync(f.fileno())
        os.fsync(out); os.fsync(vaultfd)
        print(json.dumps(summary),flush=True)
    finally:
        if out is not None: os.close(out)
        os.close(vaultfd)
        os.close(root)

if __name__ == '__main__': main()
