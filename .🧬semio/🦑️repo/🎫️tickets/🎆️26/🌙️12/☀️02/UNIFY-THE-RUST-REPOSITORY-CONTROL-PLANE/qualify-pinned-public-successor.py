"""🧾 Qualify one already-accepted subject using the mounted Stage and sealed Graph fixtures."""
from pathlib import Path
import hashlib,json,os,subprocess,sys
T=Path(__file__).parent;G=T/"🗑️generated";R=G/"routes";root=Path.cwd();cut,key=sys.argv[1:];source=root/".cache/s"/cut;roster=json.loads((R/("release-indexed-snapshot-"+key+".json")).read_bytes());release=R/("fleet-release-"+cut+"-macos-qualification.log");subject=json.loads(release.read_text().splitlines()[-1])["subject"];binary=G/"accepted"/(subject["binaryDigest"][:16]+"-"+subject["receiptDigest"][:16])/"repo";digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
rows=digest(source/".snapshot.rows");assert rows.startswith(cut)
def verify():
 assert digest(source/".snapshot.rows")==rows
 assert digest(binary)==subject["binaryDigest"]
 drift={}
 for name,want in roster.items():
  assert digest(source/name)==want, name
  try: live=digest(root/name)
  except OSError: live="missing"
  if live!=want: drift[name]=live
 return drift

def record(phase):
 drift=verify()
 (R/(cut+"-qualification-live-drift-"+phase+".json")).write_text(json.dumps(drift,ensure_ascii=False,indent=2))

record("before-stage");env=dict(os.environ,SEMIO_STAGE_PRIVATE_HEALTH="1",SEMIO_STAGE_CANDIDATE=str(binary),SEMIO_STAGE_REPORT_LABEL=cut);subprocess.run(["repo","--lang=en","tools","exec","--light","python","--",str(T/"verify-stage-lock-mounted.py")],env=env,check=True);record("after-stage");env=dict(os.environ,SEMIO_QUALIFICATION_SOURCE_CUT=str(source),SEMIO_PROOF_RELEASE_SOURCE_INVENTORY=str(root),SEMIO_PROOF_STRICT_SEALED="1",SEMIO_PINNED_LOG_SUFFIX="-strict-sealed");subprocess.run(["repo","--lang=en","tools","exec","--light","python","--",str(T/"verify-optimized-pinned-queries.py"),cut,"graph","project"],env=env,check=True);record("after-graph-project");print(json.dumps({"cut":cut,"binarySha256":subject["binaryDigest"],"roster":key,"materials":len(roster),"stage":str(R/("stage-mounted-"+cut+".stdout")),"graph":str(R/(cut+"-optimized-pinned-graph-strict-sealed.log")),"project":str(R/(cut+"-optimized-pinned-project-strict-sealed.log"))}))
