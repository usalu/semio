import pickle,json,os,difflib,datetime
REPO='/Users/ueli/Documents/semio/'
IMPL=REPO+'.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/'
L=pickle.load(open('L.pkl','rb'))
s=json.load(open(IMPL+'ac6089bda0d2b9a079de0987a5ff2678d71022c966cb49292f52c0043c7fd7a7.json'))
closure={f['path'] for f in s['files']};del s
FM=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M')
def sv(d,p):
    try:
        sj=json.load(open(d+'/stage.json'));sha=sj['bases'].get(p)
        S=open(d+'/tree/'+p,'rb').read();B=open(d+'/base/'+sha,'rb').read() if sha else b''
        return B,S
    except Exception: return None
def ops(B,S):
    b=B.decode('utf8','replace').split('\n');s_=S.decode('utf8','replace').split('\n')
    sm=difflib.SequenceMatcher(None,b,s_,autojunk=False)
    new=[];old=[]
    for tag,i1,i2,j1,j2 in sm.get_opcodes():
        if tag in('replace','insert'): new+=s_[j1:j2]
        if tag in('replace','delete'): old+=b[i1:i2]
    return new,old
stages=[(t,i,d) for t,i,b,d in L if d and os.path.isdir(d)]
# gather files
byfile={}
for t,i,d in stages:
    tr=d+'/tree'
    for root,_,fs in os.walk(tr):
        for f in fs:
            p=os.path.relpath(os.path.join(root,f),tr)
            if p in closure: byfile.setdefault(p,[]).append((t,i,d))
print(len(byfile),'closure files in landed stages')
rep=[]
for p,lst in byfile.items():
    try: live=open(REPO+p,'rb').read().decode('utf8','replace')
    except Exception: rep.append((p,'MISSING-LIVE','','')); continue
    LV=set(x.strip() for x in live.split('\n'))
    lst.sort()
    allops=[(t,i,)+ops(*v) for t,i,d in lst if (v:=sv(d,p))]
    for k,(t,i,new,old) in enumerate(allops):
        later_old=set(x.strip() for tt,ii,n2,o2 in allops[k+1:] for x in o2)
        miss=[n for n in new if n.strip() and len(n.strip())>3 and n.strip() not in LV and n.strip() not in later_old]
        back=[o for o in old if o.strip() and len(o.strip())>3 and o.strip() in LV and o.strip() not in set(x.strip() for tt,ii,n2,o2 in allops[k+1:] for x in n2)]
        if miss or back: rep.append((p,i,miss,back))
for p,i,miss,back in rep:
    if i=='MISSING-LIVE': print('MISSING',p);continue
    print('==',p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/'),i,'newMissing',len(miss),'oldReappeared',len(back))
    for m in miss[:4]: print('   -NEW',m.strip()[:160])
    for m in back[:3]: print('   -OLD',m.strip()[:160])
