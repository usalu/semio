"""📖️ Accounts for the tool versions of a worker by the change journal: a version is explained when a record of the hub, with texts exchanged that the journal names, gives exactly its fingerprint (SHA-256 of the record). For every file: the newest edit before the version was sealed, the text that edit replaced, and the text the first LATER edit replaced (a hub that sends late leaves the old text on the workers). It needs no hub that has caught up. Usage: python3 -I explain-by-journal.py <reading.json> [HHMM since when, default 1200] ; ONLY_ENTRY=<prefix> for one tool; NEAR_SECONDS=<1200> how long an edit may be on its way; OWN_TEXTS='<path ending>=<sha>,…' for files the machine keeps in a version of its own. Exit 0 every version known or recomputed, 1 at least one not, 3 reading not whole. Reads only, on the hub."""
import glob,hashlib,json,os,re,sys,time
C='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/⚡️cache/implementation/';O='/Users/Shared/semio-store/v1/origins/';B='/Users/Shared/semio-store/v1/blobs/';v=json.load(open(sys.argv[1]));T=lambda t:time.strftime('%T',time.localtime(t/1000));only=os.environ.get('ONLY_ENTRY','')
if not v['entries'] or any(r['note'] or r['digest'] is None and 'current.json' in r['files'] for r in v['entries'].values()):print('reading not whole');sys.exit(3)
todo={};known=[]
for n,r in sorted(v['entries'].items()):
    if r['digest'] and n.startswith(only):(known if os.path.isfile(C+n+'/'+r['digest']+'.seal.json') else todo.setdefault(n,r) and []).append(n)
for n in known:print(n[:8],v['entries'][n]['digest'][:12],'known to the hub')
records={n:[(f,open(f,encoding='utf8').read()) for f in sorted((f for f in glob.glob(C+n+'/*.json') if re.fullmatch('[0-9a-f]{64}\\.json',os.path.basename(f))),key=os.path.getmtime,reverse=True)[:4]] for n in todo}
paths={f['path'] for rows in records.values() for _,t in rows for f in json.loads(t)['files']};need=[p.encode() for p in ()];now=time.localtime();h=sys.argv[2] if len(sys.argv)>2 else '1200';since=time.mktime((now.tm_year,now.tm_mon,now.tm_mday,int(h[:2]),int(h[2:]),0,0,0,-1))*1000;chain={};lines=0
for o in os.listdir(O):
    for s in glob.glob(O+o+'/segments/*.jsonl'):
        if os.path.getmtime(s)*1000<since:continue
        for l in open(s,encoding='utf8',errors='replace'):
            m=re.search(r'"hlc":"(\d+)-',l)
            if not m or int(m[1])<since or '🎫️tickets/🎆' in l:continue
            lines+=1;e=json.loads(l)
            if e.get('path') in paths and e.get('operation')=='put':chain.setdefault(e['path'],[]).append((int(m[1]),o,e['sha256'],e.get('bytes'),e.get('base')))
print(lines,'journal lines,',len(chain),'files of the tools edited since',h,time.strftime('at %T'),flush=True)
def size(h):
    try:b=open(B+h[:2]+'/'+h,'rb').read()
    except OSError:return None
    return len(b) if hashlib.sha256(b).hexdigest()==h else None
def at(moment,near=int(os.environ.get('NEAR_SECONDS','1200'))*1000):
    """🕰️ The text every edited file had at that moment, first; then what it may have had instead when an edit was on its way (twenty minutes before or after)."""
    out={}
    for p,rows in chain.items():
        rows.sort();old=[r for r in rows if r[0]<=moment];late=[r for r in rows if r[0]>moment];got=[]
        if old:got.append((old[-1][2],old[-1][3],f'{old[-1][1]} {T(old[-1][0])}'))
        if late and late[0][4] and (not old or late[0][0]-moment<near):got.append((late[0][4],size(late[0][4]),f'the text before {late[0][1]} {T(late[0][0])}'))
        if late and late[0][1]=='g1-server' and late[0][0]-moment<near*3:got.insert(0,(late[0][2],late[0][3],f'as the hub had it, journal only {T(late[0][0])}'))
        if old and old[-1][4] and moment-old[-1][0]<near:got.append((old[-1][4],size(old[-1][4]),f'the text before {old[-1][1]} {T(old[-1][0])}'))
        seen=set();out[p]=[g for g in got if g[1] is not None and not(g[0] in seen or seen.add(g[0]))]
    return out
