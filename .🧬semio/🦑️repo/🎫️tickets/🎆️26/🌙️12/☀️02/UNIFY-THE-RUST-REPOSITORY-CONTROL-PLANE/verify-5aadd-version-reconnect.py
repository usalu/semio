"""⌨️ Private bilingual stop/reconnect of a real frozen version command."""
from pathlib import Path
import hashlib,json,os,shutil,subprocess,tempfile,time,sys
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd();sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest(); cut=root/".cache/s/66c27587fe91"; binary=G/"accepted/3fa9b61f6682eced-65d30e7af0d1adfa/repo";dash=Path(sys.argv[1]).resolve();driver=G/"dashboard-5aadd-reconnect-driver"; expected={binary:"3fa9b61f6682eced65c581689900125ff4a78bd9b5f89ac8ebe49b8fe6af04a6",dash:sys.argv[2],driver:"d13bc6213fe68c49644048838412873b683f8c0cc73f4c8343357f4fafaab85f"};assert all(sha(p)==h for p,h in expected.items()); art=G/"dashboard-5aadd-version-reconnect";art.mkdir(exist_ok=True);rows=[]
for lang in ("en","de"):
 private=Path(tempfile.mkdtemp(prefix="v-",dir="/Volumes/semio-input-proof/n"));env=dict(os.environ,SEMIO_LANGUAGE=lang,SEMIO_PROOF_DASHBOARD=str(dash),SEMIO_REAL_TASK_ROOT=str(private),SEMIO_REAL_TASK_LANGUAGE=lang,SEMIO_DASHBOARD_RUNTIME_DIR=str(private/".cache/dash"),SEMIO_DASHBOARD_CONFIG=str(private/".cache/preferences.jsonl"),SEMIO_TEST_ARTIFACT_DIR=str(art));env.pop("SEMIO_RUN_DIRECTORY",None);env.pop("SEMIO_RUN_ID",None)
 policy=next(cut.glob("🧰*/🛍*/🦑*/🔨*/📚*library/🏗*build/🔣*policy.json")); dest=private/policy.relative_to(cut);dest.parent.mkdir(parents=True,exist_ok=True);dest.write_bytes(policy.read_bytes());
 code="import subprocess,sys,time; p=subprocess.run([sys.argv[1],\"--repo\",sys.argv[2],\"--lang=en\",\"--version\"],check=True);print(\"real child ready for cancellation\",flush=True);time.sleep(120)";command=["repo","--repo",str(root),"--lang=en","capacity","run","--memory=256","--jobs=1","--","repo","--repo",str(root),"--lang=en","tools","exec","--light","python","--","-c",code,str(binary),str(root)];(private/"package.json").write_text(json.dumps({"name":"watch-fixture","private":True,"workspaces":[]}));(private/"📋️project.json").write_text(json.dumps({"name":"watch-fixture","root":".","targets":{},"metadata":{"semio":{"dashboard":{"tools":[{"id":"captured-run","verb":"run","command":command}]}}}},ensure_ascii=False))
 def ctl(*a):return subprocess.run([str(dash),*a,"--root",str(private)],cwd=private,env=env,capture_output=True,text=True,timeout=20)
 start=time.monotonic(); row={"language":lang,"command":command};
 try:
  listing=ctl("commands","captured-run","--json");assert listing.returncode==0,listing.stderr
  result=subprocess.run([str(driver),"--exact","integrated_reconnect","--nocapture"],cwd=private,env=env,capture_output=True,text=True,timeout=230); row.update(exit=result.returncode,stdout=result.stdout,stderr=result.stderr,elapsed=time.monotonic()-start); tasks=ctl("tasks","--json");row["tasksExit"]=tasks.returncode; row["tasks"]=json.loads(tasks.stdout) if tasks.returncode==0 else []; row["logs"]=[]
  for task in row["tasks"]:
   log=ctl("logs",task["session"],"--raw");row["logs"].append({"session":task["session"],"exit":log.returncode,"stdout":log.stdout,"stderr":log.stderr})
  endpoint=private/".🧬semio/🦑️repo/⚡️cache/🎛️dashboard/daemon.endpoint";row["endpoint"]=endpoint.read_text() if endpoint.exists() else None
 finally:
  try:
   tasks=ctl("tasks","--json");
   if tasks.returncode==0:
    for task in json.loads(tasks.stdout):
     if task["status"] not in ("exited",):ctl("stop",task["session"])
   stopped=ctl("daemon","stop");row["daemonStopExit"]=stopped.returncode
  finally:shutil.rmtree(private,ignore_errors=True);row["rootRemoved"]=not private.exists();rows.append(row);(art/(lang+".json")).write_text(json.dumps(row,ensure_ascii=False,indent=2));print(json.dumps({k:row.get(k) for k in ("language","exit","elapsed","daemonStopExit","rootRemoved")}),flush=True)
assert all(sha(p)==h for p,h in expected.items());assert all(r.get("exit")==0 and r.get("rootRemoved") and len(r.get("tasks",[]))==1 and r["tasks"][0]["status"]=="exited" and r["tasks"][0]["code"]!=0 and any("repo launcher" in v["stdout"] for v in r["logs"]) for r in rows)
