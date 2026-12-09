import os,json,datetime,pickle,subprocess,base64,hashlib,difflib,tempfile,sys
SC='/private/tmp/claude-501/s/066090304875/scratchpad/'
REPO='/Users/ueli/Documents/semio/'
IMPL=REPO+'.🧬semio/🦑️repo/⚡️cache/implementation/f4f42a1b35aea802/'
L=pickle.load(open(SC+'L.pkl','rb'));U=pickle.load(open(SC+'U.pkl','rb'));(obs,)=pickle.load(open(SC+'obs.pkl','rb'))
prom={json.loads(l)['digest']:json.loads(l)['atMs']/1000 for l in open(IMPL+'promotions.jsonl')}
snap={}
for t,d in obs:
    s=json.load(open(IMPL+d+'.json'));snap[d]={f['path']:f for f in s['files']};del s
def git(rev,p):
    r=subprocess.run(['git','-C',REPO,'show',rev+':'+p],capture_output=True);return r.stdout if r.returncode==0 else None
T=lambda y,mo,d,h,mi:datetime.datetime(y,mo,d,h,mi).timestamp()
FM=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M')
def merge3(cur,base,theirs):
    with tempfile.TemporaryDirectory(dir=SC) as td:
        for n,b in (('c',cur),('b',base),('t',theirs)): open(td+'/'+n,'wb').write(b)
        r=subprocess.run(['git','merge-file','-p','--diff3',td+'/c',td+'/b',td+'/t'],capture_output=True)
        return r.stdout,r.returncode
def stage_vals(d,p):
    try:
        sj=json.load(open(d+'/stage.json'));sha=sj['bases'].get(p)
        tp=d+'/tree/'+p
        if not os.path.exists(tp): return None
        S=open(tp,'rb').read()
        B=open(d+'/base/'+sha,'rb').read() if sha else b''
        return B,S
    except Exception as e: return None
out=[]
nostage=[(t,i,b) for t,i,b,d in L if not d or not os.path.isdir(d)]
print('landed without stage dir',[(FM(t),i) for t,i,b in nostage])
res={}
for p in sorted(U):
    series=[]
    g0=git('HEAD~1',p)
    if g0 is not None: series.append((T(2026,12,6,3,39),'git0',g0))
    g1=git('HEAD',p)
    series.append((T(2026,12,7,12,53),'git1',g1))
    for t,d in obs:
        e=snap[d].get(p)
        series.append((t,d[:6],base64.b64decode(e['base64']) if e and 'base64' in e else None))
    try: series.append((os.path.getmtime(REPO+p)+0.0,'live',open(REPO+p,'rb').read()))
    except: series.append((T(2026,12,8,0,45),'live',None))
    series=[s for s in series if s[2] is not None or s[1]=='live']
    # drop: keep live last with t=now
    series.sort(key=lambda x:x[0] if x[1]!='live' else 9e99)
    for (ta,na,va),(tb,nb,vb) in zip(series,series[1:]):
        if va==vb: continue
        lds=[(t,i,d) for t,i,b,d in L if ta<t<=tb+600 and d and os.path.isdir(d) and os.path.exists(d+'/tree/'+p)]
        cur=va;conf=False;ids=[]
        for t,i,d in lds:
            sv=stage_vals(d,p)
            if not sv: continue
            B,S=sv
            if cur==B: cur=S
            else:
                cur,rc=merge3(cur,B,S)
                if rc!=0: conf=True
            ids.append(i)
        res[(p,na,nb)]=(ta,tb,ids,cur==vb,conf,len(va),len(vb))
        if cur!=vb or not ids:
            out.append((p,na,nb,FM(ta),FM(min(tb,9.9e9)) if nb!='live' else 'live',ids,cur==vb,conf))
pickle.dump(res,open(SC+'res.pkl','wb'))
for o in out: print(o[0].replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/'),o[1:])
