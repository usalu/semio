"""🧪️ Completes a folder lay-with-lock.py has laid so that the tests of the named parts can run: lays every tracked file below these folders from live that is missing, and the stages once more on top; then says which included file is still nowhere. Ends with 1 when one is missing or a stage file is not in the folder. Usage, from the checkout root: python3 -I complete-tests.py <folder> <stage,stage…> <part of the repo>…"""
import hashlib,json,os,re,shutil,subprocess,sys
S=os.path.expanduser("~/.local/share/semio/");F=S+sys.argv[1]+"/";G=sys.argv[2].split(",");P=sys.argv[3:];h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest() if os.path.isfile(p) else None
def lay(a,p):os.makedirs(os.path.dirname(F+p),exist_ok=True);os.path.exists(F+p) and os.remove(F+p);shutil.copyfile(a,F+p)
L=[f for f in subprocess.run(["git","-c","core.quotepath=off","ls-files","--",*P],capture_output=True,text=True).stdout.split("\n") if f and os.path.isfile(f)];n=sum(not os.path.isfile(F+p) and (lay(p,p) or True) for p in L);M=[(s,p) for s in G for p in json.load(open(S+s+"/stage.json"))["bases"]]
for s,p in M:os.path.isfile(S+s+"/tree/"+p) and lay(S+s+"/tree/"+p,p)
bad=[]
for r in P:
    for d,_,fs in os.walk(F+r):
        for f in fs:
            if f.endswith(".rs"):
                for q in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"|#\[path *= *"([^"]+\.rs)"\]',open(d+"/"+f,encoding="utf8").read()):
                    x=os.path.normpath(d+"/"+(q[0] or q[1]));os.path.isfile(x) or bad.append((os.path.relpath(d,F)[-50:]+"/"+f,q[0] or q[1]))
wrong=[p for s,p in M if os.path.isfile(S+s+"/tree/"+p) and h(F+p)!=h(S+s+"/tree/"+p)];print(n,"files added,",len(M),"stage files,",len(wrong),"of them not in the folder; named and nowhere:",len(bad),bad[:6]);sys.exit(1 if bad or wrong else 0)
