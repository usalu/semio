"""⏳ Admit one explicitly activated managed browser after exact priority terminals."""
import argparse,hashlib,json,os,re,runpy,subprocess,sys
from pathlib import Path
from time import monotonic,sleep
from watch_priority_owners import alive
HERE=Path(__file__).resolve().parent;runner=runpy.run_path(str(HERE/"watch-cad-managed-after-warm.py"));OUT=runner["OUTPUT"];ROOT=runner["ROOT"];SUITE=runner["SUITE"];HUB_COMMAND=tuple(json.loads((HERE/"hub-archived-command.json").read_text(encoding="utf-8")));BROWSER_COMMAND=runner["PHASES"][1][1]
STDIO="4d0ec22b-bc15-4ea0-aebe-a9902a8fc4c1";OLD_HUB="f8d871cc-7148-4c62-905b-b5b9b5101099";LABEL="cad-managed-after-artifact-refusal";CLAIM=OUT/"cad-managed-artifact-refusal-recovery.claim.json"
STDIO_KEY="cargo --store=shared#8e200cce279e@7b41287312f95d08"
STDIO_SNAPSHOT="sha256:98f52db23ad9de1b669823ff394093ac4b2e433d25937a8dd87d6074ddc68e38"
STDIO_SOURCE_RECEIPT="9ea1d8537296ca42392b805df95717d344d758386c980d02d60dcb7f8ddfd4bb"
STDIO_LOST_OWNERS=(1591,80710,73547,67151,67155)
LIB=ROOT/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
SCHEMAS=(LIB/"🏗️build/🧬️schema/📥️caller.json",LIB/"⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json")
RETIRED=(60321,60304,58751,24913,24867,3056,32544,32485)

def eligible(prior,retired,stdio,hub,scheduler,exclusive,noCompeting):return all((prior,retired,stdio,hub,scheduler,exclusive,noCompeting))
def prior_result(value):
 if not isinstance(value,dict) or value.get("version")!=1 or value.get("status")!="failed" or value.get("counts",{}).get("passed")!=0 or value.get("counts",{}).get("failed")!=1:return False
 rows=value.get("files");return isinstance(rows,list) and len(rows)==1 and isinstance(rows[0],dict) and all(rows[0].get(k)==v for k,v in {"file":SUITE,"mode":"suite","suite":"cad-managed-browser","status":"failed","pass":0,"fail":1}.items())
def hub_terminal(lines):
 starts=[x for x in lines if x.startswith("Starting hub-authenticated: ")];ends=[x for x in lines if re.fullmatch(r"hub-authenticated exit -?[0-9]+",x)]
 return bool(lines and lines[0].startswith("Observer PID 32544; exact queued job "+OLD_HUB+" checkpoint ") and "Exact timeout, no-start journal and retired priorities verified; dispatching only authenticated Hub phase" in lines and starts==["Starting hub-authenticated: "+json.dumps(HUB_COMMAND,ensure_ascii=False)] and len(ends)==1 and lines[-1]==ends[0] and lines.index(starts[0])<lines.index(ends[0]))
def stdio_started(lines):
 return lines[:2]==["Registration recovery owner PID 24913; awaiting [63447, 63407]","Verified failed owner and corrected source; starting registration only"]

def stdio_lost_terminal(lines,source,observer,status,linked,artifact):
 if linked or artifact or not stdio_started(lines) or len(lines)!=2:return False
 if not isinstance(source,dict) or any(source.get(k)!=v for k,v in {"watcherPid":24913,"repoPid":3056,"cargoPid":73547,"snapshot":STDIO_SNAPSHOT,"receiptSha256":STDIO_SOURCE_RECEIPT}.items()):return False
 if observer!=[f"Watching Stdio Cargo 73547 on {STDIO_SNAPSHOT}","No source-bound linked artifact was observed before retirement or timeout"]:return False
 active=status.get("running",[])+status.get("queued",[])
 if any(row.get("jobId")==STDIO for row in active):return False
 return sum(row.get("jobId")==STDIO and row.get("key")==STDIO_KEY and row.get("exit")=="failed" for row in status.get("finished",[]))==1

