"""📦 Preserve bounded held-put working variants with durable intent receipts."""
from collections import Counter
import json,os,runpy,stat,sys,time
from pathlib import Path
T=Path(__file__).parent;W=runpy.run_path(str(T/'held-other-delete-custody.py'));C=runpy.run_path(str(T/'queue-overlap-working-custody.py'));R=runpy.run_path(str(T/'working-preimage.py'));OBS=T/'🗑️generated/queue-custody-0937';SHA='6107a3f51319e4b5eb879edda0c4451cc5f915121925bf92a718a26fea999b1d';CAP=8*1024*1024
batch=int(sys.argv[1]);assert 0<=batch<4
meta=json.loads(W['input_bytes'](OBS/'new-put-metadata-1038.json',SHA,1048576)); rows=[r for r in meta['rows'] if r['status']=='regular']; assert len(rows)==1047
selected=rows[batch*300:(batch+1)*300];vault=W['VAULT']; output='g1-m12-20261227-put-working-1038-'+str(batch);repo=T.parents[6]
if repo!=Path.cwd():raise ValueError('source root')
info=vault.lstat();assert stat.S_ISDIR(info.st_mode) and info.st_uid==os.getuid() and not info.st_mode&0o077
root=os.open(repo,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW);vf=os.open(vault,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW);out=None
try:
 a=os.fstat(vf);assert (a.st_dev,a.st_ino,a.st_uid,a.st_mode)==(info.st_dev,info.st_ino,info.st_uid,info.st_mode) and os.fstat(root).st_dev==a.st_dev
 if W['index_hash'](root)!=W['INDEX_SHA'] or W['stable_hash'](root,'.gitignore',1048576)!=W['IGNORE_SHA']:raise ValueError('index or policy changed')
 if os.statvfs(repo).f_bavail*os.statvfs(repo).f_frsize<W['FREE_FLOOR']:raise ValueError('disk floor')
 os.mkdir(output,0o700,dir_fd=vf);os.fsync(vf);out=os.open(output,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW,dir_fd=vf);counts=Counter();used=0;preserved=0;deadline=time.monotonic()+10
 with os.fdopen(os.open('working.jsonl',os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=out),'w') as stream:
  for i,row in enumerate(selected):
   path=row['path'];detail={'path':path,'phase':'result'};parts=path.split('/')
   if parts[0] not in {'🧰️framework','✏️s'} or not R['safe_path'](path) or any(x.startswith('._') for x in parts):detail['status']='excluded-recheck'
   elif time.monotonic()>deadline:detail['status']='deadline-deferred'
   elif os.statvfs(repo).f_bavail*os.statvfs(repo).f_frsize<W['FREE_FLOOR']:detail['status']='disk-deferred'
   else:
    name=f'{batch*300+i:04d}.blob';stream.write(json.dumps({'phase':'intent','path':path,'blob':name},ensure_ascii=False)+'\n');stream.flush();os.fsync(stream.fileno())
    try:detail.update(W['capture_one'](root,out,path,name,CAP-used,deadline,{**R,'read':lambda parent,leaf,limit: R['read'](parent,leaf,limit,max_bytes=min(row['bytes'],CAP-used))},C))
    except (OSError,ValueError,TimeoutError,UnicodeError) as e:detail.update(status='capture-error',error=type(e).__name__)
    try:
     artifact=os.stat(name,dir_fd=out,follow_symlinks=False)
     if not stat.S_ISREG(artifact.st_mode):raise ValueError('artifact type')
     used+=artifact.st_size;detail.update(artifact=name,artifactBytes=artifact.st_size)
    except FileNotFoundError:pass
    if detail['status']=='preserved':preserved+=detail['working']['bytes']
   counts[detail['status']]+=1;stream.write(json.dumps(detail,ensure_ascii=False)+'\n');stream.flush();os.fsync(stream.fileno())
   if (i+1)%50==0:print(json.dumps({'batch':batch,'processed':i+1,'total':len(selected),'preserved':counts['preserved']}),flush=True)
 try:stable=W['index_hash'](root)==W['INDEX_SHA'] and W['stable_hash'](root,'.gitignore',1048576)==W['IGNORE_SHA']
 except (OSError,ValueError):stable=False
 summary={'version':1,'batch':batch,'rows':len(selected),'status':dict(counts),'artifactBytes':used,'preservedBytes':preserved,'metadataSha256':SHA,'indexSha256':W['INDEX_SHA'],'ignoreSha256':W['IGNORE_SHA'],'indexAndPolicyStable':stable,'atomicSnapshot':False}
 with os.fdopen(os.open('summary.json',os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=out),'w') as f:json.dump(summary,f);f.flush();os.fsync(f.fileno())
 os.fsync(out);os.fsync(vf);print(json.dumps(summary),flush=True)
finally:
 if out is not None:os.close(out)
 os.close(vf);os.close(root)
