"""♻️ Restore the contract-wave blob of test files whose journal head is a stale revert (backup first, byte-exact)."""
import json,os,shutil,hashlib,collections,sys,subprocess
T=os.path.dirname(os.path.abspath(__file__))+'/../'
R='/Users/ueli/Documents/semio/';S='🎓️teaching/🏛️architecture/🧍️staffage/'
G=T+'🗑️generated/sonnet-test-lineage/';B=G+'backup/'
names=json.load(open(os.path.dirname(os.path.abspath(__file__))+'/restore2-list.json'))
ev=collections.defaultdict(list)
for l in open(G+'events.jsonl','rb'):
    try:e=json.loads(l)
    except Exception: continue
    if e['operation']=='put': ev[e['path']].append(e)
def blob(s): return open('/Volumes/semio-store/v1/blobs/%s/%s'%(s[:2],s),'rb').read()
def sc(t): t=t.decode('utf8','replace');return (t.lstrip().startswith('@capability'))+('defineTestAdapter' in t)+('@id-' in t)+('def adapter()' in t)
def hl(e): a=e['hlc'].split('-',2);return (int(a[0]),int(a[1]))
man=json.load(open(B+'manifest2.json')) if os.path.exists(B+'manifest2.json') else []
if '--paths' in sys.argv: print(json.dumps([S+n for n in names],ensure_ascii=False));sys.exit()
for n in names:
    p=S+n;es=ev[p];best=max(sc(blob(e['sha256'])) for e in es)
    e=max([e for e in es if sc(blob(e['sha256']))==best],key=hl);d=blob(e['sha256'])
    cur=open(R+p,'rb').read()
    if hashlib.sha256(d).hexdigest()!=e['sha256']: print('BAD',p);continue
    if cur==d: print('same',n);continue
    if sc(cur)>=best: print('skip (local not worse)',n);continue
    bk=B+hashlib.sha256(cur).hexdigest()[:12]+'-'+os.path.basename(p);shutil.copy2(R+p,bk)
    mode=os.stat(R+p).st_mode;open(R+p,'wb').write(d);os.chmod(R+p,mode)
    man.append(dict(path=p,was=hashlib.sha256(cur).hexdigest(),now=e['sha256'],backup=os.path.basename(bk),by=e['hlc'].split('-',2)[2]))
    print('restored',n)
json.dump(man,open(B+'manifest2.json','w'),ensure_ascii=False,indent=1)
