"""🌳 Compare folder-only public queries while preserving any live projection drift."""
from pathlib import Path
import hashlib,json,os,subprocess,time
t=Path(__file__).parent;g=t/"🗑️generated";r=g/"routes"
before=g/"cs/opacity-41cf41db1da4/repo";after=Path(json.loads((r/"combined-inventory-actor.json").read_bytes())["binary"])
records=[]
for role,actor in [("prior",before),("candidate",after)]:
    start=time.monotonic()
    try:
        run=subprocess.run([actor,"--lang=en","--json","tree","monorepo","--only-folder"],env=dict(os.environ,SEMIO_REPO_PROFILE="1"),capture_output=True,timeout=160)
        record=dict(role=role,seconds=time.monotonic()-start,exit=run.returncode,sha256=hashlib.sha256(run.stdout).hexdigest(),bytes=len(run.stdout),profile=run.stderr.decode(errors="replace")[-2700:])
        if run.returncode==0:
            stack=[json.loads(run.stdout)];paths=set();count=0
            while stack:
                node=stack.pop()
                if node["Kind"]=="folder":
                    count+=1;paths.add(node["Data"]["path"])
                stack.extend(node.get("Children") or [])
            record.update(nodes=count,unique=len(paths),pathsSha256=hashlib.sha256("\n".join(sorted(paths)).encode()).hexdigest())
    except subprocess.TimeoutExpired:record=dict(role=role,timeout=True,seconds=time.monotonic()-start)
    records.append(record);(r/"public-full-folders.json").write_text(json.dumps(records,indent=2))
    print({k:v for k,v in record.items() if k!="profile"},flush=True)