def regular_evidence(path):
 if path.is_symlink() or not path.is_file():raise ValueError("regular terminal evidence required")
 return path.read_bytes()

def scheduler_terminal(status,hub_job):
 if hub_job in (OLD_HUB,STDIO):return False
 active=status.get("running",[])+status.get("queued",[]);finished=status.get("finished",[])
 if any(x.get("jobId") in (STDIO,hub_job) or str(x.get("key","")).startswith(("run os-hub-ts:two-client-e2e","run os-hub-ts:test-authenticated-cad")) or "cad-managed-browser" in str(x.get("key","")) for x in active):return False
 a=[x for x in finished if x.get("jobId")==STDIO and x.get("key")==STDIO_KEY and x.get("exit") in ("ok","failed","cancelled","expired")];b=[x for x in finished if x.get("jobId")==hub_job and str(x.get("key","")).startswith("run os-hub-ts:two-client-e2e#") and x.get("exit") in ("ok","failed","cancelled","expired")]
 return len(a)==len(b)==1
def no_competing():
 if os.name=="nt":return False
 try:
  rows=subprocess.run(["ps","-axo","pid=,command="],capture_output=True,text=True,check=True,timeout=10).stdout.splitlines()
  patterns=("cad-managed-browser/🟦️.ts","watch-cad-managed-after-warm.py","run-cad-fresh-component.py","run-cad-fresh-private-continuation.py","watch-cad-cancel-successor.py")
  return not any(any(pattern in row for pattern in patterns) for row in rows)
 except (OSError,subprocess.SubprocessError):return False
def hub_custody(hub_job):
 witness=runpy.run_path(str(HERE/"hub-child-custody.py"))["verify_receipt"]()
 if not isinstance(witness,dict) or witness.get("jobId")!=hub_job:raise ValueError("Hub job does not match exact observed child custody")
 return witness
