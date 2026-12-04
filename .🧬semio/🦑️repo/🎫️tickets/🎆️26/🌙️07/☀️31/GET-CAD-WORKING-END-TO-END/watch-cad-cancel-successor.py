"""⏳ Admit one explicitly activated successor after the exact cancelled CAD owner."""
import argparse,hashlib,importlib.util,json,os,re,subprocess,sys
from pathlib import Path
sys.dont_write_bytecode=True
HERE=Path(__file__).resolve().parent;OUT=HERE/"🗑️generated"
JOB="52624325-6e16-480c-9f2d-f9400382dfe7";START="Thu Dec  3 12:15:24 2026";SNAPSHOT="sha256:9ea022bb7faf9437e6f5177292b7246f980eb368605345979c75550af8012fe8"
STDIO_JOB="4d0ec22b-bc15-4ea0-aebe-a9902a8fc4c1"
OLD=(73315,73304,73339,73574,27586,74180,74162);LABEL="live-after-priority-cancel"
CLAIM=OUT/"cad-fresh-after-disk-preflight-source-successor-claim.json"
from watch_priority_owners import alive,positive_pid
spec=importlib.util.spec_from_file_location("fresh",HERE/"watch-cad-fresh-after-warden-137.py");follower=importlib.util.module_from_spec(spec);spec.loader.exec_module(follower)
spec=importlib.util.spec_from_file_location("producer",HERE/"run-cad-fresh-component.py");producer=importlib.util.module_from_spec(spec);spec.loader.exec_module(producer)

def eligible(cancelled,completed,negative,resource,retired,priority,receipt_absent):return all((cancelled,completed,negative,resource,retired,priority,receipt_absent))

def scheduler_eligible(state,events,priority_jobs):
 finished=state.get("finished",[]);jobs=state.get("jobs",{});old=jobs.get(JOB);done=[x for x in finished if x.get("jobId")==JOB];completed=[x for x in events if x.get("type")=="completed" and x.get("jobId")==JOB]
 if old is not None:
  ticket=old.get("tickets",{}).get(JOB,{});identity=old.get("seq")==601 and old.get("runner")==JOB and ticket.get("process")=={"pid":73574,"start":START}
  cancelled=ticket.get("state")=="cancelled" or any(x.get("type")=="cancelled" and x.get("ticket")==JOB for x in events)
  terminal=len(completed)==1 and completed[0].get("exit") not in (None,"ok")
 else:
  identity=True;cancelled=len(done)==1 and JOB in done[0].get("cancelledTickets",[]);terminal=len(done)==1 and done[0].get("exit") not in (None,"ok")
 priority=all(any(x.get("jobId")==job for x in finished) or any(x.get("type")=="completed" and x.get("jobId")==job for x in events) for job in priority_jobs)
 return bool(identity and cancelled and terminal and priority)

def log_facts(lines):
 terminals=[];resource=False
 for line in lines:
  if re.search(r"unit semio_hub_cad_component waited [0-9]+ s in the broker queue, longer than the bound of 45 min: it is refused",line):resource=True
  if match:=re.fullmatch(r"repo cargo exit (-?[0-9]+)",line.strip()):terminals.append(int(match.group(1)))
 return resource,len(terminals)==1 and terminals[0]!=0

def scheduler_state():
 directory=Path.home()/"Library/Caches/semio/scheduler";checkpoint=directory/"state.json";first=checkpoint.read_bytes();data=json.loads(first);journal=(directory/"log.ndjson").read_bytes()
 if checkpoint.read_bytes()!=first or journal and not journal.endswith(b"\n"):raise ValueError("scheduler checkpoint changed or journal incomplete")
 events=[entry["e"] for line in journal.splitlines() if (entry:=json.loads(line))["n"]>data["n"]]
 return data["state"],events

