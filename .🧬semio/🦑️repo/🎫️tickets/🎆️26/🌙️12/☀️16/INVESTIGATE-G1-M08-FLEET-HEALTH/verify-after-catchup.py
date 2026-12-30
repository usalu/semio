from pathlib import Path
import json,os,subprocess,time
root=Path.cwd();ticket=Path(__file__).parent
attest=json.loads(Path("/Volumes/semio-store/v1/origins/g1-m08/attest.json").read_text())
age=time.time()-attest.get("wallMs",0)/1000
if age>90 or attest.get("queue",{}).get("checkout")!=0:raise ValueError("fresh zero checkout required before verify")
if (root/".cache/f/ready/running.json").exists():raise ValueError("readiness stage running")
if (root/".cache/f/verify-request.json").exists():raise ValueError("another verify request exists")
try:
 result=subprocess.run(["repo","replica","verify","--json","--language","en"],capture_output=True,text=True,timeout=240,env={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"})
 (ticket/"🗑️generated"/"replica-verify.json").write_text(result.stdout)
 try:
  data=json.loads(result.stdout);detail="checked %s, total drift %s, returned rows %s, refused %s"%(data.get("checked"),data.get("total"),len(data.get("drift",[])),data.get("refusedTotal"))
 except (ValueError,TypeError):detail="output was not a complete JSON report"
 summary="exit %d; %s; stderr tail %s"%(result.returncode,detail,result.stderr[-500:])
except subprocess.TimeoutExpired:summary="timed out; no complete report"
(ticket/"post-catchup-verification.md").write_text("# Post-Catch-Up Replica Verification\n\nPoint-in-time tool result: "+summary+". This does not resolve any held conflict and can be stale as the shared tree changes.\n")
print(summary)
