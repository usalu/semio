"""🧪️ Joins stages in landing order into one stage for checks only, never to land, on top of live as it is now; a base that moved is merged three-way, a layer live already holds adds nothing. Usage: python3 -I union-check.py <check name> <stage>..."""
import hashlib,json,os,subprocess,sys,tempfile
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';name=sys.argv[1];assert name.startswith('check-');O=S+name+'/';assert not os.path.exists(O),O
rd=lambda p:open(p,'rb').read() if os.path.isfile(p) else None;sha=lambda b:None if b is None else hashlib.sha256(b).hexdigest();live={};tree={}
Q='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/';CAT=Q+'🔣️catalog.json';GEN={Q+'🗜️runtime/🔣️.json':'full',Q+'📖️help/🗜️runtime/🔣️.json':'help'}
def gen(kind,text):
    js='''const r=process.argv[1],k=process.argv[2],t=await Bun.stdin.text();const a=await import(r+"🗜️runtime/🟦️.ts"),h=await import(r+"📖️help/🗜️runtime/🟦️.ts");process.stdout.write(k==="full"?a.catalogueRuntimeFromTextV1(t):JSON.stringify(h.helpRuntimeSubsetV1(JSON.parse(t)))+"\\n");'''
    return subprocess.run([os.path.expanduser('~/.bun/bin/bun'),'-e',js,R+Q,kind],input=text,capture_output=True,check=True).stdout
for n in sys.argv[2:]:
    d=json.load(open(S+n+'/stage.json'));same=0
    for p in {**d['bases'],**{x:None for x in d.get('deletes',[]) if x not in d['bases']}}:
        live.setdefault(p,rd(R+p));cur=tree.get(p,live[p]);h=d['bases'].get(p);new=None if p in d.get('deletes',[]) else rd(S+n+'/tree/'+p)
        if cur==new: same+=1;continue
        if p in GEN: continue
        if sha(cur)!=h and p not in d.get('deletes',[]):
            assert cur is not None and h,('no original',n,p)
            with tempfile.TemporaryDirectory() as t:
                for k,v in (('o',cur),('b',rd(S+n+'/base/'+h)),('t',new)): open(t+'/'+k,'wb').write(v)
                m=subprocess.run(['git','merge-file','-p',t+'/o',t+'/b',t+'/t'],capture_output=True)
            assert m.returncode==0,('conflict',n,p);new=m.stdout;print('merged',n,p[-70:])
        tree[p]=new
    print(n,'files',len(d['bases']),'already there',same)
for p,k in GEN.items():
    if CAT in tree: live[p]=rd(R+p);tree[p]=gen(k,tree[CAT])
tree={p:t for p,t in tree.items() if t!=live[p]};os.makedirs(O+'base');os.makedirs(O+'tree')
for p,t in tree.items():
    if live[p] is not None: open(O+'base/'+sha(live[p]),'wb').write(live[p])
    if t is not None: os.makedirs(os.path.dirname(O+'tree/'+p),exist_ok=True);open(O+'tree/'+p,'wb').write(t)
json.dump({"version":1,"id":name,"lane":"agent","title":("Check only, never land: "+' + '.join(n.replace('-stage','') for n in sys.argv[2:]))[:200],"after":[],"bases":{p:sha(live[p]) for p in sorted(tree)},"deletes":sorted(p for p,t in tree.items() if t is None)},open(O+'stage.json','w'),ensure_ascii=False,indent=2);print('files',len(tree),'deletes',sum(t is None for t in tree.values()))