def no_duplicate():
 if os.name=="nt":return False
 try:
  rows=subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True,check=True,timeout=10).stdout.splitlines()
  return not any("run-cad-fresh-component.py" in line for line in rows)
 except (OSError,subprocess.SubprocessError):return False

def proof(priority_jobs,priority_pids):
 if any(alive(pid) for pid in (*OLD,*priority_pids)):raise ValueError("an original or priority owner is live or inaccessible")
 state,events=scheduler_state()
 if not scheduler_eligible(state,events,priority_jobs):raise ValueError("exact cancellation and priority terminals not established")
 relevant={JOB,*priority_jobs}
 scheduler={"job":state.get("jobs",{}).get(JOB),"finished":[x for x in state.get("finished",[]) if x.get("jobId") in relevant],"events":[x for x in events if x.get("type") in ("cancelled","completed") and (x.get("jobId") in relevant or x.get("ticket")==JOB)]}
 scheduler_hash=hashlib.sha256(json.dumps(scheduler,sort_keys=True,separators=(",",":")).encode()).hexdigest()
 driver=OUT/"cad-fresh-after-disk-preflight-driver.log";witness=OUT/"cad-fresh-after-disk-preflight-source-witness.json";log=OUT/"cad-fresh-after-disk-preflight.log";receipt=OUT/"cad-fresh-after-disk-preflight-receipt.json"
 follow=OUT/"cad-fresh-after-disk-preflight-follower.log";old_successor=OUT/"cad-fresh-live-source-cad-proof-driver.log"
 for path in (driver,witness,log,follow):follower.continuation.regular(path)
 if receipt.exists() or receipt.is_symlink() or old_successor.exists() or old_successor.is_symlink():raise ValueError("old success receipt or successor start exists")
 follower_bytes=follow.read_bytes();follower_lines=follower_bytes.decode("utf-8").splitlines()
 expected='Follower PID 74180; awaiting exact warm producer {"warm-owner": 73315, "warm-wrapper": 73304}'
 if not follower_lines or follower_lines[0]!=expected or not follower_lines[-1].startswith("SKIPPED: no authentic successful fresh producer: ") or any(line.startswith("Verified terminal, frozen witness and component ") for line in follower_lines):raise ValueError("old follower terminal does not prove refusal")
 driver_bytes=driver.read_bytes();witness_bytes=witness.read_bytes();source=json.loads(witness_bytes)
 tracked=source.get("trackedSources")
 if driver_bytes.decode().splitlines()!=["Warm CAD owner PID 73315; verified resource predecessor after-warden-137"] or source.get("fullSnapshot")!=SNAPSHOT or source.get("snapshot")!="sha256:9ea022bb7faf" or source.get("leaseOwner")!=73339 or source.get("sourceRoot")!="/Users/ueli/.l/3f08/s/repo-4" or not re.fullmatch(r"[a-f0-9]{64}",source.get("snapshotReceiptSha256","")) or not isinstance(tracked,dict) or set(tracked)!={str(path) for path in producer.owner.tracked_paths()} or any(not re.fullmatch(r"[a-f0-9]{64}",value) for value in tracked.values()):raise ValueError("prior owner or source witness differs")
 before=log.stat();digest=hashlib.sha256();facts=[];command=[];snapshots=[];last=""
 with log.open("rb") as stream:
  for line in stream:
   digest.update(line);text=line.decode("utf-8","replace").rstrip("\r\n")
   if text:last=text
   if text.startswith("Source snapshot "):snapshots.append(text)
   if text.startswith("Scoped CAD component build "):command.append(text.removeprefix("Scoped CAD component build "))
   if "unit semio_hub_cad_component waited " in text or text.startswith("repo cargo exit "):facts.append(text)
 after=log.stat()
 if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns):raise ValueError("prior build log changed")
 if len(command)!=1 or json.loads(command[0])!=producer.component_command() or len(snapshots)!=1 or not snapshots[0].startswith("Source snapshot sha256:9ea022bb7faf: ") or not re.fullmatch(r"repo cargo exit -?[1-9][0-9]*",last):raise ValueError("prior command, snapshot or final terminal differs")
 resource,negative=log_facts(facts)
 if not eligible(True,True,negative,resource,True,True,True) or driver.read_bytes()!=driver_bytes or witness.read_bytes()!=witness_bytes or follow.read_bytes()!=follower_bytes:raise ValueError("resource refusal or exact negative terminal missing")
 if not no_duplicate():raise ValueError("another fresh producer may be active")
 return {"version":1,"cancelledJob":JOB,"snapshot":SNAPSHOT,"driverSha256":hashlib.sha256(driver_bytes).hexdigest(),"witnessSha256":hashlib.sha256(witness_bytes).hexdigest(),"logSha256":digest.hexdigest(),"priorityJobs":priority_jobs,"priorityPids":priority_pids,"followerSha256":hashlib.sha256(follower_bytes).hexdigest(),"schedulerSha256":scheduler_hash}

