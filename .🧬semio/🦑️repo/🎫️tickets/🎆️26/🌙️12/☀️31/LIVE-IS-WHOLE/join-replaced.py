"""🪢️ For every file one Mac sent over a text of somebody else since a time: takes the former text, live's, and the version from the store most like both as their common ground, and joins them with git merge-file. Writes joined texts and a set for lay-set.py; lists what is only said otherwise, what joins, what clashes. Touches nothing else. Usage, from the checkout root: nice python3 -I join-replaced.py <out folder> <g1-mNN> <YYYY-MM-DDTHH:MM> [names to leave out …]"""
import collections,difflib,glob,hashlib,json,os,re,subprocess,sys,time
out,mac,since=sys.argv[1].rstrip('/')+'/',sys.argv[2],time.mktime(time.strptime(sys.argv[3],'%Y-%m-%dT%H:%M'))*1000;skip=sys.argv[4:];os.makedirs(out,exist_ok=True)
S='/Users/Shared/semio-store/v1/';H=re.compile(r'"hlc":"(\d{13})-\d+-([\w-]+)"');J=collections.defaultdict(list)
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        m=H.search(l)
        if m and '🎫️tickets' not in l:
            o=json.loads(l)
            if o.get('path') and o.get('sha256') and o.get('operation')=='put':J[o['path']].append((int(m[1]),m[2],o['sha256'],o.get('base')))
def g(s):
    q=S+'blobs/'+s[:2]+'/'+s
    return open(q,encoding='utf8',errors='replace').read() if os.path.isfile(q) else None
n=lambda t:re.sub(r'[\s;,]+','',t);R=lambda a,b:difflib.SequenceMatcher(None,a.split('\n'),b.split('\n'),False).ratio();sha=lambda b:hashlib.sha256(b).hexdigest();A={};C=collections.Counter()
for p,v in sorted(J.items()):
    v.sort();mine=[x for x in v if x[1]==mac and x[0]>=since]
    if not mine or not os.path.isfile(p) or any(s in p for s in skip):continue
    before=[x for x in v if x[0]<mine[0][0] and x[1]!=mac]
    if not before:continue
    F=before[-1];live=sha(open(p,'rb').read());tag=f"{F[1][3:]} {F[2][:8]} -> {mine[-1][2][:8]}";short=p[-96:]
    if F[2]==mine[-1][2]:continue
    if live!=mine[-1][2]:C['moved on']+=1;print('MOVED ON since, live',live[:8],'|',tag,'|',short);continue
    a,b=g(F[2]),open(p,encoding='utf8',errors='replace').read()
    if a is None:print('NO COPY',tag,short);continue
    if mine[0][3]==F[2]:C['built on it']+=1;continue
    if n(a)==n(b):C['same but spaces']+=1;continue
    old=[g(s) for s in dict.fromkeys(x[2] for x in v if x[0]<=F[0] and x[2] not in(F[2],mine[-1][2]))][-12:];old=[x for x in old if x is not None]
    if not old:C['no ground']+=1;print('NO COMMON GROUND',tag,'alike',round(R(a,b),2),'|',short);continue
    o=max(old,key=lambda x:R(x,a)+R(x,b));k=sha(p.encode())[:10]
    for e,t in(('live',b),('ground',o),('former',a)):open(out+k+'.'+e,'w',encoding='utf8').write(t)
    r=subprocess.run(['git','merge-file','-p','-L','live '+mac,'-L','ground','-L','former '+F[1],out+k+'.live',out+k+'.ground',out+k+'.former'],capture_output=True,text=True);x=r.stdout
    lost=[l for l in a.split('\n') if len(l.strip())>3 and l not in b.split('\n')]
    if r.returncode==0 and x==b:C['nothing missing']+=1;print('NOTHING MISSING',tag,'|',short)
    elif r.returncode==0:C['joins']+=1;open(out+k+'.joined','w',encoding='utf8').write(x);A[p]=out+k+'.joined';print('JOINS',k,tag,'ground alike',round(R(o,a),2),round(R(o,b),2),'| back',sum(l in x.split('\n') for l in lost),'of',len(lost),'|',short)
    else:C['clashes']+=1;open(out+k+'.clash','w',encoding='utf8').write(x);print('CLASHES',k,r.returncode,tag,'ground alike',round(R(o,a),2),round(R(o,b),2),'former/live',round(R(a,b),2),'|',short)
json.dump(A,open(out+'set.json','w'),ensure_ascii=False);print(dict(C))
