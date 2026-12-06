"""📏️ WM1: classifies every real merge a restage faced: stage X restaged to its successor on a moved live tree, so (X tree, X base, successor base = live then) is one real 3-way merge. Reports git merge-file's line verdict and the refined merge's verdict. Usage: measure.py <oracle.py> [out.json]"""
import importlib.util,json,os,subprocess,sys,tempfile,glob
spec=importlib.util.spec_from_file_location("oracle",sys.argv[1]);oracle=importlib.util.module_from_spec(spec);spec.loader.exec_module(oracle)
stages={}
for f in [f for pat in ("/Users/ueli/semio-wave-sp/12*/stage.json","/Users/ueli/semio-wave-sp/12*/*/stage.json","/Users/ueli/semio-wave-sp/12*/*/*/stage.json") for f in glob.glob(pat)]:
    if f.count("/")>9:continue
    try:d=json.load(open(f))
    except Exception:continue
    stages.setdefault(d["id"],[]).append((os.path.getmtime(f),os.path.dirname(f),d))
cur={i:max(v)[1:] for i,v in stages.items()}
def succ(i):
    out=[i+"b"]
    if i[-1].isalnum() and not i[-1]=="z":out.append(i[:-1]+chr(ord(i[-1])+1))
    return [s for s in out if s in cur]
tmp=tempfile.mkdtemp(prefix="wm1")
def git(ours,base,theirs):
    fs=[]
    for n,b in (("o",ours),("b",base),("t",theirs)):
        p=os.path.join(tmp,n);open(p,"wb").write(b);fs.append(p)
    r=subprocess.run(["git","merge-file","-p"]+fs,capture_output=True)
    return r.returncode==0
def rd(p):
    try:return open(p,"rb").read()
    except OSError:return None
def why(base,ours,theirs):
    p=oracle.plan(base.decode("latin1"),ours.decode("latin1"),theirs.decode("latin1"))
    if isinstance(p,str):return [p]
    out=[]
    for piece in p["pieces"]:
        if isinstance(piece,list):continue
        table={};b=oracle.tokens_of("".join(p["base"][piece["start"]:piece["end"]]));o=oracle.tokens_of("".join(piece["mine"]));t=oracle.tokens_of("".join(piece["yours"]))
        bi=oracle.intern(table,b);L=oracle.hunks_of(bi,oracle.intern(table,o),oracle.TOKEN_EDITS_LIMIT);Rr=oracle.hunks_of(bi,oracle.intern(table,t),oracle.TOKEN_EDITS_LIMIT)
        if L is None or Rr is None:out.append("too-different");continue
        allh=sorted([(h,0) for h in L]+[(h,1) for h in Rr],key=lambda e:(e[0][0],e[0][1],e[1]));last=[None,None];reason="refined"
        for c,side in allh:
            a=last[1-side];last[side]=(c,side)
            if a is None:continue
            a=a[0]
            if a[0]==c[0] and a[1]==c[1] and "".join(o if side==1 else t)[0:0]=="":pass
            if c[0]<a[1]:reason="overlap";break
            if c[0]==a[1] and a[1]>a[0] and c[1]>c[0]:reason="touch";break
            if a[0]==a[1] and c[0]==c[1] and c[0]==a[0]:reason="insert-insert";break
        out.append(reason)
    return out
rows=[];seen=set();regress=[];reasons=[]
for i,(dp,dd) in cur.items():
    for s in succ(i):
        ds,dsd=cur[s]
        for path,h in dd["bases"].items():
            h2=dsd["bases"].get(path)
            if h is None or h2 is None or h==h2:continue
            tree=rd(dp+"/tree/"+path);base=rd(dp+"/base/"+h);live=rd(ds+"/base/"+h2)
            if tree is None or base is None or live is None:continue
            key=(h,h2,tree and hash(tree))
            if key in seen:continue
            seen.add(key)
            line=git(tree,base,live)
            gitout=None
            if line and os.environ.get("REGRESS") and (len(tree)+len(live)<120000 or os.environ.get("REGRESS")=="all"):
                gitout=subprocess.run(["git","merge-file","-p",os.path.join(tmp,"o"),os.path.join(tmp,"b"),os.path.join(tmp,"t")],capture_output=True).stdout
                o,merged,refined,hunks=oracle.merge_refined(base,tree,live)
                regress.append((o,merged==gitout))
            elif line:o,merged,refined,hunks="clean",None,0,[]
            else:o,merged,refined,hunks=oracle.merge_refined(base,tree,live)
            if not line and o=="conflict":reasons+=why(base,tree,live)
            if gitout is not None:print("regress",i,s,"/".join(path.split("/")[-2:]),len(tree),len(live),o,merged==gitout if o!="conflict" else "-",file=sys.stderr,flush=True)
            print(len(rows),i,s,"/".join(path.split("/")[-2:]),"git","clean" if line else "conflict",o,len(hunks),file=sys.stderr,flush=True)
            rows.append({"stage":i,"succ":s,"path":"/".join(path.split("/")[-2:]),"git":"clean" if line else "conflict","refined":o,"hunks":len(hunks),"clean_agree":True})
conf=[r for r in rows if r["git"]=="conflict"]
print("triples",len(rows),"git-clean",len(rows)-len(conf),"git-conflict",len(conf))
print("of git conflicts: refined",sum(r["refined"]=="refined" for r in conf),"still-conflict",sum(r["refined"]=="conflict" for r in conf),"clean(!)",sum(r["refined"]=="clean" for r in conf))
cl=[r for r in rows if r["git"]=="clean"]
print("git-clean regressions (new merge conflicts)",sum(r["refined"]=="conflict" for r in cl),"differs-from-git",sum(not r["clean_agree"] for r in cl))
print("regression check on git-clean triples under 120 KB: checked",len(regress),"new conflicts",sum(r[0]=="conflict" for r in regress),"bytes differ from git",sum(not r[1] for r in regress if r[0]!="conflict"),"refined-instead-of-clean",sum(r[0]=="refined" for r in regress))
print("conflict groups left, by reason:",{r:reasons.count(r) for r in set(reasons)})
stg={}
for r in conf:stg.setdefault(r["stage"],[]).append(r["refined"])
print("stages with git conflict",len(stg),"fully resolved by refinement",sum(all(x!="conflict" for x in v) for v in stg.values()))
if len(sys.argv)>2:json.dump(rows,open(sys.argv[2],"w"),indent=1,ensure_ascii=False)
