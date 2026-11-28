import glob,json,collections,time,sys,unicodedata,re
sys.path.insert(0,'/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H182/stage-1/tree/🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🧪️tests')
import importlib.util
spec=importlib.util.spec_from_file_location('oracle','/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H182/stage-1/tree/🧰️framework/🔨️modules/📁️filesystem/👁️watch-policy/🧪️tests/🐍️.py')
o=importlib.util.module_from_spec(spec);spec.loader.exec_module(o)
cut=time.time()*1000-24*3.6e6
ev=[]
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/[0-9]*.jsonl'):
    for l in open(f,encoding='utf8'):
        try:e=json.loads(l)
        except:continue
        t=int(e['hlc'][:13])
        if t>=cut:ev.append((t,e['path'],e.get('bytes') or 0,e['operation']))
ev.sort()
tot=len(ev);totb=sum(b for _,_,b,_ in ev)
cls=collections.Counter();clsb=collections.Counter()
for t,p,b,op in ev:
    c=o.classify(p) if not p.startswith('.git/') else 'git-objects'
    cls[c]+=1;clsb[c]+=b
print('events',tot,'bytes',totb)
for c,n in cls.most_common():print(f'{c:24s} {n:6d} {n/24:8.1f}/h {clsb[c]/24/1e6:9.2f} MB/h')
window=30000;limit=4;coal={'ticket-proof-overlay','ticket-input','ticket-tool-output'}
state={};kept=0;keptb=0;excl=0;exclb=0
for t,p,b,op in ev:
    c=o.classify(p)
    if c=='ticket-tool-output':excl+=1;exclb+=b;continue
    if c not in coal:kept+=1;keptb+=b;continue
    r=state.get(p)
    if r is None or (t-r['s']>=window and not r['h']):r={'s':t,'n':0,'h':False,'lastb':0};state[p]=r
    r['n']+=1;r['lastb']=b
    if r['n']<=limit:kept+=1;keptb+=b
    else:r['h']=True
held=sum(1 for r in state.values() if r['h'])
print('output excluded',excl,exclb/1e6,'MB')
print('after policy (excluded + coalesced, one flush per held window not counted)',kept,'events',keptb/1e6,'MB; coalesced windows', held)
print('events before',tot,'after',kept,'reduction %.1f%%'%(100*(1-kept/tot)))
print('bytes before %.0f MB after %.0f MB'%(totb/1e6,keptb/1e6))