def proof(hub_job):
 if any(alive(pid) for pid in RETIRED):raise ValueError("priority or previous owner remains live or inaccessible")
 files=[OUT/"cad-managed-after-warm-gated-2-watch.log",OUT/"cad-managed-after-warm-gated-2-browser-managed.stdout.log",OUT/"cad-managed-after-warm-gated-2-browser-managed.stderr.log",OUT/"stdio-cad-registration-recovery-decode-fix-1.log",OUT/"cad-managed-after-queue-timeout-2-watch.log"]
 schemas=[x.read_bytes() for x in SCHEMAS]
 for raw in schemas:
  schema=json.loads(raw);props=schema["properties"]
  if schema.get("additionalProperties") is not False or props.get("artifacts")!=props["native"]["properties"]["artifactDirectory"]:raise ValueError("corrected closed artifact caller schema required")
 data=[regular_evidence(path) for path in files];prior,out,err,stdio,hub=[x.decode("utf8") for x in data];prior_lines=prior.splitlines();stdio_lines=stdio.splitlines()
 command="Starting browser-managed: "+json.dumps(BROWSER_COMMAND,ensure_ascii=False)
 if not prior_lines or not prior_lines[0].startswith("Managed watcher PID 60321; awaiting ") or [x for x in prior_lines if x.startswith("Starting browser-managed: ")]!=[command] or prior_lines[-1]!="browser-managed exit 1" or not prior_result(json.loads(out)) or "Original native caller capabilities required: /artifacts is not allowed" not in err or "at prepareRepositoryBrowserV1" not in err or "Result is bound to source snapshot sha256:70f77895256e" not in err:raise ValueError("prior exact artifact refusal not established")
 if not hub_terminal(hub.splitlines()):raise ValueError("exact Hub attempt terminal missing")
 witness=hub_custody(hub_job)
 status=json.loads(subprocess.run(["repo","scheduler","status","--json","--lang=en"],cwd=ROOT,capture_output=True,text=True,check=True,timeout=30).stdout)
 if not scheduler_terminal(status,hub_job) or not any(x.get("jobId")==hub_job and x.get("key")==witness.get("key") for x in status.get("finished",[])):raise ValueError("exact scheduler terminals unavailable or another Hub owner active")
 stdio_disposition="watcher-terminal"
 if not stdio_started(stdio_lines) or not re.fullmatch(r"Registration recovery exit -?[0-9]+",stdio_lines[-1]):
  joined=[OUT/"stdio-registration-unlinked-held-source-1941.json",OUT/"stdio-registration-linked-artifact-watch.log"]
  joined_data=[regular_evidence(path) for path in joined]
  linked=OUT/"stdio-cad-current-native-proof-decode-fix-1"/"registration.log"
  artifact=OUT/"stdio-registration-linked-artifact.json"
  if not stdio_lost_terminal(stdio_lines,json.loads(joined_data[0]),joined_data[1].decode("utf8").splitlines(),status,linked.exists() or linked.is_symlink(),artifact.exists() or artifact.is_symlink()):
   raise ValueError("exact Stdio terminal missing")
  if any(alive(pid) for pid in STDIO_LOST_OWNERS):raise ValueError("original Stdio proof custody remains live or inaccessible")
  files.extend(joined);data.extend(joined_data)
  stdio_disposition="scheduler-failure-after-unlinked-log"
 if not no_competing():raise ValueError("another browser or private Wasm owner may be active")
 if any(path.read_bytes()!=value for path,value in zip(files,data)) or any(path.read_bytes()!=value for path,value in zip(SCHEMAS,schemas)):raise ValueError("terminal evidence changed")
 finished=[x for x in status["finished"] if x.get("jobId") in (STDIO,hub_job)]
 return {"version":1,"hubJob":hub_job,"hubCustody":witness,"stdioDisposition":stdio_disposition,"owners":list(RETIRED+(STDIO_LOST_OWNERS if stdio_disposition=="scheduler-failure-after-unlinked-log" else ())),"evidenceSha256":{path.name:hashlib.sha256(value).hexdigest() for path,value in zip(files,data)},"schemaSha256":[hashlib.sha256(value).hexdigest() for value in schemas],"finished":finished}
def run():
 with (OUT/(LABEL+"-watch.log")).open("x",encoding="utf8",buffering=1) as log:
  def say(line):print(line,file=log,flush=True)
  return runner["execute"]("browser-managed",BROWSER_COMMAND,say,LABEL)
def main():
 parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("--activate",action="store_true");parser.add_argument("--hub-job");parser.add_argument("--wait-for-priority",action="store_true");args=parser.parse_args()
 if not args.activate:print("DISARMED: coordinator activation is required");return 0
 if not args.hub_job or not re.fullmatch(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}",args.hub_job):parser.error("exact Hub scheduler job ID required")
 if args.wait_for_priority:
  hub_custody(args.hub_job)
  with (OUT/(LABEL+"-priority-wait.log")).open("x",encoding="utf8",buffering=1) as log:
   print(f"Managed browser waiter PID {os.getpid()}; awaiting bound Hub job {args.hub_job} and priority owners {list(RETIRED)}",file=log)
   deadline=monotonic()+28800
   while any(alive(pid) for pid in RETIRED):
    if monotonic()>=deadline:
     print("Priority owners still live after bounded wait",file=log);return 124
    sleep(10)
   print("Priority owners retired; checking exact Hub and Stdio terminals",file=log)
 evidence=proof(args.hub_job)
 with CLAIM.open("x",encoding="utf8") as claim:json.dump(evidence,claim,ensure_ascii=False);claim.flush();os.fsync(claim.fileno())
 if proof(args.hub_job)!=evidence:raise ValueError("priority evidence changed after claim")
 return run()
if __name__=="__main__":raise SystemExit(main())
