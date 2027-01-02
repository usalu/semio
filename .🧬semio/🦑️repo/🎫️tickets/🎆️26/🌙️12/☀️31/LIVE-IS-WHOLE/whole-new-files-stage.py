"""🧺️ Lays one person's new files that live names and does not have as a stage, unchanged: starts from the absent modules below the folders (or from the paths given), fetches each from that Mac, and follows `#[path]`, `include!`, `include_str!`, `include_bytes!` and the relative imports of TypeScript in every fetched text until nothing it needs is absent. Refuses a path with a control character, one outside the folders' checkout, one that stands on live, and a path with another text on another running Mac. With --without-doubled it leaves out every file of which another running Mac has another text, and every one younger than ten minutes. With --product-code three still minutes are enough instead of ten (coordinating session, 1 January, about 17:00: a missing product file that live names and nobody else has any text of), with --still=<minutes> so many. Sets fast-landings' hold before it lays anything and never lifts one. Secures every text. Names files their author touched in the last ten minutes. Says last whether every named file is there with live and stage together. Usage, from the checkout root: python3 -I whole-new-files-stage.py <stage> <g1-mNN> <title> <folder or file>..."""
import hashlib,importlib.util,json,os,re,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location('m',T+'/mods-without-file.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
STILL=3 if '--product-code' in sys.argv and not sys.argv.remove('--product-code') else 10
for a in [a for a in sys.argv if a.startswith('--still=')]:STILL=int(a[8:]);sys.argv.remove(a)
alone='--without-doubled' in sys.argv and not sys.argv.remove('--without-doubled');name,mac,title=sys.argv[1:4];J=re.compile(r"""(?:\bfrom\s*|\bimport\s*\(?\s*|\brequire\(\s*|\bnew URL\(\s*)["'](\.\.?/[^"'\n]+\.(?:ts|tsx|mjs|js|json|css))["']""")
def need(p,c):
    t=c.decode(errors='replace')
    return m.asks(p,t) if p.endswith('.rs') else {os.path.normpath(os.path.join(os.path.dirname(p),x)) for x in J.findall(t)} if p.endswith(('.ts','.tsx','.mjs','.js')) else set()
S=os.path.expanduser('~/.local/share/semio/');O=S+'own-texts-secured/'
sys.path.insert(0,T);import ask_mac
AGE={}
SKIP=[l.split('\t')[0] for l in open(ask_mac.ALONE,encoding='utf8')] if '--opens' in sys.argv and not sys.argv.remove('--opens') else []
GONE=set(open(T+'/deleted-on-30-december.txt',encoding='utf8').read().splitlines());assert len(GONE)==238
def read(at,paths):
    got={p:r for p,r in ask_mac.read(at,paths).items() if r};AGE.update({p:(time.time()-r['mtimeMs']/1000)/60 for p,r in got.items()});return {p:(r['sha256'],r['data']) for p,r in got.items()}
todo=set()
for a in sys.argv[4:]:todo|={q for q,_ in m.absent(a)} if os.path.isdir(a) else {a}
got={};nobody=[]
while todo:
    ask=sorted(todo);todo=set()
    for p in ask:
        if any(ord(c)<32 for c in p) or p.startswith(('/','..')) or os.path.normpath(p)!=p:sys.exit('REFUSED, not a clean path: '+repr(p))
        if os.path.lexists(p):sys.exit('REFUSED, stands on live: '+p)
        if p in GONE:sys.exit('REFUSED, deleted in git on 30 December (3647b391ae9), must not come back by us: '+p)
    have=read(mac,ask);nobody+=[p for p in ask if p not in have]
    for p,(h,c) in have.items():
        assert hashlib.sha256(c).hexdigest()==h;got[p]=(h,c);d=O+mac+'/';os.makedirs(d,exist_ok=True)
        if not os.path.exists(d+h):open(d+h,'wb').write(c);open(d+h+'.path','w').write(p+'\n')
        for q in need(p,c):
            if not os.path.lexists(q) and q not in got and q not in nobody:todo.add(q)
ages={p:AGE[p] for p in got};other=[]
for o in ('m01','m07','m10','m14','m15','m16','m18','m21'):
    if 'g1-'+o in SKIP:print('NOT ASKED, left alone, so fast-landings must ask it in the last look:','g1-'+o);continue
    if 'g1-'+o!=mac:
        other+=[(f'g1-{o}',h[:8],p) for p,(h,_) in read('g1-'+o,sorted(got)).items() if h!=got[p][0]]
if alone:
    drop={p for _,_,p in other}|{p for p in got if ages[p]<STILL};print('LEFT OUT, another text somewhere or younger than ten minutes:',[p[-80:] for p in sorted(drop)] or 'none')
    for p in drop:del got[p]
    other=[];ages={p:ages[p] for p in got}
    if not got:sys.exit('NOTHING LEFT to lay')
H='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/held.py'
h=subprocess.run(['python3','-I',H,'--hold',name,'laid by live-is-whole, waits for its GO and the last look of fast-landings'],capture_output=True,text=True)
if h.returncode:sys.exit('NOT LAID, the hold could not be set: '+(h.stderr or h.stdout)[-300:])
D=S+name+'-stage/';shutil.rmtree(D,ignore_errors=True)
for p,(h,c) in got.items():os.makedirs(os.path.dirname(D+'tree/'+p),exist_ok=True);open(D+'tree/'+p,'wb').write(c)
json.dump({'version':1,'id':name,'lane':'agent','laidBy':'live-is-whole, '+time.strftime('%d %B %Y, %H:%M'),'title':title,'after':[],'deletes':[],'bases':{p:None for p in sorted(got)}},open(D+'stage.json','w'),ensure_ascii=False,indent=1)
still=[]
for a in sys.argv[4:]:still+=[q for q,_ in m.absent(a) if q not in got] if os.path.isdir(a) else ([] if a in got else [a])
for p,(h,c) in got.items():still+=[q for q in need(p,c) if q not in got and not os.path.lexists(q)]
print('EVERY FILE THAT IS NAMED IS THERE, live and stage together' if not still else 'STILL ABSENT with this stage: '+str(sorted(set(still))))
print('YOUNGER THAN '+{3:'THREE',10:'TEN'}.get(STILL,str(STILL))+' MINUTES:',[p[-70:] for p in got if ages[p]<STILL] or 'none','| youngest',round(min(ages.values())),'min')
print(name,len(got),'files |',len(nobody),'not with',mac,nobody,'| other texts:',other)
for p in sorted(got):print('  ',got[p][0][:8],p[-92:])
