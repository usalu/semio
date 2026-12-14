"""🕰️ Lists files whose disk content equals an OLDER committed blob of the same path while HEAD holds a different blob (a replica replay of stale content); `--apply DIR` restores HEAD and backs up the disk copy."""
import os,subprocess,sys
root=os.getcwd();since=float(sys.argv[1]);until=float(sys.argv[2]);apply=sys.argv[4] if len(sys.argv)>4 and sys.argv[3]=="--apply" else None
tracked=subprocess.run(["git","ls-files","-z","--","🧰️framework","🌎️hub"],capture_output=True).stdout.split(b"\0")
for raw in tracked:
    if not raw:continue
    rel=raw.decode();path=os.path.join(root,rel)
    try:m=os.stat(path).st_mtime
    except OSError:continue
    if not since<=m<=until:continue
    disk=subprocess.run(["git","hash-object",path],capture_output=True,text=True).stdout.strip()
    head=subprocess.run(["git","rev-parse","HEAD:"+rel],capture_output=True,text=True).stdout.strip()
    if not head or disk==head:continue
    log=subprocess.run(["git","log","--format=","--raw","--no-abbrev","-n","60","HEAD","--",rel],capture_output=True,text=True).stdout
    older={b for line in log.splitlines() for b in line.split()[2:4] if len(b)==40}
    if disk in older:
        print(rel,flush=True)
        if apply:
            backup=os.path.join(apply,rel);os.makedirs(os.path.dirname(backup),exist_ok=True)
            with open(path,"rb") as f:data=f.read()
            open(backup,"wb").write(data)
            open(path,"wb").write(subprocess.run(["git","show","HEAD:"+rel],capture_output=True).stdout)
