"""🚨️ The answer to the end of m08's reset, allowed by the main session on 29 December, 13:46, for stages `m08-held-back-*` only: when m08 puts a text of our held list (`bring-m08/c.json`, `x.json`) over somebody's newer part, exactly the text that stood live right before that put goes back (live is saved from the start and looked at every few seconds, never the journal's newest entry: for 649 of these files live had an older one), with m08's put as the base, through apply-stage.py (`--unsent-read`, dry run first, then `--write`) and published.py.
Never: joined texts (their paths are named for a package), clean edits and new files, a file live has moved on from. Guarded files (contract, Rust or Cargo of repo, protected), also when they are clean edits, go back at once in stages of only two names, `m08-held-guarded-stage` and `m08-clean-but-guarded-stage`, with the words the main session gave at 13:57, only those m08 has really sent. At most 300 files a stage, 2,400 in all. A path on none of our lists is left alone and named; above 50 of them it stops with EVENT, also when a guard stops or at the limit. Whether such a path went over another machine's version is said by watch-light.py (CASE).
Usage: m08-answer.py [since ms] [--root <store> --live <folder> --out <folder> --tool <stand-in>]
The file `NORM-OUT` beside this script takes norm out of the net at the moment norm lands, else the net would undo that landing."""
import collections,glob,hashlib,json,os,re,shutil,subprocess,sys,time
a=sys.argv[1:];opt=lambda k,d:a[a.index(k)+1] if k in a else d
V=opt('--root','/Users/Shared/semio-store/v1/');W=opt('--live','/Users/ueli/Documents/semio/');H=os.path.expanduser('~/.local/share/semio/');Z=opt('--out',H);stub=opt('--tool',None);U=H+'unsealed-2026-12-29/';T0='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/';D=T0+'☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/'
since=int(a[0]) if a and a[0].isdigit() else int(time.time()*1000);say=lambda *x:print(time.strftime('%H:%M:%S'),*x,flush=True)
contract=set(open(T0+'☀️27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/contract-files.txt').read().split('\n'));plain=lambda s:s.replace('\ufe0f','')
def guarded(p):
    if p in contract: return 'contract file'
    if p.endswith(('.rs','Cargo.toml','Cargo.lock')) and '🦑️repo/' in p and '🎫️tickets/' not in p: return 'Rust or Cargo file of repo'
    if any(plain(x) in plain(p) for x in('🧩️change-group/','🧩️not-live','🩹️pending-restores','✋️holds/','🥾️entry/','🧷️sidecars/')): return 'protected'
L={};good={}
GN={};WORD="back to live's own text of 13:55 after m08's reset, main session 13:57"
for k in 'xcab':
    for e in json.load(open(U+f'bring-m08/{k}.json')):
        if guarded(e['path']) and e['live']: L[e['path']]=e;GN[e['path']]='m08-held-guarded-stage' if k in 'xc' else 'm08-clean-but-guarded-stage'
        elif k in 'ab': good[e['path']]=e['sha256']
        elif e['live']: L[e['path']]=e
        else: good[e['path']]=e['sha256']
C=Z+'m08-answer-live/';os.makedirs(C,exist_ok=True);blob=lambda s:C+s;P={};O={};ST={}
def look():
    for p,e in L.items():
        try:q=os.stat(W+p);k=(q.st_mtime_ns,q.st_size,q.st_ino)
        except OSError:k=None
        if ST.get(p,0)==k: continue
        ST[p]=k
        if k is None: continue
        b=open(W+p,'rb').read();s=hashlib.sha256(b).hexdigest()
        if s==e['sha256'] or s in sent.get(p,()): continue
        O[p]=s
        if not os.path.exists(C+s): open(C+s+'.part','wb').write(b);os.replace(C+s+'.part',C+s)
sent={};mine=[];n=collections.Counter();sha=lambda f:hashlib.sha256(open(f,'rb').read()).hexdigest() if os.path.isfile(f) else None
def follow():
    for g in glob.glob(V+'origins/*/segments/*.jsonl'):
        if '/._' in g: continue
        try:z=os.path.getsize(g)
        except OSError: continue
        if z<=P.get(g,0): continue
        o=g.split('/')[-3]
        with open(g,'rb') as f: f.seek(P.get(g,0));b=f.read();q=b.rfind(b'\n')+1
        P[g]=P.get(g,0)+q
        for l in b[:q].decode(errors='replace').split('\n'):
            i=l.find('"path":"')
            if i<0: continue
            p=l[i+8:l.find('"',i+8)]
            if o=='g1-m08':
                m=re.search(r'"hlc":"(\d{13})',l)
                if m and int(m[1])>=since: r=json.loads(l);s=r.get('sha256') if r['operation']=='put' else None;mine.append((r['hlc'],r['path'],s));sent.setdefault(r['path'],set()).add(s)
