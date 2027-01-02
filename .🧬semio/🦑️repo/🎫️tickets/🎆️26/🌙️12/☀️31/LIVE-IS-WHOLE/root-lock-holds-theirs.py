"""⚖️ Says whether the staged root lock may take the place of g1-m21's own: keeps a copy of theirs, then compares by meaning. Every package of theirs (name, version, source, check sum) and every dependency line of it must stand in ours; theirs must be the text first read; live's lock must still be the base. Ends with 0 and YES only if all hold. Usage, from the checkout root: python3 -I root-lock-holds-theirs.py"""
import hashlib,json,os,re,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac
S=os.path.expanduser('~/.local/share/semio/');ST=S+'root-lock-for-decode-turn-stage/';MAC='g1-m21';FIRST='d8e94c33';P='Cargo.lock';bad=[]
def packages(t):
    o={}
    for x in t.split('[[package]]')[1:]:
        g=lambda k:(re.search(rf'^{k} = "(.*)"$',x,re.M) or [None,None])[1];d=re.search(r'^dependencies = \[\n(.*?)^\]',x,re.M|re.S);key=(g('name'),g('version'),g('source'),g('checksum'));assert key not in o;o[key]={l.strip(' ",') for l in d[1].split('\n') if l.strip()} if d else set()
    return o
r=ask_mac.read(MAC,[P])[P];b=r['data'];h=hashlib.sha256(b).hexdigest();assert h==r['sha256'];written=time.strftime('%d. %T',time.localtime(r['mtimeMs']/1000))
if not h.startswith(FIRST):bad.append('their lock has changed since it was first read: '+h[:8]+' '+written)
d=S+'own-texts-secured/'+MAC+'/';os.makedirs(d,exist_ok=True)
if not os.path.exists(d+h):open(d+h,'wb').write(b);open(d+h+'.path','w').write(P+'\n')
assert hashlib.sha256(open(d+h,'rb').read()).hexdigest()==h;print('secured',MAC,'written',written,h)
ours=open(ST+'tree/'+P,'rb').read();a,o=packages(b.decode()),packages(ours.decode());head=lambda t:t.split('[[package]]')[0]
if head(b.decode())!=head(ours.decode()):bad.append('the head of the file differs')
tail=lambda t:t[t.rfind('\n['):] if not t[t.rfind('\n['):].startswith('\n[[package]]') else ''
if tail(b.decode())!=tail(ours.decode()):bad.append('the end of the file differs')
bad+=['package of theirs not in ours: '+str(k) for k in a if k not in o]+[f'dependency of theirs not in ours: {k[0]} {k[1]}: {sorted(a[k]-o[k])}' for k in a if k in o and a[k]-o[k]]
print(len(a),'packages of theirs,',sum(map(len,a.values())),'dependency lines;',len(o),'packages in ours; only in ours:',[k[:2] for k in o if k not in a],{k[0]:sorted(o[k]-a[k]) for k in o if k in a and o[k]-a[k]})
base=json.load(open(ST+'stage.json'))['bases'][P];base=base if isinstance(base,str) else base['sha256']
if hashlib.sha256(open(P,'rb').read()).hexdigest()!=base:bad.append("live's lock has moved since ours was made")
print(time.strftime('%T'),'NO: '+'; '.join(bad) if bad else 'YES, ours holds all of theirs');sys.exit(bool(bad))
