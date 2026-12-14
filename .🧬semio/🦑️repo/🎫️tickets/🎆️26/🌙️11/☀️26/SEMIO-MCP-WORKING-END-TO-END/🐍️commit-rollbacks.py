"""⏪️ Lists files a commit rolled back (its new blob already existed earlier in that path's history) whose disk still holds the rolled-back blob; `--apply DIR` backs up and writes the blob the commit replaced."""
import os,subprocess,sys
commit=sys.argv[1];backup=sys.argv[3] if len(sys.argv)>3 and sys.argv[2]=="--apply" else None
raw=subprocess.run(["git","diff-tree","-r","--no-abbrev","-z",commit+"^",commit,"--","🧰️framework","🌎️hub"],capture_output=True).stdout.split(b"\0")
i=0
while i<len(raw)-1:
    meta=raw[i].decode();rel=raw[i+1].decode();i+=2
    if not meta.startswith(":"):continue
    _,_,src,dst,status=meta[1:].split()
    if status!="M" or not os.path.exists(rel):continue
    if subprocess.run(["git","hash-object",rel],capture_output=True,text=True).stdout.strip()!=dst:continue
    older=subprocess.run(["git","log","--format=","--raw","--no-abbrev","-n","80",commit+"^","--",rel],capture_output=True,text=True).stdout
    if dst not in {l.split()[3] for l in older.splitlines() if l.startswith(":")}:continue
    print(rel,flush=True)
    if backup:
        b=os.path.join(backup,rel);os.makedirs(os.path.dirname(b),exist_ok=True)
        open(b,"wb").write(open(rel,"rb").read());open(rel,"wb").write(subprocess.run(["git","cat-file","blob",src],capture_output=True).stdout)
