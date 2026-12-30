"""🧿️ Watches everything one worker publishes. A put or delete whose base is not the version the path had just before may be old text over new, OR newer work whose base was lost: the lines lost and gained are printed, somebody has to read them. At such an event it at once prepares `m18-blind-back-<time>-stage` (text = version before, from the store; base = that worker's text; nothing is landed), prints it and ends. Store records only. Usage: no-base-watch.py <m08> [HH:MM:SS from when, today]"""
import re,glob,hashlib,json,os,shutil,sys,time
M=sys.argv[1];S='/Users/Shared/semio-store/v1/';O=S+'origins/';L=os.path.expanduser('~/.local/share/semio/');f=lambda t:time.strftime('%d. %H:%M:%S',time.localtime(t/1000));x=time.localtime();a=(sys.argv[2] if len(sys.argv)>2 else time.strftime('%H:%M:%S')).split(':');t0=time.mktime((x.tm_year,x.tm_mon,x.tm_mday,*map(int,a),0,0,-1))*1000;at={};heads={}
def read(g):
    n=at.get(g,0)
    with open(g,'rb') as h: h.seek(n);b=h.read()
    b=b[:b.rfind(b'\n')+1];at[g]=n+len(b);r=[]
    for l in b.splitlines():
        try:e=json.loads(l)
        except ValueError: continue
        if e.get('path') and e.get('hlc'): r.append(e)
    return r
def news():
    r=[]
    for g in glob.glob(O+'*/segments/*.jsonl'):
        if '/._' in g: continue
        try:
            if os.path.getsize(g)!=at.get(g,-1): r+=read(g)
        except OSError: pass
    return sorted(r,key=lambda e:e['hlc'])
RISK={}
try:
    for l in open(L+'unsealed-2026-12-29/'+M+'-risk.tsv').read().split('\n'):
        c=l.split('\t')
        if len(c)>3: RISK[c[0]]=(c[1],c[3])
except OSError: pass
def judged(e):
    r=RISK.get(e['path']);return '| not on the risk list' if not r else f"| judged {r[1]}"+('' if (e.get('sha256') or '').startswith(r[0][:8]) else ' (for another text)')
def diff(a,b):
    import difflib
    try:A,B=[open(S+f'blobs/{s[:2]}/{s}',errors='replace').read().splitlines() for s in(a,b)]
    except (OSError,TypeError): return '| texts not both in the store'
    d=list(difflib.unified_diff(A,B,n=0,lineterm=''))[2:];return f"| lines lost {sum(x[0]=='-' for x in d)}, gained {sum(x[0]=='+' for x in d)}"
WRITTEN={}
for g in sorted(glob.glob(L+M+'-listing-*/walk-whole.json'),key=os.path.getmtime):
    for q,v in json.load(open(g))['files'].items(): WRITTEN[q]=v[1]
NAME=re.compile(r'^\s*(?:export\s+(?:default\s+)?(?:async\s+)?(?:abstract\s+)?(?:const|let|function\*?|class|interface|type|enum)|pub(?:\([^)]*\))?\s+(?:async\s+|unsafe\s+|const\s+)*(?:fn|struct|enum|trait|type|mod|const|static))\s+(\w+)')
def verdict(e,h):
    import difflib
    w=WRITTEN.get(e['path']);u=int(h['hlc'][:13]);state=RISK.get(e['path'],('',''));same=state[0] and (e.get('sha256') or '').startswith(state[0][:8])
    try:A,B=[open(S+f'blobs/{s[:2]}/{s}',errors='replace').read().splitlines() for s in(h['sha256'],e['sha256'])];d=list(difflib.unified_diff(A,B,n=0,lineterm=''))[2:];lost=sum(x[0]=='-' for x in d);new=sum(x[0]=='+' for x in d)
    except (OSError,KeyError,TypeError): lost=new=None;A=B=[]
    names=lambda T:{m[1] for m in map(NAME.match,T) if m};away=sorted(names(A)-names(B))
    when='not listed' if w is None else f(w)+(' AFTER' if w>u else ' BEFORE')+' the version it replaced'
    if same and state[1] in('conflict','clean-merge','old-version'): v='OLDER (risk list)'
    elif lost and h['hlc'].split('-',2)[2] not in('g1-server','g1-'+M): v='RIVAL: the version before came from another worker, read both'
    elif same and state[1]=='live-is-base': v='FURTHER WORK (risk list)'
    elif w is not None and lost is not None and w>u and new>=lost: v='FURTHER WORK (by date and lines)'
    elif w is not None and lost is not None and w<=u and lost>0: v='OLDER (by date and lines)'
    else: v='UNCLEAR, read it'
    if away: v='NAMES GONE '+','.join(away[:8])+' (read who uses them; '+v+')'
    return f'| {v}; written there {when}; lines lost {lost}, new {new}'
