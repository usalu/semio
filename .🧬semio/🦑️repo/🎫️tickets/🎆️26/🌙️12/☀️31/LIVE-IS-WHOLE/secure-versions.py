"""🔐️ Secures on the hub every version of the given files that any Mac holds and that is not live's text: ~/.local/share/semio/own-texts-secured/<Mac>/<sum>, with path and times in <sum>.path.json beside it, re-read and compared after writing. Also names a Mac that had a version before (🗑️generated/secured-versions.json) and has another or none now. Reads only on the Macs. Usage, from the checkout root: python3 -I secure-versions.py <file with one path a line>"""
import concurrent.futures as cf,glob,hashlib,json,os,shutil,subprocess,sys,tempfile,time
D=os.path.dirname(os.path.abspath(__file__));S=os.path.expanduser("~/.local/share/semio/own-texts-secured/");P=[l.strip() for l in open(sys.argv[1],encoding="utf8") if l.strip()];K=D+"/🗑️generated/secured-versions.json";old=json.load(open(K,encoding="utf8")) if os.path.isfile(K) else {};h=lambda f:hashlib.sha256(open(f,"rb").read()).hexdigest();dirs=sorted({os.path.dirname(p) for p in P})
def mac(m):
    got={}
    for i in range(0,len(dirs),40):
        for w in json.loads(subprocess.run(["repo","fleet","mesh","call","g1-"+m,"listing","--json","--language=en","--input="+json.dumps({"dirs":dirs[i:i+40]},ensure_ascii=False)],capture_output=True,text=True,timeout=45).stdout)["result"]["rows"]:
            for e in w.get("entries",[]):got[w["dir"]+"/"+e[0]]=e[3]/1000
    r={}
    for p in P:
        if p not in got:continue
        o=tempfile.mkdtemp();s=subprocess.run([sys.executable,"-I",D+"/on-the-machine.py","g1-"+m,o,p],capture_output=True,text=True).stdout;f=glob.glob(o+"/*")
        if f:
            x=h(f[0]);t=S+"g1-"+m+"/"+x;os.makedirs(os.path.dirname(t),exist_ok=True)
            if not os.path.exists(t):shutil.copyfile(f[0],t)
            assert h(t)==x;j=t+".path.json"
            if not os.path.exists(j):json.dump({"path":p,"machine":"g1-"+m,"written":time.strftime("%Y-%m-%d %T",time.localtime(got[p])),"read":time.strftime("%Y-%m-%d %T")},open(j,"w",encoding="utf8"),ensure_ascii=False)
            r[p]=[x,got[p]]
        else:r[p]=["live" if " = live " in s else "NOT READ",got[p]]
        shutil.rmtree(o)
    return r
new={};silent=[]
with cf.ThreadPoolExecutor(3) as e:
    for m,f in {m:e.submit(mac,m) for m in("m01","m07","m10","m14","m15","m16","m18","m21","m02","m03","m05","m06","m08","m11","m12","m17","m20","m22")}.items():
        try:new[m]=f.result()
        except Exception as x:silent.append(m);new[m]=old.get(m,{})
c=lambda t:time.strftime("%d %b %H:%M:%S",time.localtime(t))
for p in P:
    print(p[-95:],"| LIVE HAS ONE" if os.path.exists(p) else "")
    for m in new:
        v=new[m].get(p);a=old.get(m,{}).get(p)
        if v or a:print("    ",m,(v[0][:8]+" "+c(v[1])) if v else "GONE","" if not a or v and a[0]==v[0] else "| BEFORE "+a[0][:8]+" "+c(a[1]))
keep={m:{**{p:v for p,v in old.get(m,{}).items() if p not in P},**new.get(m,{})} for m in {*old,*new}};json.dump(keep,open(K,"w",encoding="utf8"),ensure_ascii=False,indent=0);print(time.strftime("%T"),"silent:",silent or "nobody","| not read:",sum(v[0]=="NOT READ" for r in new.values() for v in r.values()))
