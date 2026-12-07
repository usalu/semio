import sys,subprocess,os,re,shutil
P="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
S="/Users/ueli/semio-wave-sp/1206/RS77"
q,mine=sys.argv[1],sys.argv[2].split(",")
for it in range(8):
    out=subprocess.run(["python3",P+"/🧰️scripts/precheck/conflicts.py",q,"300",P+"/🗑️generated/H403/train.log"],capture_output=True,text=True,cwd=P+"/🧰️scripts/H403").stdout
    fl=[l.split()[0] for l in out.splitlines() if " [" in l and l.split()[0] in mine]
    print("flagged mine:",fl)
    if not fl:break
    t=fl[0];L=open(q).read().splitlines()
    nd=S+"/"+t+"x%d"%it
    r=subprocess.run(["python3",P+"/🧰️scripts/RS77-rebase2.py",q,t,nd],capture_output=True,text=True)
    print(t,[l for l in r.stdout.splitlines() if not l.startswith("ok")],r.stderr[-300:])
    if os.path.getsize(nd+".conflicts")>0:print("STOP conflicts",open(nd+".conflicts").read());break
    subprocess.run(["python3",P+"/🧰️scripts/RS77-final.py",nd],capture_output=True)
    L=[(l.split()[0]+" "+nd+" "+" ".join(l.split()[2:])).rstrip() if l.split()[0]==t else l for l in L]
    open(q+".tmp","w").write("\n".join(L)+"\n");os.replace(q+".tmp",q)
