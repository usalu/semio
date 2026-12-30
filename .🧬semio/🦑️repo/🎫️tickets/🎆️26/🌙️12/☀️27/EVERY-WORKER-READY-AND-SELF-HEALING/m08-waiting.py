"""🧮 Which paths wait in a machine's apply queue: takes the content checksums of its attestation and looks them up in the journals of the last days; says kind, author, age, whether the text is still the head and whether the blob is in the store. Usage: m08-waiting.py <m08> [out.json]"""
import collections,glob,json,os,sys,time
S='/Users/Shared/semio-store/v1/';a=json.load(open(S+f'origins/g1-{sys.argv[1]}/attest.json'));B=set(a['queue']['blobs']);print(time.strftime('%T'),'waiting',a['queue']['incoming'],'blobs named',len(B),'missing',a['expected']-a['files']);F=collections.defaultdict(list);last={}
fs=sorted((f for f in glob.glob(S+'origins/*/segments/*.jsonl') if time.time()-os.path.getmtime(f)<20*86400),key=os.path.getmtime)
P=set()
for f in fs:
    for l in open(f,errors='replace'):
        i=l.find('"sha256":"')
        if i>0 and l[i+10:i+74] in B:
            e=json.loads(l);F[e['sha256']].append(e);P.add(e['path'])
for f in fs:
    for l in open(f,errors='replace'):
        i=l.find('"path":"')
        if i<0: continue
        try:e=json.loads(l)
        except ValueError: continue
        if e['path'] in P and e['hlc']>last.get(e['path'],('',))[0]: last[e['path']]=(e['hlc'],e.get('sha256'),e.get('operation'))
C=collections.Counter();out=[]
for s in B:
    if s not in F: C['not in these journals']+=1;continue
    e=F[s][-1];p=e['path'];k='git' if p.startswith('.git/') else 'ticket' if '🎫️tickets' in p else 'cache' if p.startswith('.cache') else '/'.join(p.split('/')[:5]);h=last[p][1]==s
    b=any(os.path.isfile(x) for x in(S+f'blobs/{s[:2]}/{s}',S+f'blobs/{s[:2]}/{s[2:]}'));C[(k,'head' if h else 'not head','blob there' if b else 'BLOB NOT FOUND')]+=1;out.append((e['hlc'],p,s,h,b,e['hlc'].split('-')[-1] if 1 else ''))
out.sort()
for k,n in C.most_common(30): print('  ',n,k)
for o in out[:6]+out[-6:]: print('  ',time.strftime('%d. %H:%M',time.localtime(int(o[0][:13])/1000)),o[1][-110:],o[3:5],o[0][20:])
if len(sys.argv)>2: json.dump(out,open(sys.argv[2],'w'),ensure_ascii=False)
