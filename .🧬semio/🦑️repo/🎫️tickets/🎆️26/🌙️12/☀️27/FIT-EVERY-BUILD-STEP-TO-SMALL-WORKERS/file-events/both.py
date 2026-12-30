import json,os,re,shutil,subprocess,sys,threading,time,uuid
D=os.path.dirname(os.path.abspath(__file__));root=os.path.realpath(os.path.expanduser("~/.local/share/semio/both-readers-"+uuid.uuid4().hex[:6]));os.makedirs(root);tag=uuid.uuid4().hex[:5]
got={"raw":{},"raw-b":{},"watch":{}};ps=[]
def raw(name,p):
    for l in p.stdout:
        m=re.match(r"[\d.]+ [0-9a-f]{8} \d+ (.*)$",l)
        if m: got[name].setdefault(m[1].rsplit("/",1)[-1],time.time())
def watch(p):
    for l in p.stdout:
        f=json.loads(l)
        if f.get("t")=="lost": print("LOSS SAID",f)
        if f.get("t")=="batch":
            for r in f["c"]: got["watch"].setdefault(r[2],time.time())
for n in("raw","raw-b"):
    p=subprocess.Popen([D+"/raw",root,"0","56"],stdout=subprocess.PIPE,text=True,errors="replace");threading.Thread(target=raw,args=(n,p),daemon=True).start();ps.append(p)
p=subprocess.Popen([os.path.expanduser("~/Documents/semio/.cache/b/t/m/repo-watch/6addab4672c0c2b6/semio-repo-watch"),"serve"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);threading.Thread(target=watch,args=(p,),daemon=True).start();p.stdin.write("\t".join(["open","r1",root,"5","1","","","",""])+"\n");p.stdin.flush();ps.append(p)
time.sleep(2);w={}
for i in range(60): k=f"{tag}f{i}";w[k]=time.time();open(root+"/"+k,"w").close();time.sleep(.4)
time.sleep(20)
for n,g in got.items():
    late=sorted(g[k]-w[k] for k in w if k in g);print(n,"never",len([k for k in w if k not in g]),"of 60","| median %.2f latest %.2f"%(late[len(late)//2],late[-1]) if late else "")
miss=[{k for k in w if k not in g} for g in got.values()];print("missing in all three",len(miss[0]&miss[1]&miss[2]),"| only raw",len(miss[0]-miss[2]),"| only watch",len(miss[2]-miss[0]))
for x in ps: x.kill()
shutil.rmtree(root,ignore_errors=True)
