"""🔬 Open all absent-path staged objects using only private recovery packs."""
import json,os,runpy,subprocess,sys
from pathlib import Path

ticket=Path(sys.argv[1])
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
p=source["pinned"](ticket/"🗑️generated/visible-absent-index-1242.json","4b96fb01efcf18247847cdb310c853d263d602741655b03365203fb1b49d2970")
rows=json.loads(p)["pathsWithStagedEvidence"]
oids=sorted({row["oid"] for row in rows})
if len(oids)!=2042 or any(len(bytes.fromhex(oid))!=20 for oid in oids):
    raise ValueError("unexpected private Git object query")
vault=source["VAULT"]
environment={k:v for k,v in os.environ.items() if not k.startswith("GIT_")}
environment["GIT_OBJECT_DIRECTORY"]=str(vault/"g1-m12-20261227-private-checkpoint-packs-1212/objects")
environment["GIT_ALTERNATE_OBJECT_DIRECTORIES"]=str(vault/"g1-m12-20261227-local-git-pack-supplement-1225/objects")
environment["GIT_NO_LAZY_FETCH"]="1"
command=["repo","tools","exec","--light","git","--","--no-replace-objects","cat-file","--batch-check=%(objectname) %(objecttype) %(objectsize)"]
run=subprocess.run(command,input=("".join(oid+"\n" for oid in oids)).encode(),stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=environment,timeout=25,check=True)
results={}
for line in run.stdout.decode().splitlines():
    if line.startswith("Run "):
        continue
    oid,kind,size=line.split(" ")
    if kind!="blob" or oid in results or not size.isdecimal():
        raise ValueError("unexpected private Git result")
    results[oid]=int(size)
if sorted(results)!=oids:
    raise ValueError("private Git object result differs from the requested object set")
print(json.dumps({"objects":len(results),"blobBytes":sum(results.values()),"largestBlob":max(results.values()),"run":next((l.split()[1].rstrip(":") for l in run.stdout.decode().splitlines() if l.startswith("Run ")),None)}))
