"""🌊️ For the hour in which a worker begins to send old work: counts first, compares second. Writes `~/.local/share/semio/<m08>-flood-2026-12-29.log`: EVENT lines (ground, new start, file count falling, first put, way-back stage prepared), a count every minute, one CASE line for each put over another version with its mark. Way-back stages come in batches and are proposals; further work is left out. Store records only, never the machine. Usage: flood-watch.py <m08> <HH:MM:SS from when, today>"""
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
LOG=open(L+M+'-flood-2026-12-29.log','a')
def say(*a): print(time.strftime('%H:%M:%S'),*a,file=LOG,flush=True)
def rd(n):
    for _ in range(4):
        try:return json.load(open(O+'g1-'+M+'/'+n))
        except (OSError,ValueError): time.sleep(.5)
    return {}
c={'new':0,'edit':0,'edit-other-base':0,'over':0,'delete':0,'old work':0};todo=[];st=None;lined=0;batched=time.time();first=True;firstput=False;top=0
say('started, events from',f(t0))
while True:
    a,t=rd('activity.json'),rd('attest.json');q=t.get('queue') or {};k=(t.get('publishGround'),a.get('startedMs'))
    if a and t and k!=st:
        say('EVENT ground',k[0],'started',f(k[1] or 0),'files',t.get('files'),'of',t.get('expected'),'to write',q.get('checkout'),'before',st);st=k
    n=t.get('files') or top
    if top-n>=200: say('EVENT files fell from',top,'to',n);top=n
    top=max(top,n)
    for e in news():
        h=heads.get(e['path'])
        if e['hlc'].endswith('-g1-'+M) and int(e['hlc'][:13])>=t0:
            if not firstput: firstput=True;say('EVENT FIRST PUT',f(int(e['hlc'][:13])),e['operation'],(e.get('sha256') or '-')[:10],'base',(e.get('base') or 'NONE')[:10],e['path'])
            same=h and h.get('sha256')==e.get('base')
            if e['operation']!='put': c['delete']+=1
            elif not h or h['operation']!='put': c['new']+=1
            elif same: c['edit']+=1
            elif h['hlc']<e['hlc'] and h.get('sha256')!=e.get('sha256'): c['over' if not e.get('base') else 'edit-other-base']+=1;todo.append((e,h))
            if e['operation']!='put' and h and h['operation']=='put' and not same: todo.append((e,h))
            if e.get('sha256') in SAVED.get(e['path'],()): c['old work']+=1
        if not h or e['hlc']>h['hlc']: heads[e['path']]=e
    if first: first=False;say(len(heads),'paths known, reading live from here')
    if time.time()-lined>60: lined=time.time();say('count',c,'| ground',k[0],'files',n,'to write',q.get('checkout'),'turn',round((a.get('turnMs') or 0)/1000),a.get('stage'))
    if todo and time.time()-batched>45:
        batched=time.time();B,todo=todo[:400],todo[400:];V=[(b,verdict(*b) if b[0]['operation']=='put' else '| DELETE of a file others had') for b in B];bad=[b for b,v in V if not v.startswith('| FURTHER')]
        for (e,h),v in V: say('CASE',f(int(e['hlc'][:13])),e['operation'],(e.get('sha256') or '-')[:10],'over',(h.get('sha256') or '-')[:10],h['hlc'].split('-',2)[2],e['path'],v)
        if bad: say('EVENT way back prepared:',back(bad),len(bad),'of',len(B),'cases; still to compare',len(todo))
    time.sleep(5)
