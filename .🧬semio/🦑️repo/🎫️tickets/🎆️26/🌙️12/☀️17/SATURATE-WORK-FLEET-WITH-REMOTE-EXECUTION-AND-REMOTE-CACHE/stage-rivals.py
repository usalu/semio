"""🥊️ Checks a stage of new files before it lands: asks all machines for every path, looks into git for deletions, and writes `<stage>-clean-stage` with the files that have neither. A version written LATER on another machine than the sender's, or any other content, counts as a rival. Usage: stage-rivals.py <stage>"""
import json,os,sys,subprocess,hashlib,time,shutil
from concurrent.futures import ThreadPoolExecutor
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';H=os.path.expanduser('~/.local/share/semio/');n=sys.argv[1];S=H+n+'/tree/'
R=H+'repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo';h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest()
P=sorted(os.path.relpath(os.path.join(r,f),S) for r,_,fs in os.walk(S) for f in fs);W={p:h(S+p) for p in P};exist=[p for p in P if os.path.exists(p)]
D=set()
for i in range(0,len(P),100):D|=set(filter(None,subprocess.run(['git','-c','core.quotepath=off','log','--diff-filter=D','--name-only','--format=','--since=2026-11-01','--']+P[i:i+100],capture_output=True,text=True,env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}).stdout.split('\n')))
def ask(m):
    out={}
    for i in range(0,len(P),60):
        for t in (1,2):
            try:
                o=subprocess.run([R,'fleet','mesh','call',m,'read','--json','--language=en','--input='+json.dumps({'paths':P[i:i+60]},ensure_ascii=False)],capture_output=True,text=True,timeout=150).stdout;assert '\ufffd' not in o,'damaged reply, ask again';r=json.loads(o[o.index('{'):]);r=r.get('data',r).get('result',r)
                for x in r['rows']:out[x['path']]=(x.get('sha256') or x.get('error'),x.get('mtimeMs',0))
                for q in r.get('rest') or []:out.setdefault(q if isinstance(q,str) else q.get('path'),('not answered',0))
                break
            except Exception as e:
                if t==2:
                    for q in P[i:i+60]:out.setdefault(q,('no answer',0))
    return m,out
with ThreadPoolExecutor(3) as x:A=dict(x.map(ask,['g1-m%02d'%i for i in (1,2,3,6,7,8,10,11,14,15,16,17,18,20,21,22)]))
riv={};hold={};same={}
for p in P:
    for m,a in A.items():
        s,t=a.get(p,('no answer',0))
        if s==W[p]:same.setdefault(p,[]).append(m)
        elif len(s)==64:riv.setdefault(p,[]).append((m,s[:8],time.strftime('%d. %T',time.localtime(t/1000))))
ok=[p for p in P if p not in riv and p not in D and p not in exist]
print(len(P),'files; clean',len(ok),'; rivals',len(riv),'; deleted before',len(D&set(P)),'; already on live',len(exist));print('machines that answered nothing:',[m for m,a in A.items() if all(len(v[0])!=64 and v[0] in('no answer','refused') for v in a.values())])
for p,v in list(riv.items())[:40]:print('RIVAL',p[-88:],v,'same on',same.get(p))
for p in sorted(D&set(P)):print('DELETED BEFORE',p[-100:])
C=H+n.replace('-stage','')+'-clean-stage/';shutil.rmtree(C) if os.path.exists(C) else None
for p in ok:os.makedirs(os.path.dirname(C+'tree/'+p),exist_ok=True);shutil.copy2(S+p,C+'tree/'+p)
json.dump({'version':1,'id':n+'-clean','lane':'main','title':'New files declared on live, no rival, never deleted','bases':{p:None for p in ok},'deletes':[]},open(C+'stage.json','w'),ensure_ascii=False,indent=1);print(time.strftime('%T'),'written',C)
