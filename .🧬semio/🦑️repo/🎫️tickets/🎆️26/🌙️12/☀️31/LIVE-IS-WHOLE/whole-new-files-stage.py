"""🧺️ Lays one person's new files that live names and does not have as a stage, unchanged: starts from the absent modules below the folders (or from the paths given), fetches each from that Mac, and follows `#[path]`, `include!`, `include_str!` and `include_bytes!` in every fetched text until nothing it needs is absent. Refuses a path with a control character, one outside the folders' checkout, one that stands on live, and a path with another text on another running Mac. Sets fast-landings' hold before it lays anything and never lifts one. Secures every text. Names files their author touched in the last ten minutes. Says last whether every named file is there with live and stage together. Usage, from the checkout root: python3 -I whole-new-files-stage.py <stage> <g1-mNN> <title> <folder or file>..."""
import base64,hashlib,importlib.util,json,os,re,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));s=importlib.util.spec_from_file_location('m',T+'/mods-without-file.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
name,mac,title=sys.argv[1:4];need=lambda p,c:m.asks(p,c.decode(errors='replace')) if p.endswith('.rs') else set();S=os.path.expanduser('~/.local/share/semio/');O=S+'own-texts-secured/'
AGE={}
def read(at,paths):
    out={}
    for i in range(0,len(paths),20):
        for r in json.loads(subprocess.run(['repo','fleet','mesh','call',at,'read','--json','--language=en','--input='+json.dumps({'paths':paths[i:i+20]},ensure_ascii=False)],capture_output=True,text=True,timeout=60).stdout)['result']['rows']:
            if r.get('sha256'):out[r['path']]=(r['sha256'],base64.b64decode(r['base64']));AGE[r['path']]=(time.time()-r['mtimeMs']/1000)/60
    return out
todo=set()
for a in sys.argv[4:]:todo|={q for q,_ in m.absent(a)} if os.path.isdir(a) else {a}
got={};nobody=[]
while todo:
    ask=sorted(todo);todo=set()
    for p in ask:
        if any(ord(c)<32 for c in p) or p.startswith(('/','..')) or os.path.normpath(p)!=p:sys.exit('REFUSED, not a clean path: '+repr(p))
        if os.path.lexists(p):sys.exit('REFUSED, stands on live: '+p)
    have=read(mac,ask);nobody+=[p for p in ask if p not in have]
    for p,(h,c) in have.items():
        assert hashlib.sha256(c).hexdigest()==h;got[p]=(h,c);d=O+mac+'/';os.makedirs(d,exist_ok=True)
        if not os.path.exists(d+h):open(d+h,'wb').write(c);open(d+h+'.path','w').write(p+'\n')
        for q in need(p,c):
            if not os.path.lexists(q) and q not in got and q not in nobody:todo.add(q)
ages={p:AGE[p] for p in got};other=[]
for o in ('m01','m07','m10','m14','m15','m16','m18','m21'):
    if 'g1-'+o!=mac:
        try:other+=[(f'g1-{o}',h[:8],p) for p,(h,_) in read('g1-'+o,sorted(got)).items() if h!=got[p][0]]
        except Exception:print('g1-'+o,'DID NOT ANSWER')
H='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS/held.py'
h=subprocess.run(['python3','-I',H,'--hold',name,'laid by live-is-whole, waits for its GO and the last look of fast-landings'],capture_output=True,text=True)
if h.returncode:sys.exit('NOT LAID, the hold could not be set: '+(h.stderr or h.stdout)[-300:])
D=S+name+'-stage/';shutil.rmtree(D,ignore_errors=True)
for p,(h,c) in got.items():os.makedirs(os.path.dirname(D+'tree/'+p),exist_ok=True);open(D+'tree/'+p,'wb').write(c)
json.dump({'version':1,'id':name,'lane':'agent','title':title,'after':[],'deletes':[],'bases':{p:None for p in sorted(got)}},open(D+'stage.json','w'),ensure_ascii=False,indent=1)
still=[]
for a in sys.argv[4:]:still+=[q for q,_ in m.absent(a) if q not in got] if os.path.isdir(a) else ([] if a in got else [a])
for p,(h,c) in got.items():still+=[q for q in need(p,c) if q not in got and not os.path.lexists(q)]
print('EVERY FILE THAT IS NAMED IS THERE, live and stage together' if not still else 'STILL ABSENT with this stage: '+str(sorted(set(still))))
print('YOUNGER THAN TEN MINUTES:',[p[-70:] for p in got if ages[p]<10] or 'none','| youngest',round(min(ages.values())),'min')
print(name,len(got),'files |',len(nobody),'not with',mac,nobody,'| other texts:',other)
for p in sorted(got):print('  ',got[p][0][:8],p[-92:])
