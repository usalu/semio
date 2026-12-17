"""🔎 Read-only preflight for one existing Hub observer; never sends signals."""
import importlib.util, json, os, re, stat, subprocess, sys, time
from pathlib import Path
sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent
GENERATED=HERE/"🗑️generated"
NAME="hub-direct-serial-dec16"
SUPERVISOR=85138
RUNNER=85136
OWNER=85140
LAUNCHER=85142
OBSERVER=85144
BIRTH="Wed Dec 16 05:13:06 2026"
GATES=frozenset(("process","markers","lock","listener","attempt","ready","progress","stable","terminal"))

def eligible(gates):
    return isinstance(gates,dict) and set(gates)==GATES and all(value is True for value in gates.values())

def ps(pid,field):
    return subprocess.check_output(["ps","-p",str(pid),"-o",field+"="],text=True,stderr=subprocess.DEVNULL,timeout=5).strip()

def process_facts():
    rows={}
    for pid in (RUNNER,SUPERVISOR,OWNER,LAUNCHER,OBSERVER):
        rows[pid]={"birth":ps(pid,"lstart"),"parent":int(ps(pid,"ppid")),"group":os.getpgid(pid),"state":ps(pid,"state"),"command":ps(pid,"command")}
    return rows

def processes_match(rows):
    return (all(rows[pid]["birth"]==BIRTH and not rows[pid]["state"].startswith(("T","Z")) for pid in rows)
            and rows[SUPERVISOR]["parent"]==RUNNER and rows[OWNER]["parent"]==SUPERVISOR
            and rows[LAUNCHER]["parent"]==SUPERVISOR and rows[OBSERVER]["parent"]==LAUNCHER
            and rows[SUPERVISOR]["group"]==SUPERVISOR and rows[OWNER]["group"]==OWNER
            and rows[LAUNCHER]["group"]==SUPERVISOR and rows[OBSERVER]["group"]==OBSERVER
            and "hub-user-route-supervisor.py "+NAME in rows[SUPERVISOR]["command"]
            and "hub-user-route-supervisor.py "+NAME in rows[RUNNER]["command"]
            and "dev hub http://127.0.0.1:8789 --packages stdio,stdio-text,gis,sourcing,space" in rows[OWNER]["command"]
            and all(part in rows[pid]["command"] for pid in (LAUNCHER,OBSERVER) for part in ("hub-continuation.py --run "+NAME,"owner.log","owner.pid","owner.exit",BIRTH)))

def seconds(value):
    days=0
    if "-" in value:
        day,value=value.split("-",1);days=int(day)
    parts=[float(part) for part in value.split(":")]
    if len(parts)==2:minutes,secs=parts;hours=0
    elif len(parts)==3:hours,minutes,secs=parts
    else:raise ValueError("unsupported process time")
    return days*86400+hours*3600+minutes*60+secs

def rustc_times():
    result=subprocess.run(["ps","-ax","-o","pid=,ppid=,time=,comm="],text=True,capture_output=True,timeout=10,check=True)
    rows={}
    for line in result.stdout.splitlines():
        fields=line.strip().split(None,3)
        if len(fields)!=4:continue
        try:rows[int(fields[0])]=(int(fields[1]),seconds(fields[2]),fields[3])
        except ValueError:continue
    found={}
    for pid,(parent,cpu,command) in rows.items():
        if Path(command).name not in ("rustc","rustc.exe"):continue
        seen={pid};current=parent
        while current in rows and current not in seen:
            if current==OWNER:
                found[pid]=(ps(pid,"lstart"),cpu);break
            seen.add(current);current=rows[current][0]
    return found

def no_listener():
    result=subprocess.run(["lsof","-nP","-t","-iTCP:8789","-sTCP:LISTEN"],capture_output=True,timeout=5)
    return result.returncode==1 and not result.stdout and not result.stderr

def no_observed_terminal(data):
    for raw in data.splitlines():
        line=raw.decode("utf-8","replace")
        if re.search(r"(?i)\b(?:linked|linking|finished|failed)\b.*\bos[-_]hub\b",line):return False
        try:row=json.loads(line)
        except (ValueError,TypeError):continue
        if isinstance(row,dict) and row.get("reason")=="compiler-artifact" and isinstance(row.get("target"),dict) and row["target"].get("name") in ("os-hub","os_hub") and row.get("executable"):
            return False
    return True

def capture(module):
    owner_dir=GENERATED/(NAME+"-owner")
    log=owner_dir/"owner.log";pid=owner_dir/"owner.pid";exit_marker=owner_dir/"owner.exit"
    configuration=module.configuration(["--run",NAME,str(log),str(pid),str(exit_marker),BIRTH])
    identity,data=module.read_log(log)
    lock=GENERATED/"hub-continuation-lock";lock_stat=lock.lstat()
    attempt=GENERATED/NAME
    attempt_entries={entry.name for entry in attempt.iterdir()}
    return {"process":process_facts(),"config":configuration,"identity":identity,"log":data,"lock":(lock_stat.st_dev,lock_stat.st_ino,lock_stat.st_mode),"attempt":attempt_entries,"listener":no_listener(),"rustc":rustc_times(),"exit":exit_marker.exists()}

def main():
    spec=importlib.util.spec_from_file_location("hub_handoff_observer",HERE/"hub-continuation.py")
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    try:
        first=capture(module);time.sleep(5);second=capture(module)
        proc=processes_match(first["process"]) and processes_match(second["process"])
        markers=first["config"][-1]==OWNER and second["config"]==first["config"] and not first["exit"] and not second["exit"]
        lock=stat.S_ISDIR(first["lock"][2]) and first["lock"]==second["lock"]
        attempt=first["attempt"]<=set(("tmp",)) and second["attempt"]<=set(("tmp",))
        ready=not module.has_ready_marker(first["log"]) and not module.has_ready_marker(second["log"])
        progress=any(pid in second["rustc"] and second["rustc"][pid][0]==birth and second["rustc"][pid][1]>cpu for pid,(birth,cpu) in first["rustc"].items())
        stable=first["identity"]==second["identity"] and second["log"].startswith(first["log"])
        terminal=no_observed_terminal(first["log"]) and no_observed_terminal(second["log"])
        gates={"process":proc,"markers":markers,"lock":lock,"listener":first["listener"] and second["listener"],"attempt":attempt,"ready":ready,"progress":progress,"stable":stable,"terminal":terminal}
        print(json.dumps({"version":1,"kind":"hub-handoff-preflight","eligible":eligible(gates),"gates":gates,"signalsSent":False}))
        return 0 if eligible(gates) else 1
    except Exception as error:
        print(json.dumps({"version":1,"kind":"hub-handoff-preflight","eligible":False,"error":type(error).__name__,"signalsSent":False}))
        return 1

if __name__=="__main__":
    if len(sys.argv)!=1:raise SystemExit("read-only preflight accepts no arguments")
    raise SystemExit(main())
