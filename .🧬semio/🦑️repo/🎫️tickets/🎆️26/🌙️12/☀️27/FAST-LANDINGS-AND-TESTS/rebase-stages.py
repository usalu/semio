"""🪜️ Moves stages of this ticket onto a new lower stage: every base that differs below is merged three-way (git), the condensed operation catalogues are generated from the merged catalogue; a conflict stops before anything is written. Usage: python3 -I rebase-stages.py <new lower stage[,below it]...> <stage>..."""
import hashlib,json,os,shutil,subprocess,sys,tempfile
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/');low=sys.argv[1].split(',')
O='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/';CAT=O+'🔣️catalog.json';GEN={O+'🗜️runtime/🔣️.json':'full',O+'📖️help/🗜️runtime/🔣️.json':'help'}
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None
sha=lambda b:None if b is None else hashlib.sha256(b).hexdigest()
def now(p):
    for s in low:
        b=rd(S+s+'/tree/'+p)
        if b is not None: return b
    return rd(R+p)
def gen(kind,text):
    js='''const r=process.argv[1],k=process.argv[2],t=await Bun.stdin.text();const a=await import(r+"🗜️runtime/🟦️.ts"),h=await import(r+"📖️help/🗜️runtime/🟦️.ts");process.stdout.write(k==="full"?a.catalogueRuntimeFromTextV1(t):JSON.stringify(h.helpRuntimeSubsetV1(JSON.parse(t)))+"\\n");'''
    return subprocess.run([os.path.expanduser('~/.bun/bin/bun'),'-e',js,R+O,kind],input=text,capture_output=True,check=True).stdout
for p,k in GEN.items(): print('lower stage consistent',k,gen(k,now(CAT))==now(p))
for s in sys.argv[2:]:
    f=S+s+'/stage.json';d=json.load(open(f));new={}
    for p,h in d['bases'].items():
        b=now(p)
        if sha(b)==h: continue
        with tempfile.TemporaryDirectory() as t:
            for k,v in (('o',b),('b',rd(S+s+'/base/'+h)),('t',rd(S+s+'/tree/'+p))): open(t+'/'+k,'wb').write(v)
            m=subprocess.run(['git','merge-file','-p',t+'/o',t+'/b',t+'/t'],capture_output=True)
        if m.returncode and p not in GEN: sys.exit(f'{s}: conflict in {p}')
        new[p]=(b,m.stdout)
    for p in GEN:
        if p in d['bases'] and (CAT in new or p in new): new[p]=(now(p),gen(GEN[p],new[CAT][1] if CAT in new else rd(S+s+'/tree/'+CAT) or now(CAT)))
    for p,(b,t) in new.items():
        if p.endswith('.json'): json.loads(t)
        open(S+s+'/base/'+sha(b),'wb').write(b);open(S+s+'/tree/'+p,'wb').write(t);d['bases'][p]=sha(b)
    d['after']=[low[0]];json.dump(d,open(f,'w'),ensure_ascii=False,indent=2);print(s,'rebased',[p.split('⚙️')[-1] for p in new])