def tool(name,*x):
    if stub: r=subprocess.run(['python3','-I',stub,name,*x],capture_output=True,text=True)
    else: r=subprocess.run(['python3','-I',D+x[0],name,*x[1:]],capture_output=True,text=True,cwd=W,env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LAND_REMOTE':'never'})
    return r.returncode,(r.stdout+r.stderr).strip().split('\n')
follow();look();say('ready:',len(L),'held files,',len(O),'with live\'s own text saved;',len(good),'good ones; puts of m08 since',time.strftime('%H:%M:%S',time.localtime(since/1000)))
OUT=os.path.dirname(os.path.abspath(__file__))+'/NORM-OUT';was=os.path.exists(OUT);wait={};done=0;batch=0;named={};strange=[];joinable=[];told=0
while True:
    todo,mine[:]=sorted(mine),[]
    free=os.path.exists(OUT)
    if free!=was: was=free;say('NORM OUT: nothing of norm goes back any more' if free else 'norm is in the net again')
    extra=set(open(OUT).read().split('\n')) if free else set()
    for h,p,s in todo:
        if free and ('📕️norm' in p and '🌱️birth' not in p or p in extra): n['norm, out of the net']+=1;continue
        if not told: told=1;say('m08 SENDS, first:',p[-110:])
        if p in L and s:
            old=O.get(p)
            if old is None: named[p]='live had m08\'s text already at the start';n['live had it already']+=1
            elif old==s: n['same as live']+=1
            else:
                if p in wait: old=wait[p][0]
                wait[p]=(old,s,time.time());n['newer text than our copy' if s!=L[p]['sha256'] else 'held text']+=1
        elif p in good and good[p]==s: n['good, as listed']+=1
        else: strange.append((p,s));n['on none of our lists']+=1;say('NOT LISTED, left alone:',p[-130:],(s or 'delete')[:10])
    if len(strange)>50: say('EVENT m08 sends more than 50 paths on none of our lists:',len(strange),[x[0][-90:] for x in strange[:5]],'| all so far',dict(n),'| waiting to go back',len(wait),'| start again with',since if not done else int(time.time()*1000));json.dump([strange,list(wait)],open(U+'m08-answer-stopped.json','w'),ensure_ascii=False);sys.exit(2)
    if free: [wait.pop(p) for p in list(wait) if '📕️norm' in p and '🌱️birth' not in p or p in extra]
    ready=[]
    for p,(old,s,t) in list(wait.items()):
        l=sha(W+p)
        if l==s: ready.append(p)
        elif l!=old: named[p]='live has other text';del wait[p]
        elif time.time()-t>300: named[p]='live never took the old text';del wait[p]
    G=sorted({GN[p] for p in ready if p in GN})
    if ready and (G or len(ready)>=300 or not todo):
        K=[p for p in ready if GN.get(p)==G[0]] if G else ready[:300];batch+=1;name=G[0] if G else f"m08-held-back-{time.strftime('%H%M%S')}-{batch}-stage";d=Z+name;B={}
        if G: shutil.rmtree(d,ignore_errors=True)
        for p in K:
            f=blob(wait[p][0])
            if not os.path.isfile(f): named[p]='version before not in the store';del wait[p];continue
            t=d+'/tree/'+p;os.makedirs(os.path.dirname(t),exist_ok=True);open(t,'wb').write(open(f,'rb').read());B[p]=wait[p][1]
            if L[p]['reason'].startswith('merges cleanly'): joinable.append(p)
        if B:
            json.dump({"version":1,"id":name,"lane":"agent","title":"Newer parts back, over old texts of g1-m08","bases":B,"deletes":[]},open(d+'/stage.json','w'),ensure_ascii=False,indent=1);t=time.time()
            while not stub and time.time()-t<120 and subprocess.run(['pgrep','-f','scratchpad/window'],capture_output=True).stdout: time.sleep(3)
            w=['--unsent-read']+([f'--repo-rust={WORD}',f'--contract-read={WORD}',f'--protected={WORD}'] if G else []);c,o=tool(name,'apply-stage.py',*w)
            if c==0: c,o=tool(name,'apply-stage.py',*w,'--write')
            if c!=0:
                moved=[p for p in B if sha(W+p)!=B[p]]
                if moved and all('🧬' or 1 for _ in moved):
                    for p in moved: wait.pop(p,None) if sha(W+p)!=wait.get(p,(0,))[0] else None
                    say(name,'stopped, live had moved for',len(moved),'files; the others are tried again');continue
                if G:
                    for p in B: named[p]='the tool stopped its stage';wait.pop(p,None)
                    say('GUARDED STAGE STOPPED',name,len(B),'files, exit',c,[x[:200] for x in o[-6:]],'| the rest goes on');continue
                say('EVENT a guard stopped',name,'exit',c,[x[:200] for x in o[-6:]]);json.dump([[],list(wait)],open(U+'m08-answer-stopped.json','w'),ensure_ascii=False);sys.exit(3)
            done+=len(B);c2,o2=(0,['stand-in']) if stub else tool(name,'published.py');say('BACK',name,len(B),'files, in all',done,'|',o[-1][:120],'|',o2[-1][:140],'| still waiting',len(wait)-len(B),'|',dict(n))
            for p in B: wait.pop(p,None)
        json.dump({'joinable':joinable,'named':named},open(U+'m08-answer-left.json','w'),ensure_ascii=False)
        if done>=2400: say('EVENT limit of 2,400 reached');sys.exit(4)
    if '--once' in a and not todo and not wait: say('END',done,'back,',len(named),'only named',dict(collections.Counter(named.values())),'| joinable',len(joinable),dict(n));sys.exit()
    time.sleep(1 if stub else 3);follow();look()
