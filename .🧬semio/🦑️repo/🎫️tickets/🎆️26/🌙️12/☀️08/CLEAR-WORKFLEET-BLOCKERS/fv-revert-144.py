import json,hashlib,os,sys
root='/Users/ueli/Documents/semio/'
D='🗑️generated/fv/'
apply='--apply' in sys.argv
d=json.load(open(D+'recheck-144.json'))
ok=0;amb=[];skip=[]
for o in d:
    if not o['fp']:continue
    if (not o['strong']) or o['lastby']=='g1-m08':amb.append(o);continue
    t=root+o['path']
    if not os.path.exists(t):skip.append((o['path'],'missing'));continue
    cur=hashlib.sha256(open(t,'rb').read()).hexdigest()
    if cur!=o['M']:skip.append((o['path'],'disk moved on'));continue
    b=D+'restore-backup/'+o['S']
    if not os.path.exists(b) or hashlib.sha256(open(b,'rb').read()).hexdigest()!=o['S']:skip.append((o['path'],'no backup'));continue
    if apply:
        mb=D+'restore-backup/'+o['M']
        if not os.path.exists(mb):open(mb,'wb').write(open(t,'rb').read())
        data=open(b,'rb').read();mode=os.stat(t).st_mode;tmp=t+'.fv-restore.tmp'
        open(tmp,'wb').write(data);os.chmod(tmp,mode);os.replace(tmp,t)
    ok+=1
json.dump({'ambiguous':[[a['path'],a['owner'],a['lastby'],a['reverter'],a['strong']] for a in amb],'skipped':skip},open(D+'revert-144-report.json','w'),ensure_ascii=False)
print('apply' if apply else 'dry','revert',ok,'ambiguous',len(amb),'skipped',len(skip),skip[:5])
