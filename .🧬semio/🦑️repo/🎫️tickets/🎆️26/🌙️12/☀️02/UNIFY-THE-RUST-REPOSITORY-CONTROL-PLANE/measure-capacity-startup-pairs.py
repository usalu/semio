from pathlib import Path
import hashlib,json,os,re,statistics,subprocess,sys,tempfile,time
T=Path(__file__).resolve().parent;G=T/"🗑️generated";root=Path.cwd().resolve();subjects={"debug":Path(sys.argv[1]).resolve(),"optimized":Path(sys.argv[2]).resolve()};sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();before={n:sha(p) for n,p in subjects.items()};rows=[];profiles=[];commands={"help":["capacity","run","--help"],"version":["--version"],"refusal":["capacity","run","--memory=0","--","/usr/bin/true"]}
with tempfile.TemporaryDirectory(prefix="startup-",dir=sys.argv[3]) as tmp:
 base=Path(tmp);env={k:v for k,v in os.environ.items() if not k.startswith("SEMIO_HOST_CAPACITY_") and k not in ("SEMIO_RUN_ID","SEMIO_RUN_DIRECTORY","SEMIO_SCHEDULED_JOB","SEMIO_SCHEDULER_DIRECTORY","SEMIO_REPO_PROFILE")};state=base/"s";state.mkdir();namespace=(root/"node_modules").resolve().parent.parent;alias=state/namespace.relative_to(root/".cache");alias.parent.mkdir(parents=True);alias.symlink_to(namespace,target_is_directory=True);env.update(SEMIO_MACHINE_STATE_DIRECTORY=str(state),SEMIO_HOST_CAPACITY_DIRECTORY=str(base/"gate"),SEMIO_SCHEDULER_DIRECTORY=str(base/"scheduler"),SEMIO_RUNTIME_CACHE=str(root/".cache/b/t/m"),CARGO_NET_OFFLINE="true")
 for iteration in range(7):
  for name in (list(subjects) if iteration%2==0 else list(reversed(subjects))):
   for command,args in commands.items():
    start=time.monotonic_ns();r=subprocess.run([subjects[name],"--repo",root,"--lang=en",*args],cwd=base,env=env,capture_output=True,timeout=20);elapsed=(time.monotonic_ns()-start)/1e6;rows.append({"iteration":iteration,"subject":name,"command":command,"milliseconds":elapsed,"exit":r.returncode,"stderr":r.stderr.decode(errors="replace")[:500]})
 for name,binary in subjects.items():
  for command,args in commands.items():
   r=subprocess.run([binary,"--repo",root,"--lang=en",*args],cwd=base,env=dict(env,SEMIO_REPO_PROFILE="1"),capture_output=True,timeout=20);profiles.append({"subject":name,"command":command,"exit":r.returncode,"stderr":r.stderr.decode(errors="replace")[-7000:]})
 assert all(sha(p)==before[n] for n,p in subjects.items())
summary={n:{c:{"first":next(r["milliseconds"] for r in rows if r["subject"]==n and r["command"]==c and r["iteration"]==0),"median":statistics.median(r["milliseconds"] for r in rows if r["subject"]==n and r["command"]==c),"min":min(r["milliseconds"] for r in rows if r["subject"]==n and r["command"]==c),"max":max(r["milliseconds"] for r in rows if r["subject"]==n and r["command"]==c),"exits":sorted(set(r["exit"] for r in rows if r["subject"]==n and r["command"]==c))} for c in commands} for n in subjects}
print(json.dumps({"subjects":{n:{"path":str(p),"sha256":before[n]} for n,p in subjects.items()},"summary":summary,"rows":rows,"profiles":profiles}))
