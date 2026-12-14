"""🧯️ Restores files whose disk content is the HEAD blob while an extracted sealed snapshot holds an uncommitted version (work erased by a replay to HEAD); `--apply DIR` backs up and writes, else lists."""
import os,subprocess,sys
snap=sys.argv[1];listing=sys.argv[2];backup=sys.argv[4] if len(sys.argv)>4 and sys.argv[3]=="--apply" else None
def blob(p):return subprocess.run(["git","hash-object",p],capture_output=True,text=True).stdout.strip()
for rel in filter(None,open(listing).read().split("\n")):
    s=os.path.join(snap,rel)
    if not os.path.exists(rel):continue
    head=subprocess.run(["git","rev-parse","HEAD:"+rel],capture_output=True,text=True).stdout.strip()
    if not head or blob(rel)!=head:continue
    hs=blob(s)
    if hs==head:continue
    log=subprocess.run(["git","log","--format=","--raw","--no-abbrev","-n","80","HEAD","--",rel],capture_output=True,text=True).stdout
    if hs in {b for l in log.splitlines() for b in l.split()[2:4]}:continue
    print(rel,flush=True)
    if backup:
        b=os.path.join(backup,rel);os.makedirs(os.path.dirname(b),exist_ok=True)
        open(b,"wb").write(open(rel,"rb").read());open(rel,"wb").write(open(s,"rb").read())
