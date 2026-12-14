"""🐢️ Moves the coordinator's own crate checks (sweep and lane checks, never the install) to background scheduling or back: checks-priority.py background|normal."""
import subprocess,sys
flag={"background":"-b","normal":"-B"}[sys.argv[1]]
rows={}
for line in subprocess.run(["/bin/ps","-Aww","-o","pid=,ppid=,command="],capture_output=True,text=True).stdout.splitlines():
    fields=line.split(None,2)
    if len(fields)==3: rows[fields[0]]=fields
children={}
for pid,parent,_ in rows.values(): children.setdefault(parent,[]).append(pid)
def tree(pid): return {pid}.union(*(tree(child) for child in children.get(pid,[])))
def trees(match): return set().union(*(tree(pid) for pid,_,command in rows.values() if match(command)))
install=trees(lambda command:"repo run repo-mcp:install" in command)
checks=trees(lambda command:"repair-sweep.sh" in command or ("repo cargo --store=shared --configuration=prototype" in command and "shell-snapshots" in command))-install
done=sum(subprocess.run(["/usr/sbin/taskpolicy",flag,"-p",pid],capture_output=True).returncode==0 for pid in checks)
print(sys.argv[1],done,"of",len(checks),"processes; install processes untouched:",len(install))