def back(bad):
    n=M+'-blind-back-'+time.strftime('%H%M%S')+'-stage';d=L+n+'/';B={};D=[]
    for e,h in bad:
        if h.get('operation')!='put': D.append(e['path']);B[e['path']]=e.get('sha256');continue
        s=h['sha256'];src=S+f'blobs/{s[:2]}/{s}'
        if not os.path.exists(src) or hashlib.sha256(open(src,'rb').read()).hexdigest()!=s: print('   NO TEXT in the store for',e['path'],s[:10]);continue
        o=d+'tree/'+e['path'];os.makedirs(os.path.dirname(o),exist_ok=True);shutil.copyfile(src,o);B[e['path']]=e.get('sha256')
    os.makedirs(d,exist_ok=True);json.dump({'version':1,'id':n,'lane':'agent','title':'the versions before this machine published another text over them','bases':B,'deletes':D},open(d+'stage.json','w'),ensure_ascii=False,indent=1);return n
SAVED={}
try:
    for l in open(L+'unsealed-2026-12-29/'+M+'.saved.tsv').read().split('\n')[1:]:
        c=l.split('\t')
        if len(c)>5: SAVED.setdefault(c[0],set()).add(c[1])
except OSError: pass
left=0
n=0;shown=0;first=True
while True:
    bad=[]
    for e in news():
        h=heads.get(e['path'])
        if e['hlc'].endswith('-g1-'+M) and int(e['hlc'][:13])>=t0:
            n+=1
            if e.get('sha256') in SAVED.get(e['path'],()):
                left+=1
                if left in(1,50,500,5000): print(time.strftime('%H:%M:%S'),'OLD UNSENT WORK LEAVES:',left,'so far, now',f(int(e['hlc'][:13])),e['path'],flush=True)
            if h and h['hlc']<e['hlc'] and h.get('sha256')!=e.get('sha256') and (h.get('sha256') or None)!=(e.get('base') or None): bad.append((e,h))
        if not h or e['hlc']>h['hlc']: heads[e['path']]=e
    if first: first=False;print(time.strftime('%H:%M:%S'),len(heads),'paths known',flush=True)
    if bad:
        print(time.strftime('%H:%M:%S'),'EVENT over another version (compare before restoring):',len(bad))
        for e,h in bad: print('  ',f(int(e['hlc'][:13])),e['operation'],(e.get('sha256') or '-')[:10],'base',(e.get('base') or 'NONE')[:10],'| before',h['operation'],(h.get('sha256') or '-')[:10],h['hlc'].split('-',2)[2],f(int(h['hlc'][:13])),e['path'],verdict(e,h))
        old=[b for b in bad if not verdict(*b).startswith('| FURTHER')];print('   prepared (without the further work):',back(old) if old else 'nothing',flush=True)
        if old: break
    if time.time()-shown>1800: shown=time.time();print(time.strftime('%H:%M:%S'),n,'events of',M,'since the start, none dangerous',flush=True)
    time.sleep(6)
