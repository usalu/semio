import json,os,hashlib,shutil,sys
store='/Users/Shared/semio-store/v1'
root='/Users/ueli/Documents/semio/'
d=json.load(open('🗑️generated/fv/stale-heads.json'))
dry='--apply' not in sys.argv
def blob(sha):
    for base in (store+'/blobs',store+'/blob'):
        for cand in (f'{base}/{sha[:2]}/{sha}',f'{base}/{sha[:2]}/{sha[2:4]}/{sha}',f'{base}/{sha}'):
            if os.path.exists(cand): return cand
ok=skipped=0
index=[]
for x in d:
    path=x['path']; mid=x['mid'][3]; head=x['head'][3]
    if x['disk']!=head: skipped+=1; continue
    b=blob(mid)
    if b is None: print('NO BLOB',mid[:10],path[-80:]); skipped+=1; continue
    data=open(b,'rb').read()
    if hashlib.sha256(data).hexdigest()!=mid: print('BAD BLOB',path[-80:]); skipped+=1; continue
    if not dry:
        target=root+path
        os.makedirs('🗑️generated/fv/restore-backup',exist_ok=True)
        shutil.copy2(target,'🗑️generated/fv/restore-backup/'+head)
        index.append({'path':path,'backup':head,'restored':mid,'owner':x['mid'][1],'reverter':x['head'][1]})
        mode=os.stat(target).st_mode
        tmp=target+'.fv-restore.tmp'
        open(tmp,'wb').write(data); os.chmod(tmp,mode); os.replace(tmp,target)
    ok+=1
if not dry: json.dump(index,open('🗑️generated/fv/restore-index.json','w'),ensure_ascii=False)
print('would restore' if dry else 'restored',ok,'skipped',skipped)
