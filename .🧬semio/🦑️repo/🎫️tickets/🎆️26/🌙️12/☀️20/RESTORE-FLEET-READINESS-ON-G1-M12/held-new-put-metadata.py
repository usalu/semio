"""📏 Observe physical eligible paths using descriptor-held parents and no content reads."""
from collections import Counter
import hashlib,json,os,runpy,stat,time
from pathlib import Path
T=Path(__file__).parent; OBS=T/'🗑️generated/queue-custody-0937'; W=runpy.run_path(str(T/'held-other-delete-custody.py')); C=runpy.run_path(str(T/'queue-overlap-working-custody.py')); R=runpy.run_path(str(T/'working-preimage.py'))
P='f7a794bff7ea7b5f23e3e6394bdc4ad682bfa6ee8ce10197d7c267f23b920de4'; INDEX=W['INDEX_SHA'];IGNORE=W['IGNORE_SHA']; data=json.loads(W['input_bytes'](OBS/'new-put-boundary-profile-1038.json',P,1048576)); assert len(data['rows'])==1170
root=os.open(T.parents[6],os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW);counts=Counter();total=0;rows=[];deadline=time.monotonic()+15
try:
 if W['index_hash'](root)!=INDEX or W['stable_hash'](root,'.gitignore',1048576)!=IGNORE:raise ValueError('index or policy changed')
 for row in data['rows']:
  path=row['path'];kind=row['status'];detail={'path':path,'status':kind}
  if kind=='candidate':
   if time.monotonic()>deadline:detail['status']='deadline-deferred'
   elif path.split('/')[0] not in {'🧰️framework','✏️s'} or not R['safe_path'](path) or any(x.startswith('._') for x in path.split('/')):detail['status']='excluded-recheck'
   else:
    try:
     dirs,parent,leaf=C['parent_of'](root,path)
     try:
      if os.fstat(parent).st_dev!=os.fstat(root).st_dev or any(os.fstat(fd).st_dev!=os.fstat(root).st_dev for fd,_,_ in dirs) or not C['stable_dirs'](dirs):raise ValueError('parent')
      try:info=os.stat(leaf,dir_fd=parent,follow_symlinks=False)
      except FileNotFoundError:detail['status']='sampled-absent'
      else:
       if not C['stable_dirs'](dirs):raise ValueError('changed parent')
       if stat.S_ISREG(info.st_mode):detail.update(status='regular',bytes=info.st_size);total+=info.st_size
       elif stat.S_ISLNK(info.st_mode):detail['status']='link-deferred'
       else:detail['status']='nonregular-deferred'
     finally:
      for fd,_,_ in reversed(dirs):os.close(fd)
    except (OSError,ValueError):detail['status']='uncertain'
  counts[detail['status']]+=1;rows.append(detail)
 if W['index_hash'](root)!=INDEX or W['stable_hash'](root,'.gitignore',1048576)!=IGNORE:raise ValueError('index or policy changed after profile')
finally:os.close(root)
result={'version':1,'profileSha256':P,'indexSha256':INDEX,'ignoreSha256':IGNORE,'regularBytes':total,'counts':dict(counts),'onlyMetadata':True,'rows':rows};raw=json.dumps(result,ensure_ascii=False).encode();out=OBS/'new-put-metadata-1038.json';fd=os.open(out,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600)
with os.fdopen(fd,'wb') as f:f.write(raw);f.flush();os.fsync(f.fileno())
print(json.dumps({'counts':dict(counts),'regularBytes':total,'metadataSha256':hashlib.sha256(raw).hexdigest(),'indexStable':True,'ignoreStable':True}))
