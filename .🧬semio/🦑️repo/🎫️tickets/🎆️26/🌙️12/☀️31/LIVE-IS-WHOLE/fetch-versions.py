"""🗂️ Fetches every version of the files several Macs hold (🗑️generated/missing-owners.json) into 🗑️generated/versions/<n>/<Mac>, and prints who has what, equal ones joined. Reads only on the Macs. Usage, from the checkout root: python3 -I fetch-versions.py"""
import collections,glob,hashlib,json,os,shutil,subprocess,sys,tempfile
D=os.path.dirname(os.path.abspath(__file__));O=json.load(open(D+"/🗑️generated/missing-owners.json",encoding="utf8"));RUN={"m01","m07","m10","m14","m15","m16","m18","m21"};V=D+"/🗑️generated/versions/";shutil.rmtree(V,ignore_errors=True);n=0
for p,v in O.items():
    if sum(m in RUN for m in v["on"])<2:continue
    n+=1;os.makedirs(V+str(n));g=collections.defaultdict(list)
    for m,t in v["on"].items():
        o=tempfile.mkdtemp();subprocess.run([sys.executable,"-I",D+"/on-the-machine.py","g1-"+m,o,p],capture_output=True);f=glob.glob(o+"/*")
        if f:shutil.copyfile(f[0],V+str(n)+"/"+m);g[hashlib.sha256(open(f[0],"rb").read()).hexdigest()[:8]].append(m+("" if m in RUN else "(off)")+" "+t)
        else:g["NOT READ"].append(m)
        shutil.rmtree(o)
    open(V+str(n)+"/path","w").write(p);print(n,p[-100:],"| live has it now" if os.path.exists(p) else "");[print("    ",h,"; ".join(x)) for h,x in g.items()]
