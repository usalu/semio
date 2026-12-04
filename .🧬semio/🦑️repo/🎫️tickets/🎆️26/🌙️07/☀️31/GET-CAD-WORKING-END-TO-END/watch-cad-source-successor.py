"""⏳ Admit one current-source CAD producer after an exact retired predecessor."""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import time

HERE=Path(__file__).resolve().parent
GENERATED=HERE/"🗑️generated"
spec=importlib.util.spec_from_file_location("fresh_follower",HERE/"watch-cad-fresh-after-warden-137.py")
follower=importlib.util.module_from_spec(spec);spec.loader.exec_module(follower)
from watch_priority_owners import alive,positive_pid
WAIT_SECONDS=28800
RUN_SECONDS=28800

def admitted(old,live,expected_snapshot,actual_snapshot,expected_digest,actual_digest,active):
 """🛂 Require changed tracked input, exact receipt and no remaining priority owner."""
 return old!=live and expected_snapshot==actual_snapshot and (expected_digest is None or expected_digest==actual_digest) and active==0

def evidence(label,owner,expected_snapshot,expected_digest,pids):
 """🔎 Verify actual predecessor and compare its tracked inputs with this checkout."""
 receipt,snapshot,digest=follower.producer_inputs(label,owner)
 row=json.loads(receipt.read_text())
 old=row["trackedSources"]
 live={path:follower.continuation.sha(follower.continuation.ROOT/path) for path in old}
 active=sum(alive(pid) for pid in pids)
 if not admitted(old,live,expected_snapshot,snapshot,expected_digest,digest,active):raise ValueError("source drift, exact predecessor or retired owners not established")
 return {"snapshot":snapshot,"digest":digest,"predecessor":label,"trackedBefore":old,"trackedNow":live,"proof":follower.continuation.proof_hashes(receipt)}

def follower_proof(label,owner,wrapper,follower_pid,digest):
 """🧾 Bind the exact predecessor follower to one private continuation terminal."""
 log=GENERATED/f"cad-fresh-{label}-follower.log"
 follower.continuation.regular(log)
 contents=log.read_bytes()
 lines=contents.decode("utf-8").splitlines()
 expected="Follower PID %d; awaiting exact warm producer %s"%(follower_pid,json.dumps({"warm-owner":owner,"warm-wrapper":wrapper}))
 launch=f"Verified terminal, frozen witness and component {digest}; starting exactly one private continuation"
 launches=[line for line in lines if line.startswith("Verified terminal, frozen witness and component ")]
 terminals=[line for line in lines if line.startswith("Private continuation exit ")]
 if not lines or lines[0]!=expected or launches!=[launch] or len(terminals)!=1 or lines[-1]!=terminals[0] or not re.fullmatch(r"Private continuation exit -?[0-9]+",terminals[0]) or lines.index(launch)>=len(lines)-1:
  raise ValueError("Exact predecessor private continuation terminal required")
 return hashlib.sha256(contents).hexdigest()

def read_owner_pid(driver,label):
 """👤 Verify a unique producer identity before consuming its receipt."""
 lines=driver.read_text(encoding="utf-8").splitlines()
 matches=[re.fullmatch(r"CAD fresh owner PID ([1-9][0-9]*); label "+re.escape(label),line) for line in lines if line.startswith("CAD fresh owner PID ")]
 if len(matches)!=1 or matches[0] is None:raise ValueError("successor owner identity is ambiguous")
 return int(matches[0].group(1))

def main():
 parser=argparse.ArgumentParser(description=__doc__)
 for name in ("predecessor","label","snapshot"):parser.add_argument("--"+name,required=True)
 parser.add_argument("--digest")
 for name in ("owner-pid","wrapper-pid","follower-pid"):parser.add_argument("--"+name,type=positive_pid,required=True)
 parser.add_argument("--wait-pid",type=positive_pid,action="append",default=[])
 args=parser.parse_args()
 if any(not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*",v) or len(v)>32 for v in (args.label,args.predecessor)) or args.label==args.predecessor:parser.error("distinct bounded labels required")
 if not re.fullmatch(r"sha256:[a-f0-9]{64}",args.snapshot) or (args.digest is not None and not re.fullmatch(r"[a-f0-9]{64}",args.digest)):parser.error("exact snapshot and optional exact artifact digest required")
 pids=[args.owner_pid,args.wrapper_pid,args.follower_pid,*args.wait_pid]
 if len(set(pids))!=len(pids):parser.error("distinct priority owners required")
 watch=GENERATED/f"cad-fresh-{args.label}-successor.log"
 with watch.open("x",encoding="utf-8",buffering=1) as log:
  print(f"Successor watcher PID {os.getpid()}; awaiting {pids}",file=log)
  deadline=time.monotonic()+WAIT_SECONDS
  while any(alive(pid) for pid in pids):
   if time.monotonic()>=deadline:print("SKIPPED: priority owners not retired",file=log);return 124
   time.sleep(10)
  def bound_predecessor():
   proof=evidence(args.predecessor,args.owner_pid,args.snapshot,args.digest,pids)
   identity=follower_proof(args.predecessor,args.owner_pid,args.wrapper_pid,args.follower_pid,proof["digest"])
   return {**proof,"predecessorFollowerSha256":identity}
  proof=bound_predecessor()
  claim=GENERATED/f"cad-fresh-{args.predecessor}-source-successor-claim.json"
  with claim.open("x",encoding="utf-8") as output:
   json.dump({"version":1,"label":args.label,**proof},output,ensure_ascii=False);output.flush();os.fsync(output.fileno())
  if bound_predecessor()!=proof:raise ValueError("predecessor or source changed before admission")
  driver=GENERATED/f"cad-fresh-{args.label}-driver.log"
  command=["repo","tools","exec","--light","python","--",str(HERE/"run-cad-fresh-component.py"),"--label",args.label]
  print("Verified predecessor and changed source; starting one owned producer",file=log)
  with driver.open("x",encoding="utf-8") as output:code=follower.continuation.run_owned(command,output,RUN_SECONDS)
  print(f"Successor producer exit {code}",file=log)
  if code!=0:return code
  receipt,snapshot,digest=follower.producer_inputs(args.label,read_owner_pid(driver,args.label))
  if json.loads(receipt.read_text()).get("trackedSources")!=proof["trackedNow"]:raise ValueError("successor snapshot changed after handoff")
  follower.continuation.require_retired()
  print(f"Verified successor {snapshot} {digest}; starting one private continuation",file=log)
  stage=GENERATED/f"cad-fresh-{args.label}-private-stage.log"
  browser=["repo","tools","exec","--light","python","--",str(HERE/"run-cad-fresh-private-continuation.py"),"--receipt",str(receipt),"--snapshot",snapshot,"--digest",digest,"--stage-log",str(stage),"--label",args.label]
  code=follower.continuation.run_owned(browser,log,follower.RUN_SECONDS)
  print(f"Successor private continuation exit {code}",file=log)
  return code

if __name__=="__main__":raise SystemExit(main())
