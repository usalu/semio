"""🔬️ Says for finished carried jobs of one machine: exit, seconds, units compiled and restored, which of the asked crates have a `[units] miss` line, and all errors with their places. Usage: python3 -I what-compiled.py <machine> <crate,crate…> <job id>…"""
import json,os,re,sys
S=os.path.expanduser("~/.local/share/semio/");W,crates,*ids=sys.argv[1:];R={(r:=json.loads(l))["id"]:r for l in open(S+f"rce-logs/20261231/queue-{W}.results.jsonl") if l.strip()}
for i in ids:
    r=R.get(i)
    if not r:print("==",i,"no result");continue
    p=S+i+"-out/cargo.log";t=open(p,errors="replace").read() if os.path.exists(p) else "";u=r.get("units","");n=lambda k:sum(float(x) for x in re.findall(k+r'[\w.]*":([\d.]+)',u));miss=set(re.findall(r"\[units\] miss (\S+)",t))
    print(f"== {i}: exit {r['exit']}, {r.get('seconds')} s from {r.get('from','')[11:]}, limit {r.get('limited')}, units compiled {n('units.compiled'):.0f} restored {n('units.restored'):.0f}, {r.get('machine','')[-24:]}")
    for c in crates.split(","):print("  ",c,"| compiled (miss line)" if c.replace("-","_") in miss else "| named by Cargo, no miss line" if re.search(rf"(Checking|Compiling) {re.escape(c)} ",t) else "| not reached")
    seen=set()
    for m in re.finditer(r"^(error(?:\[E\d+\])?: .*)\n(?:\s+--> (.*))?",t,re.M):
        if (m[1],m[2]) not in seen:seen.add((m[1],m[2]));print("  ",m[1][:220],"|",(m[2] or "")[-110:])
