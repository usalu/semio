"""🔙️ For files restored to HEAD, finds those whose HEAD blob is itself an older committed blob reintroduced after the backed-up blob (HEAD regressed them); `--apply` puts the backup back."""
import os,subprocess,sys
backup=sys.argv[1];listing=sys.argv[2];apply="--apply" in sys.argv
def blob(p):return subprocess.run(["git","hash-object",p],capture_output=True,text=True).stdout.strip()
for rel in filter(None,open(listing).read().split("\n")):
    b=os.path.join(backup,rel)
    if not os.path.exists(b):continue
    head=subprocess.run(["git","rev-parse","HEAD:"+rel],capture_output=True,text=True).stdout.strip();old=blob(b)
    if blob(rel)!=head:continue
    rows=subprocess.run(["git","log","--format=%H","--raw","--no-abbrev","-n","80","HEAD","--",rel],capture_output=True,text=True).stdout.split("\n")
    order=[];commit=None
    for l in rows:
        if len(l)==40 and " " not in l:commit=l
        elif l.startswith(":"):order.append(l.split()[3])
    if head not in order[1:] or old not in order:continue
    if order.index(old)<order[1:].index(head)+1:
        print(rel,flush=True)
        if apply:open(rel,"wb").write(open(b,"rb").read())
