import sys,os,json,hashlib,glob,subprocess
# usage: RS81-auto.py <stage id> : tip it, find DIFF files, find base by hash among every tree/<p> and base/<h> in wave-sp, merge via RS81-merge.py
sid=sys.argv[1];H="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H403"
os.chdir(H);S=[l.split()[1] for l in open("queue.txt",encoding="utf8") if l.split() and l.split()[0]==sid][0]
tip="../../🗑️generated/RS81/tip-"+sid
subprocess.run(["rm","-rf",tip]);subprocess.run(["python3","../precheck/conflicts.py","queue.txt","--tip",sid,"--out",tip],capture_output=True)
d=json.load(open(S+"/stage.json"));b=json.load(open(tip+"/bases.json"))
for p,h in d["bases"].items():
    tb=b.get(p)
    if tb==h:continue
    if h is None or tb is None:print("SKIP null",h and h[:6],tb and tb[:6],p[-70:]);continue
    bf=S+"/base/"+h
    if not os.path.exists(bf):
        bf=None
        for g in("/Users/ueli/semio-wave-sp/*/*/tree/","/Users/ueli/semio-wave-sp/*/*/*/tree/","/Users/ueli/semio-wave-sp/*/*/*/*/tree/"):
            for f in glob.glob(glob.escape(g.split("tree")[0].replace("*","\0")).replace("\0","*")+"tree/"+glob.escape(p)):
                if hashlib.sha256(open(f,"rb").read()).hexdigest()==h:bf=f;break
            if bf:break
        if bf is None:
            for f in glob.glob("/Users/ueli/semio-wave-sp/*/*/*/base/"+h)+glob.glob("/Users/ueli/semio-wave-sp/*/*/base/"+h)+glob.glob("/Users/ueli/semio-wave-sp/*/*/*/*/base/"+h):bf=f;break
    if bf is None:print("NOBASE",p[-70:]);continue
    print("base from",bf[-90:]);subprocess.run(["python3","../RS81-merge.py",S,tip,p,bf])
