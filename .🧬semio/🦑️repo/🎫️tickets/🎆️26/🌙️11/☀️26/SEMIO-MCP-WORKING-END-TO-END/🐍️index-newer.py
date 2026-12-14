"""🗂️ Lists files written by a stale replay window whose disk blob is HEAD (or an older commit) while the shared index holds an uncommitted blob; `--apply DIR` backs up and writes the index blob."""
import os,subprocess,sys
lo,hi=float(sys.argv[1]),float(sys.argv[2]);backup=sys.argv[4] if len(sys.argv)>4 and sys.argv[3]=="--apply" else None
rows=subprocess.run(["git","diff","--name-only","-z","--","🧰️framework","🌎️hub"],capture_output=True).stdout.split(b"\0")
for raw in rows:
    if not raw:continue
    rel=raw.decode()
    try:m=os.stat(rel).st_mtime
    except OSError:continue
    if not lo<=m<=hi:continue
    disk=subprocess.run(["git","hash-object",rel],capture_output=True,text=True).stdout.strip()
    idx=subprocess.run(["git","rev-parse",":"+rel],capture_output=True,text=True).stdout.strip()
    if not idx or idx==disk:continue
    log=subprocess.run(["git","log","--format=","--raw","--no-abbrev","-n","80","HEAD","--",rel],capture_output=True,text=True).stdout
    blobs={b for l in log.splitlines() for b in l.split()[2:4]}
    if disk not in blobs or idx in blobs:continue
    print(rel,flush=True)
    if backup:
        b=os.path.join(backup,rel);os.makedirs(os.path.dirname(b),exist_ok=True)
        open(b,"wb").write(open(rel,"rb").read());open(rel,"wb").write(subprocess.run(["git","show",":"+rel],capture_output=True).stdout)
