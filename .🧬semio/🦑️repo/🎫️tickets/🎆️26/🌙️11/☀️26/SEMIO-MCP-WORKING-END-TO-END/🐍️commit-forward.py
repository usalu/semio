"""⏩️ Lists files a commit moved forward (its new blob never existed earlier in that path's history) whose disk still holds the parent blob, i.e. the commit never reached this checkout; `--apply DIR` backs up and writes the commit's blob (new files absent on disk are written too)."""
import os,subprocess,sys
commit=sys.argv[1];backup=sys.argv[3] if len(sys.argv)>3 and sys.argv[2]=="--apply" else None
raw=subprocess.run(["git","diff-tree","-r","--no-abbrev","-z",commit+"^",commit,"--","🧰️framework","🌎️hub"],capture_output=True).stdout.split(b"\0")
i=0
while i<len(raw)-1:
    meta=raw[i].decode();rel=raw[i+1].decode();i+=2
    if not meta.startswith(":"):continue
    _,_,src,dst,status=meta[1:].split()
    if status=="A":
        if os.path.exists(rel):continue
    elif status=="M":
        if not os.path.exists(rel) or subprocess.run(["git","hash-object",rel],capture_output=True,text=True).stdout.strip()!=src:continue
        older=subprocess.run(["git","log","--format=","--raw","--no-abbrev","-n","80",commit+"^","--",rel],capture_output=True,text=True).stdout
        if dst in {l.split()[3] for l in older.splitlines() if l.startswith(":")}:continue
    else:continue
    print(status,rel,flush=True)
    if backup:
        if os.path.exists(rel):
            b=os.path.join(backup,rel);os.makedirs(os.path.dirname(b),exist_ok=True);open(b,"wb").write(open(rel,"rb").read())
        os.makedirs(os.path.dirname(rel),exist_ok=True);open(rel,"wb").write(subprocess.run(["git","cat-file","blob",dst],capture_output=True).stdout)
