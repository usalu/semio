"""🧩️ Lays stages that stand on one another as one check-only stage over live (the light line lays only a stage's own files, not what is named in `after`), says which base does not fit the text beneath it, and asks the light line for the test files of the stages from <first> on, at most 15 a run. Lands nothing. Usage: python3 -I joint-check.py <name> <first stage whose tests run> <stage>... [--no-tests]"""
import hashlib,json,os,shutil,subprocess,sys
A=[a for a in sys.argv[1:] if not a.startswith("--")];name,first,S=A[0]+"-CHECK-ONLY-stage",A[1],A[2:];H=os.path.expanduser("~/.local/share/semio/");L="/Users/ueli/Documents/semio/";C=os.path.dirname(os.path.abspath(__file__));sha=lambda b:hashlib.sha256(b).hexdigest();U={};T=[];on=False;bad=0
for s in S:
    on|=s==first
    for p,h in json.load(open(H+s+"/stage.json"))["bases"].items():
        under=U.get(p) if p in U else open(L+p,"rb").read() if os.path.isfile(L+p) else None
        if (sha(under) if under is not None else None)!=h:bad+=1;print("BASE DOES NOT FIT",s,p[-90:])
        U[p]=open(H+s+"/tree/"+p,"rb").read()
        if on and p.endswith((".ts",".tsx")) and (b"bun:test" in U[p]) and p not in T:T.append(p)
if bad:sys.exit(1)
D=H+name+"/";shutil.rmtree(D,ignore_errors=True)
for p,b in U.items():os.makedirs(os.path.dirname(D+"tree/"+p),exist_ok=True);open(D+"tree/"+p,"wb").write(b)
json.dump({"version":1,"id":name[:-6],"lane":"agent","title":"CHECK ONLY: "+", ".join(S),"after":[],"bases":{p:sha(open(L+p,"rb").read()) if os.path.isfile(L+p) else None for p in U},"deletes":[]},open(D+"stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print(name,len(U),"files",len(T),"test files")
if "--no-tests" not in sys.argv:
    for i in range(0,len(T),15):print(subprocess.run([sys.executable,"-I","light-keeper.py","add",name,*T[i:i+15]],cwd=C+"/../FAST-LANDINGS-AND-TESTS",capture_output=True,text=True).stdout.strip().split("\n")[-1])
print(subprocess.run([sys.executable,"-I",C+"/../FAST-LANDINGS-AND-TESTS/stage-sum.py",name],capture_output=True,text=True).stdout.strip())
