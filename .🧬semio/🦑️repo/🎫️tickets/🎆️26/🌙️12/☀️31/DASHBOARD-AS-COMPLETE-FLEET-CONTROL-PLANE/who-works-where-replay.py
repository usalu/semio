import json,os,pathlib,time,collections
O=pathlib.Path('/Users/Shared/semio-store/v1/origins');now=time.time()*1000;D=3*86400e3;W=6*3600e3
ev=[]
for m in sorted(os.listdir(O)):
    s=O/m/'segments'
    if not m.startswith('g1-') or not s.is_dir(): continue
    for f in os.listdir(s):
        if f.startswith('._') or (s/f).stat().st_mtime*1000<now-D-W: continue
        for l in open(s/f,encoding='utf8',errors='ignore'):
            try:e=json.loads(l)
            except ValueError: continue
            p=e.get('path');h=e.get('hlc')
            if not p or not h: continue
            t=int(h.split('-')[0])
            if t>now-D-W and not p.startswith('.🧬semio') and not p.endswith('.lock') and p!='Cargo.toml': ev.append((t,m,p))
ev.sort();print('changes outside tickets in 3 days',len(ev),collections.Counter(m for _,m,_ in ev).most_common())
def run(key,skip=()):
    last={};warn=collections.Counter();pairs=collections.Counter();ex=[]
    for t,m,p in ev:
        if m in skip: continue
        k=key(p);d=last.setdefault(k,{})
        mine=d.get(m,-1e18)
        if t-mine>W:
            o=[x for x,u in d.items() if x!=m and t-u<=W]
            if o: warn[m]+=1;pairs[tuple(sorted((m,o[0])))]+=1;ex.append((t,m,o,k))
        d[m]=t
    return warn,pairs,ex

par=lambda p:p.rsplit('/',1)[0]
def run(win,key,hub):
    last={};n=collections.Counter();case=[]
    for t,m,p in ev:
        if m=='g1-server' and not hub: continue
        k=key(p);d=last.setdefault(k,{});mine=d.get(m,-1e18)
        if t-mine>win:
            o=[(x,round((t-u)/60e3)) for x,u in d.items() if x!=m and t-u<=win]
            if o and t>now-D:
                n[m]+=1
                if 'arg-schema/📝️staging' in k or 'local-site' in k: case.append((time.strftime('%d %H:%M',time.localtime(t/1000)),m,o,k[-40:]))
        d[m]=t
    return n,case
for h in(.5,2,6):
    for name,key in(('file',lambda p:p),('folder',par)):
        n,c=run(h*3600e3,key,False);print(h,'h',name,'warnings a day',round(sum(n.values())/3),'most on one Mac a day',round(max(n.values())/3),n.most_common(4));print('   cases',c[:6])
# one warning per Mac pair and hour for a folder group
def bundled(win):
    last={};seen=set()
    for t,m,p in ev:
        if m=='g1-server':continue
        d=last.setdefault(par(p),{})
        if t-d.get(m,-1e18)>win:
            for x,u in d.items():
                if x!=m and t-u<=win and t>now-D: seen.add((m,x,int(t//3600e3)))
        d[m]=t
    return len(seen)
for h in(.5,2,6): print('bundled per Mac pair and hour',h,round(bundled(h*3600e3)/3),'a day')
