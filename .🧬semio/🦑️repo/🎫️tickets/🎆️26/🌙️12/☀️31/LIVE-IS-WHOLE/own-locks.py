"""🧍️ The rule of the coordinating session for own, never sent Cargo.lock texts (31 December, 19:13), applied to a stage of nothing but locks. Reads each lock on every machine that is asked before a landing; a text that is neither live's nor the stage's is secured on the hub with its sum and must (2) name no outside package or version the stage's lock lacks, (3) have beyond it only crates of our own that relock-test.py brings back offline with that machine's manifests. A lock with a text that fails leaves the stage. The sums that pass go into ownTextsAllowed, with a reason, and into papers-own-locks.md with machine and path. Condition 1, still that sum right before the landing, is own-texts.py's: a changed text stops there. Usage, from the checkout root: python3 -I own-locks.py <stage>; exit 0 the stage may go on, 1 nothing is left"""
import base64,concurrent.futures as cf,glob,hashlib,importlib.util as iu,json,os,re,subprocess,sys,time
sys.dont_write_bytecode=True;s=iu.spec_from_file_location("m",glob.glob(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL*/mesh_read.py")[0]);m=iu.module_from_spec(s);s.loader.exec_module(m)
name=sys.argv[1];D=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/")+name;J=json.load(open(S+"/stage.json"));B=J["bases"];O=os.path.expanduser("~/.local/share/semio/own-locks-secured");sha=lambda b:hashlib.sha256(b).hexdigest();os.makedirs(O,exist_ok=True)
if any(os.path.basename(p)!="Cargo.lock" for p in B):sys.exit("not a stage of locks only")
pk=lambda t:{(re.search('name = "(.*?)"',b)[1],re.search('version = "(.*?)"',b)[1]):"source = " in b for b in t.split("[[package]]")[1:]}
ALL=["g1-"+x for x in "m02 m06 m07 m08 m10 m11 m15 m16 m17 m18 m20 m21 m22".split()];rows=[];out=set()
with cf.ThreadPoolExecutor(len(ALL)) as e:R=dict(zip(ALL,e.map(lambda M:m.read(M,list(B),timeout=60),ALL)))
silent=[M for M in ALL if not R[M]];print("no answer, left to own-texts.py:",silent)
for M in ALL:
    for p in list(B) if R[M] else []:
        r=R[M][p]
        if "base64" not in r:continue
        t=base64.b64decode(r["base64"]);x=sha(t);new=open(S+"/tree/"+p,"rb").read()
        if x in(sha(new),B[p]):continue
        f=O+"/"+M+"_"+x[:16]+".lock";open(f,"wb").write(t);a,n=pk(t.decode()),pk(new.decode());foreign=[k for k in a if a[k] and k not in n];extra=[k[0] for k in a if not a[k] and k not in n];why=""
        if foreign:why=f"outside only there: {foreign[:3]}"
        elif extra:
            q=subprocess.run([sys.executable,"-I",D+"/relock-test.py",M,f,os.path.dirname(p) or ".",name],capture_output=True,text=True);l=(q.stdout+q.stderr).strip().split("\n")[-1]
            if "offline: fits" not in l or "outside changed: []" not in l or "False" in l.split("crates back:")[-1].split("|")[0]:why="cannot be made again offline: "+l[:200]
        print(M,x[:12],p[-60:],"NOT COVERED "+why if why else "covered, own crates: "+str(extra),flush=True);rows.append((M,x,p,why,extra))
        if why:out.add(p)
for p in out:B.pop(p);os.remove(S+"/tree/"+p)
good=[r for r in rows if r[2] not in out]
if good:J["ownTextsAllowed"]=sorted({r[1] for r in good});J["ownTextsReason"]="rule of the coordinating session, 31 December, 19:13, for stages of nothing but Cargo.lock: secured in own-locks-secured, no outside package the new lock lacks, own crates come back offline (own-locks.py)"
J["title"]=f"{len(B)} Cargo.lock files follow their manifests, completed and accepted by Cargo";json.dump(J,open(S+"/stage.json","w"),ensure_ascii=False,indent=1)
if rows:
    P=D+"/papers-own-locks.md";os.path.exists(P) or open(P,"w").write("# 🧍️ Own, never sent locks that a landing met (31 December)\n\nSecured in `~/.local/share/semio/own-locks-secured/<machine>_<first 16 of the sum>.lock`. A covered text is set aside on its machine when live's lock arrives, if the landing went through.\n\n| Time | Stage | Machine | Sum | File | Judgement |\n|---|---|---|---|---|---|\n")
    open(P,"a").write("".join(f"| {time.strftime('%T')} | {name} | {M} | {x} | {p} | {'not covered, left out: '+w if w else 'covered; own crates '+str(e)} |\n" for M,x,p,w,e in rows))
print(len(B),"locks stay in the stage");sys.exit(0 if B else 1)
