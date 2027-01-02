"""🧲️ Finds every file the Rust sources and manifests below some folders name and live lacks, fetches all versions from the Macs, chooses one and looks again with it, until nothing new is named. Choice: one version everywhere, else the one of the Mac that sent the file naming it (by the store's journals, or the Mac the naming text was taken from), else the earliest, since a later one was mostly written because the first was missing; every choice between several is listed. Writes the texts and a set for lay-set.py; touches nothing else. Usage, from the checkout root: nice python3 -I gather-absent.py <out folder> <g1-mNN,…> <folder>… [--manifests]"""
import collections,concurrent.futures as cf,hashlib,importlib.util,json,os,re,sys,time
D=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,D);import ask_mac
def mod(n):
    s=importlib.util.spec_from_file_location(n.replace('-','_'),D+'/'+n+'.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
W=mod('mods-without-file');R=re.compile(r'\binclude(?:_str|_bytes)?!\s*\(\s*"((?:[^"\\]|\\.)+)"\s*,?\s*\)');h=lambda b:hashlib.sha256(b).hexdigest()
def asks(p,t):
    d=os.path.dirname(p)
    if p.endswith('Cargo.toml'):
        L=[x for x in re.findall(r'path\s*=\s*"([^"]+)"',t)]
        for m in re.finditer(r'(?:^|\n)members\s*=\s*\[(.*?)\]',t,re.S):L+=re.findall(r'"([^"*]+)"',m[1])
        return {os.path.normpath(d+'/'+x+('' if x.endswith('.rs') else '/Cargo.toml')) for x in L}
    return {os.path.normpath(os.path.join(d,*i,n)) for i,n in W.named(t)}|{os.path.normpath(os.path.join(d,re.sub(r'\\u\{([0-9a-fA-F]+)\}',lambda m:chr(int(m[1],16)),x))) for x in R.findall(re.sub(r'(?m)^\s*//.*$','',t)) if '…' not in x}
def main():
    a=[x for x in sys.argv[1:] if not x.startswith('--')];out,macs,roots=a[0].rstrip('/')+'/',a[1].split(','),a[2:];man='--manifests' in sys.argv;os.makedirs(out,exist_ok=True)
    import glob,pickle
    S='/Users/Shared/semio-store/v1/origins/';H=re.compile(r'"hlc":"(\d{13})-\d+-([\w-]+)"');cache=out+'answers.pickle';C=pickle.load(open(cache,'rb')) if os.path.isfile(cache) and time.time()-os.path.getmtime(cache)<1800 else {};sender={}
    def learn(P):
        need={p for p in P if p not in sender};[sender.setdefault(p,(0,'')) for p in need]
        if not need:return
        for f in glob.glob(S+'*/segments/*.jsonl'):
            for l in open(f,encoding='utf8',errors='replace'):
                m=H.search(l)
                if not m or '"path":"' not in l:continue
                q=json.loads(l)
                if q.get('path') in need and q.get('operation')=='put' and m[2]!='g1-server' and (int(m[1]),m[2])>sender[q['path']]:sender[q['path']]=(int(m[1]),m[2])
    gone={x.strip() for x in open(D+'/deleted-on-30-december.txt',encoding='utf8')};todo=[]
    for r in roots:
        if not os.path.isdir(r):sys.exit('no such folder: '+r)
        for d,s,F in os.walk(r):
            s[:]=[x for x in s if x not in('target','node_modules','.cache')];todo+=[d+'/'+f for f in F if f.endswith('.rs') or man and f=='Cargo.toml']
    chosen={};by=collections.defaultdict(set);nowhere={};texts={p:open(p,encoding='utf8',errors='replace').read() for p in todo};notes=[]
    while texts:
        miss=set()
        for p,t in texts.items():
            for q in asks(p,t):
                if not os.path.isfile(q) and q not in chosen and q not in nowhere:miss.add(q);by[q].add(p)
        texts={}
        if not miss:break
        bad=sorted(q for q in miss if q in gone or q.startswith('..'));[notes.append('NOT FETCHED '+q) for q in bad];miss-=set(bad);[nowhere.setdefault(q,'not fetched') for q in bad]
        ask=sorted(miss|{p for q in miss for p in by[q] if os.path.isfile(p)})
        def one(m):
            have=C.get(m,{});todo=[p for p in ask if p not in have]
            try:
                if todo:have={**have,**ask_mac.read(m,todo)};C[m]=have
                return m,{p:have.get(p) for p in ask}
            except BaseException as e:return m,str(e)[:160]
        with cf.ThreadPoolExecutor(8) as x:ans=dict(x.map(one,macs))
        pickle.dump(C,open(cache,'wb'));learn({p for q in miss for p in by[q] if os.path.isfile(p)})
        for m,r in list(ans.items()):
            if isinstance(r,str):notes.append('NO ANSWER '+m+': '+r);del ans[m]
        for q in sorted(miss):
            V=collections.defaultdict(list)
            for m,r in ans.items():
                if r.get(q):V[r[q]['sha256']].append((r[q]['mtimeMs'],m,r[q]['data']))
            if not V:nowhere[q]=sorted(by[q])[0];continue
            if len(V)>1:
                src={m for p in by[q] for m in (chosen[p][1] if p in chosen else [sender.get(p,(0,''))[1]])};like=[s for s,v in V.items() if any(m in src for _,m,_ in v)]
                s=(max if like else min)(like or V,key=lambda s:min(x[0] for x in V[s]));notes.append('SEVERAL '+q+' | '+' ; '.join(('* ' if k==s else '')+k[:8]+' '+','.join(x[1] for x in v)+' '+time.strftime('%d. %H:%M',time.localtime(max(x[0] for x in v)/1000)) for k,v in V.items()))
            else:s=next(iter(V))
            for k,v in V.items():open(out+k,'wb').write(v[0][2])
            b=V[s][0][2];chosen[q]=(s,sorted(x[1] for x in V[s]),max(x[0] for x in V[s]))
            if q.endswith(('.rs','Cargo.toml')):texts[q]=b.decode('utf8','replace')
    json.dump({q:out+v[0] for q,v in chosen.items()},open(out+'set.json','w'),ensure_ascii=False)
    for q,(s,m,t) in sorted(chosen.items()):print('FOUND',s[:8],','.join(x[3:] for x in m),time.strftime('%d. %H:%M',time.localtime(t/1000)),q)
    for n in notes:print(n)
    for q,p in sorted(nowhere.items()):print('NOWHERE',q,'<-',p)
    print(len(chosen),'found,',len(nowhere),'nowhere')
if __name__=='__main__':main()
