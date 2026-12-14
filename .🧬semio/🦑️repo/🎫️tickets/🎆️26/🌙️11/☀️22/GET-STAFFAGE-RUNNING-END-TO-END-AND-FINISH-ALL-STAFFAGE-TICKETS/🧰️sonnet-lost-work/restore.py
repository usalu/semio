import json,os,sys,hashlib,shutil
R='/Users/ueli/Documents/semio'; G=sys.argv[1]
rows={r['path']:r for r in json.load(open(G+'/classified.json'))}
sha=lambda p: hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
res=[]
for p in json.load(open(sys.argv[2])):
    r=rows[p]; lp=f"{R}/.cache/f/lost/{r['lost']}/{p}"; t=R+'/'+p
    if sha(t)!=r['live']: res.append((p,'SKIP-live-changed')); continue
    if sha(lp)!=r['lostsha']: res.append((p,'SKIP-lost-changed')); continue
    tmp=t+'.restore-tmp'; shutil.copyfile(lp,tmp)
    try: shutil.copymode(t,tmp)
    except Exception: pass
    os.replace(tmp,t)
    res.append((p,'RESTORED' if sha(t)==r['lostsha'] else 'FAIL'))
json.dump(res,open(G+'/restore-'+sys.argv[3]+'.json','w'),ensure_ascii=False)
import collections; print(collections.Counter(x[1] for x in res))
for p,s in res:
    if s!='RESTORED': print(s,p)