def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--activate",action="store_true");parser.add_argument("--priority-job",action="append",default=[]);parser.add_argument("--wait-pid",type=positive_pid,action="append",default=[]);args=parser.parse_args()
 if not args.activate:print("DISARMED: coordinator activation is required");return 0
 if STDIO_JOB not in args.priority_job or not {3056,58751}.issubset(args.wait_pid) or 96013 in args.wait_pid or len(args.priority_job)<2 or len(set(args.priority_job))!=len(args.priority_job) or JOB in args.priority_job or any(not re.fullmatch(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",job) for job in args.priority_job) or len(args.wait_pid)<2 or len(set(args.wait_pid))!=len(args.wait_pid) or set(args.wait_pid)&set(OLD):parser.error("distinct exact priority job ids and owner PIDs required")
 evidence=proof(args.priority_job,args.wait_pid)
 with CLAIM.open("x",encoding="utf-8") as claim:json.dump(evidence,claim,ensure_ascii=False);claim.flush();os.fsync(claim.fileno())
 if proof(args.priority_job,args.wait_pid)!=evidence:raise ValueError("evidence changed after claim")
 driver=OUT/f"cad-fresh-{LABEL}-driver.log";watch=OUT/f"cad-fresh-{LABEL}-cancel-successor.log"
 command=["repo","tools","exec","--light","python","--",str(HERE/"run-cad-fresh-component.py"),"--label",LABEL]
 with watch.open("x",encoding="utf-8",buffering=1) as log,driver.open("x",encoding="utf-8") as output:
  print("Verified cancelled predecessor and priority terminals; starting one source-bound producer",file=log,flush=True)
  code=follower.continuation.run_owned(command,output,28800);print(f"Successor producer exit {code}",file=log,flush=True)
  if code!=0:return code
  lines=driver.read_text().splitlines();owners=[re.fullmatch(r"CAD fresh owner PID ([1-9][0-9]*); label "+re.escape(LABEL),line) for line in lines if line.startswith("CAD fresh owner PID ")]
  if len(owners)!=1 or owners[0] is None:raise ValueError("unique successor owner required")
  receipt,snapshot,digest=follower.producer_inputs(LABEL,int(owners[0].group(1)));follower.continuation.require_retired()
  stage=OUT/f"cad-fresh-{LABEL}-private-stage.log";cmd=["repo","tools","exec","--light","python","--",str(HERE/"run-cad-fresh-private-continuation.py"),"--receipt",str(receipt),"--snapshot",snapshot,"--digest",digest,"--stage-log",str(stage),"--label",LABEL]
  print(f"Verified successful successor {snapshot} {digest}; starting one private continuation",file=log,flush=True);code=follower.continuation.run_owned(cmd,log,follower.RUN_SECONDS);print(f"Private continuation exit {code}",file=log,flush=True);return code
if __name__=="__main__":raise SystemExit(main())
