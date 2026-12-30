import os
L=os.path.expanduser('~/.local/share/semio/');p=L+'code-stages.py';t=open(p,encoding='utf8').read()
def sub(a,b):
    global t
    assert t.count(a)==1,a;t=t.replace(a,b)
sub("stage.json is written last, by a rename.\"\"\"","A file goes only when every relative import of it leads to live or to a file of the same stage; files that import each other stay in one stage; what still lacks a file waits and is looked at again. A code stage older than ten minutes that never landed (no rollback folder) holds nothing. stage.json is written last, by a rename.\"\"\"")
sub("import glob,json,os,re\n","""import glob,json,os,re,time
def imports(p,b):
    if not p.endswith(('.ts','.tsx','.mjs','.mts')) or p.startswith('.🧬semio/🦑️repo/🎫️tickets/'):return []
    return [os.path.normpath(os.path.join(os.path.dirname(p),s.split('?')[0])) for s in re.findall(r'''(?:^|[\\n;])\\s*(?:import|export)\\b[^"'`;]*?["'](\\.{1,2}/[^"'\\n]+)["']''',b.decode('utf8','replace'))]
def whole(X,P,R):
    P=set(P);late={};forms=lambda q:(q,q+'.ts',q+'.tsx',q+'/index.ts')
    while True:
        bad={p:q for p in P for q in imports(p,X[p]) if not any(x in P or os.path.exists(R+x) for x in forms(q))}
        if not bad:break
        late.update(bad);P-=set(bad)
    root={p:p for p in P}
    def top(p):
        while root[p]!=p:p=root[p]
        return p
    for p in P:
        for q in imports(p,X[p]):
            for x in forms(q):
                if x in P:root[top(x)]=top(p)
    sets={}
    for p in sorted(P):sets.setdefault(top(p),[]).append(p)
    return sorted(sets.values()),late
def packs(sets,most=60):
    out=[]
    for s in sets:
        if out and len(out[-1])+len(s)<=most:out[-1]+=s
        else:out.append(list(s))
    return out
""")
sub("glob.glob(L+m+'-asks-*-stage/stage.json'): held|=","glob.glob(L+m+'-asks-*-stage/stage.json'):\n        n=os.path.dirname(f)\n        if '-code-' in os.path.basename(n) and time.time()-os.path.getmtime(f)>600 and not glob.glob(n+'-rollback-*'):continue\n        held|=")
sub("    out=[]\n    for kind,P in(('code',auto),('asks',ask)):\n        for i in range(0,len(P),60):","    sets,late=whole(X,auto,R);no.update({p:'waits for '+q[-60:] for p,q in late.items()});big=[s for s in sets if len(s)>60];ask+=[p for s in big for p in s];code=packs([s for s in sets if len(s)<=60]);out=[]\n    for kind,groups in(('code',code),('asks',[ask[i:i+60] for i in range(0,len(ask),60)])):\n        for P in groups:")
sub("for p in P[i:i+60]: q=D","for p in P: q=D");sub("{p:None for p in P[i:i+60]}","{p:None for p in P}");sub("len(P[i:i+60])))","len(P)))")
compile(t,'x','exec')
old=L+'code-stages-before-whole-sets.py'
if not os.path.exists(old):open(old,'w',encoding='utf8').write(open(p,encoding='utf8').read())
open(p+'.part','w',encoding='utf8').write(t);os.rename(p+'.part',p)
