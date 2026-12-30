import re,sys,os,shutil,subprocess,tarfile,tempfile,json
G,B,BUN=sys.argv[1:4]; W=tempfile.mkdtemp(); fs=[]
for n in("joined","dynamic-names","generator"):
    p=os.path.abspath(G+"/"+n+".patch")
    for f in re.findall(r'^--- "?a/(.*?)"?(?:\t.*)?$',open(p,encoding="utf8").read(),re.M):
        if f in fs: continue
        fs.append(f); d=os.path.join(W,f); os.makedirs(os.path.dirname(d),exist_ok=True); shutil.copy2(f,d)
    subprocess.run(["patch","-p1","-N","-F0","-s","-d",W,"-i",p],check=True)
h=[f for f in fs if f.endswith("🏃️execution/🟦️.ts")][0]; s=open(W+"/"+h,encoding="utf8").read()
two='import {randomBytes} from "node:crypto";\nimport {readOwnedJoinedServeReceiptV1} from "../../🔌️vite-plugins/🧾️serve-receipt/🟦️.ts";\n'
assert s.count(two)==2; open(W+"/"+h,"w",encoding="utf8").write(s.replace(two+two,two))
for f in fs:
    if f.endswith(".json"): json.load(open(W+"/"+f,encoding="utf8"))
    else:
        r=subprocess.run([BUN,"build","--no-bundle",W+"/"+f],capture_output=True,text=True)
        if r.returncode: sys.exit("does not parse: "+f+"\n"+r.stderr[:400])
os.makedirs(B,exist_ok=True)
with tarfile.open(B+"/files.tar","w") as t:
    for f in fs: t.add(f)
for f in fs: shutil.copy2(W+"/"+f,f+".new"); os.replace(f+".new",f)
shutil.rmtree(W); print("applied",len(fs)); print("\n".join(f[-90:] for f in fs))
