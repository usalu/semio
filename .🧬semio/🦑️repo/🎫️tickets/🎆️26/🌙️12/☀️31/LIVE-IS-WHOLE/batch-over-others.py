"""🌊️ For everything one Mac sent in the last minutes: which sendings took the place of somebody else's text, which lines of theirs are gone from live, and which exported names went although files around still ask for them. Reads the store and live only. Usage, from the checkout root: nice python3 -I batch-over-others.py <g1-mNN> <minutes> [lines to show]"""
import glob,hashlib,json,os,re,subprocess,sys,time
mac,mi=sys.argv[1],float(sys.argv[2]);show=int(sys.argv[3]) if len(sys.argv)>3 else 0;t0=(time.time()-mi*60)*1000;S='/Users/Shared/semio-store/v1/';new={};prev={};H=re.compile(r'"hlc":"(\d{13})-\d+-([\w-]+)"')
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        m=H.search(l)
        if not m:continue
        o=json.loads(l);p=o.get('path');h=int(m[1])
        if not p or '🎫️tickets' in p:continue
        if m[2]==mac and h>=t0:
            if h>new.get(p,(0,))[0]:new[p]=(h,o.get('sha256'),o.get('base'))
        elif h>prev.get(p,(0,))[0]:prev[p]=(h,o.get('sha256'),m[2])
def g(s):
    q=S+'blobs/'+s[:2]+'/'+s
    return open(q,encoding='utf8',errors='replace').read() if os.path.isfile(q) else None
X=lambda s:set(re.findall(r'(?:pub(?:\([^)]*\))?\s+(?:async |unsafe |const )*(?:fn|struct|enum|trait|const|type|mod)|export (?:async )?(?:function\*?|const|type|interface|class))\s+(\w{3,})',s))
over=[(p,v,prev[p]) for p,v in new.items() if p in prev and prev[p][2]!=mac and prev[p][1] and prev[p][1]!=v[1]];print(len(new),'paths sent;',len(over),'over a text of somebody else')
for p,v,(h,s,o) in sorted(over):
    if not os.path.isfile(p):print('\n##',p[-95:],'absent on live');continue
    a,L=g(s),open(p,encoding='utf8',errors='replace').read();now=hashlib.sha256(L.encode()).hexdigest()
    if a is None:print('\n##',p[-95:],'no copy of the former text');continue
    have={x.strip() for x in L.split('\n')};lost=[x for x in(y.strip() for y in a.split('\n')) if len(x)>3 and x not in have];gone=X(a)-X(L);d=p
    for _ in range(5):d=os.path.dirname(d) or d
    print('\n##',p[-100:]);print('  ',o,time.strftime('%d. %T',time.localtime(h/1000)),s[:8],'->',time.strftime('%T',time.localtime(v[0]/1000)),v[1][:8],'| live','has the new' if now==v[1] else 'KEEPS THE FORMER' if now==s else 'has a third, '+now[:8],'| lines gone',len(lost),'| names gone',sorted(gone)[:9])
    if gone and d.count('/')>1:
        r=subprocess.run(['nice','-n','19','grep','-rnwE','|'.join(sorted(gone)),'--include=*.rs','--include=*.ts','--include=*.tsx',d],capture_output=True,text=True,timeout=40).stdout.split('\n')[:-1]
        for x in [x for x in r if x.split(':')[0]!=p][:4]:print('   STILL ASKED',x[-190:])
    for x in lost[:show]:print('      -',x[:170])