why=set()
def specifiers(h):
    return set(re.findall(r"""(?:from|import)\s*\(?\s*["']([^"']+)["']""",re.sub(r'(?:import|export)\s+type\b[^;]*?from\s*["\'][^"\']+["\']','',open(B+h[:2]+'/'+h,encoding='utf8',errors='replace').read())))
def shaped(record,texts,extra={},known={}):
    """🌿️ The record with these texts: an import the text does not have goes, and with it every file nobody imports any more. None when a text imports what the record does not know."""
    entry=record['entry'];files={f['path']:f for f in record['files']};roots=set(files)-{t for f in files.values() for t in (f.get('imports') or {}).values()}
    files={**extra,**files}
    for p,(h,z,_) in texts.items():
        f=files.get(p)
        if f is None or f['sha256']==h:continue
        if (p,h) in known:files[p]=known[(p,h)];continue
        imports=dict(f.get('imports') or {})
        if p.endswith(('.ts','.tsx','.mjs','.js')):
            text=open(B+h[:2]+'/'+h,encoding='utf8',errors='replace').read();lack=[x for x in specifiers(h) if x.startswith('.') and x not in imports]
            for x in lack:
                t=os.path.normpath(os.path.join(os.path.dirname(p),x))
                if t not in files:why.add((p,x));return None
                imports[x]=t
            if lack:imports=dict(sorted(imports.items()))
            imports={k:t for k,t in imports.items() if any(q+k+q in text for q in '"\'`')}
        files[p]={**f,'sha256':h,**({'size':z} if 'size' in f else {}),**({'imports':imports} if 'imports' in f else {})}
    keep=set();todo=[*roots]
    while todo:
        q=todo.pop()
        if q in keep or q not in files:continue
        keep.add(q);todo.extend((files[q].get('imports') or {}).values())
    return {**record,'files':[files[q] for q in sorted(keep)]}
enc=lambda x:json.dumps(x,ensure_ascii=False,separators=(',',':'));bad=0;own={}
for word in filter(None,os.environ.get('OWN_TEXTS','').split(',')):
    end,h=word.rsplit('=',1);h=os.path.basename(glob.glob(B+h[:2]+'/'+h+'*')[0]);own.update({p:(h,size(h),'its own version') for p in paths if p.endswith(end)})
for n,r in todo.items():
    g=r['digest'];edits=at(r['files']['current.json'][1]);hit=None;tried=[]
    for name,text in records[n]:
        record=json.loads(text);extra={f['path']:f for _,other in records[n] for f in json.loads(other)['files']};known_={(f['path'],f['sha256']):f for _,other in records[n] for f in json.loads(other)['files']};here=set(extra);sure={p:x[0] for p,x in edits.items() if x and p in here};loose=[(p,x) for p,x in edits.items() if len(x)>1 and p in here];ways=1
        for _,x in loose:ways*=len(x)
        tried.append((os.path.basename(name)[:8],len(sure),ways))
        if only and name==records[n][0][0]:print('sealed',T(r['files']['current.json'][1]),'ways',ways,[(p[-40:],[c[2] for c in x]) for p,x in loose],flush=True)
        if ways>5000:continue
        for combo in __import__('itertools').product(*[x for _,x in loose]):
            texts={**sure,**{p:c for (p,_),c in zip(loose,combo)},**own};made=shaped(record,texts,extra,known_)
            if made is not None and hashlib.sha256(enc(made).encode()).hexdigest()==g:hit={p:c for p,c in texts.items() if (was:=next((f['sha256'] for f in record['files'] if f['path']==p),None)) and was!=c[0]},len(record['files'])-len(made['files']);break
        if hit is not None:break
    if hit is None:bad+=1;print(n[:8],g[:12],'NOT EXPLAINED (record, files, ways):',tried,[(p[-45:],[c[2] for c in x]) for p,x in loose] if only else '',sorted(why)[:4],flush=True)
    else:
        moment=r['files']['current.json'][1];fresh=[(p,c) for p,c in hit[0].items() if p in own or any(abs(x[0]-moment)<3600000 for x in chain[p])]
        print(n[:8],g[:12],"RECOMPUTED from the hub's",os.path.basename(name)[:12],'of',T(os.path.getmtime(name)*1000)+f', {len(hit[0])} texts of the journal, {-hit[1]:+d} files; of the hour around {T(moment)}:','; '.join(f'{p[-42:]} {c[0][:8]} ({c[2]})' for p,c in fresh) or 'none',flush=True)
print(v['origin'],v['at'],'EXPLAINED' if not bad else f'{bad} NOT EXPLAINED');sys.exit(1 if bad else 0)
