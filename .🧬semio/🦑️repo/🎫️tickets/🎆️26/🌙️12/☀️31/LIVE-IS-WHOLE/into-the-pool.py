"""🏊️ Enters a compile into remote-exec's pool, where a calm Mac takes it by itself (its word of 31 December, 23:29: checks yes, runs of tests no). The result lies below ~/.local/share/semio/<id>@<Mac>-out. Usage: python3 -I into-the-pool.py <id> <folder> <workspace> <packages,…> [--tests] [--seconds=n] [--memory=n]"""
import json,os,sys
p=os.path.expanduser("~/.local/share/semio/rce-logs/20261231/pool.jsonl");a=[x for x in sys.argv[1:] if not x.startswith("--")];o=dict(x[2:].split("=",1) if "=" in x else (x[2:],"1") for x in sys.argv[1:] if x.startswith("--"))
if a[0] in {json.loads(l)["id"] for l in open(p,encoding="utf8") if l.strip()}:sys.exit("this id is in the pool already")
len(a[3].split(","))<=64 and len(a[3])<=1024 or sys.exit(f"too long for one call: {len(a[3].split(','))} packages (64), {len(a[3])} characters (1024); cut it into parts over the same folder")
os.path.isdir(os.path.expanduser("~/.local/share/semio/")+a[1]) or sys.exit("no such folder")
s=json.dumps({"id":a[0],"folder":a[1],"workspace":a[2],"packages":a[3],"action":"check","kind":"--tests" if "tests" in o else "--lib","seconds":int(o.get("seconds",3600)),"memory":int(o.get("memory",3072)),"room":1,"rank":1},ensure_ascii=False)
with open(p,"rb") as f:f.seek(-1,2);end=f.read()==b"\n"
with open(p,"a",encoding="utf8") as f:f.write(("" if end else "\n")+s+"\n")
print("entered",s)
