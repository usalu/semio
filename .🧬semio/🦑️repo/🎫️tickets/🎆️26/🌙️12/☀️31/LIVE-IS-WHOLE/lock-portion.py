"""🔐️ Makes the stage of one lock portion from relock.py's stage by the list in lock-portions-2026-12-31.md, compares every base with live now, leaves out what moved, and writes the papers with Cargo's answer for each file. Usage, from the checkout root: python3 -I lock-portion.py <number>"""
import hashlib,json,os,re,shutil,sys
n=sys.argv[1];D=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/");A=S+"relock-20261231-052326-stage/";N=S+f"locks-portion-{n}-stage/";assert not os.path.exists(N)
t=open(D+"/lock-portions-2026-12-31.md").read();L=re.findall(r"^- `([^`]+)`",re.split(r"\n## ",t.split(f"\n## Portion {n},")[1])[0],re.M);B=json.load(open(A+"stage.json"))["bases"];h=lambda p:hashlib.sha256(open(p,"rb").read()).hexdigest()
say={}
for f in("relock-1","relock-2"):
    for l in open(f"{D}/🗑️generated/{f}.log"):
        g=re.match(r"judged \d+/\d+ (\S+) \[([^;]+);[^\]]*\] (.+)",l)
        if g:say[g[3].strip()]=f"{g[1]} ({g[2]})"
b={};out=[]
for p in L:
    if h(p)!=B[p]:out.append(p);continue
    q=N+"tree/"+p;os.makedirs(os.path.dirname(q),exist_ok=True);shutil.copy2(A+"tree/"+p,q);b[p]=B[p]
json.dump({"version":1,"id":f"locks-portion-{n}","lane":"agent","title":f"Lock files fit their manifests again, portion {n}: only entries of our own crates are added","after":[],"deletes":[],"bases":b},open(N+"stage.json","w"),ensure_ascii=False,indent=1)
w="| Lock | Lines added | Cargo's answer to the new text |\n|---|---|---|\n"
for p in b:w+=f"| `{p}` | {open(N+'tree/'+p).read().count(chr(10))-open(p).read().count(chr(10))} | {say.get(os.path.dirname(p),'NO ANSWER FOUND')} |\n"
open(f"{D}/🗑️generated/portion-{n}-table.md","w").write(w);print(len(b),"files, left out because live moved:",out,"| without an answer:",[p for p in b if os.path.dirname(p) not in say or not say[os.path.dirname(p)].startswith("fits")])
