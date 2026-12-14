import json,subprocess,re,urllib.parse,os,collections,sys
ROOT="/Users/ueli/Documents/semio"
c=json.load(open('rev-cands.json'))
def blob(h): return b"" if h is None else subprocess.run(["git","cat-file","blob",h],cwd=ROOT,capture_output=True).stdout
tok=lambda s:set(m.decode() for m in re.findall(rb'[A-Za-z_][A-Za-z0-9_]{7,}',s))
cands=[];allt=set()
for x in c:
    p=urllib.parse.unquote(x['path']);a=blob(x['A']);b=blob(x['B'])
    if x['B'] is None or not p or p==',': continue
    ta,tb=tok(a),tok(b)
    x=dict(x,p=p,la=len(a),lb=len(b),onlyA=sorted(ta-tb),onlyB=sorted(tb-ta))
    cands.append(x);allt|=set(x['onlyA'])|set(x['onlyB'])
open('tokens.txt','w').write("\n".join(sorted(allt)))
print(len(cands),len(allt),file=sys.stderr)
cmd=["rg","-o","-w","--with-filename","--no-heading","--no-line-number","-uu","-I","-F","-f","tokens.txt",
 "-g","!node_modules","-g","!dist","-g","!bazel-out","-g","!**/🎫️tickets/**","-g","!.git","-g","!.cache","-g","!target","-g","!**/target/**","-g","!*.lock","-g","!*.jsonl","-g","!*.log",ROOT]
hits=collections.defaultdict(set)
pr=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
for line in pr.stdout:
    line=line.decode(errors='replace').rstrip("\n")
    f,_,t=line.rpartition(":")
    s=hits[t]
    if len(s)<6: s.add(f[len(ROOT)+1:])
for x in cands:
    selfp=x['p']
    ob=[t for t in x['onlyB'] if hits.get(t) and (hits[t]-{selfp})]
    oa=[t for t in x['onlyA'] if hits.get(t) and (hits[t]-{selfp})]
    x['B_ref_elsewhere']=ob[:15];x['nB_ref']=len(ob);x['A_ref_elsewhere']=oa[:15];x['nA_ref']=len(oa)
json.dump(cands,open('rev-xref.json','w'),ensure_ascii=False,indent=1)
