from pathlib import Path
import datetime, json, os, subprocess
root=Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-READINESS-ON-G1-M12")
r=subprocess.run(["repo","tools","exec","--light","git","--","ls-files","--others","--exclude-standard","-z"],capture_output=True,check=True)
raw=r.stdout
raw=raw[(raw.index(b"\n")+1 if raw.startswith(b"Run ") else 0):raw.rfind(b"\0")+1]
rows=[]
for part in raw.split(b"\0"):
    if not part: continue
    name=os.fsdecode(part)
    try:
        stat=os.stat(name,follow_symlinks=False)
        if stat.st_mtime>=1797809848 and os.path.isfile(name): rows.append({"path":name,"size":stat.st_size,"mtimeNs":stat.st_mtime_ns})
    except (OSError,ValueError): continue
(root/"🗑️generated/paused-untracked-files.json").write_text(json.dumps(rows,ensure_ascii=False))
print("untracked",len(raw.split(b"\0"))-1,"recent regular files",len(rows),"total bytes",sum(row["size"] for row in rows),"largest",max((row["size"] for row in rows),default=0))
